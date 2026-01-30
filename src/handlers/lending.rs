//! Lending Handlers
//! Handles book borrowing and returning operations

use std::sync::Arc;
use crate::db::DbPool;
use crate::http::{Request, Response, ApiResponse};
use crate::models::{Book, LendingRecord, BorrowRequest};
use crate::models::lending::LendingRecordWithDetails;
use crate::handlers::auth::require_auth;
use serde::Serialize;

/// Response for successful borrow
#[derive(Serialize)]
struct BorrowResponse {
    lending_id: i64,
    book: BookInfo,
    borrowed_at: String,
    due_date: String,
}

#[derive(Serialize)]
struct BookInfo {
    id: i64,
    title: String,
    author: String,
}

/// Borrow a book
/// POST /api/lending/borrow
pub async fn borrow_book(req: Request, pool: Arc<DbPool>) -> Response {
    // Require authentication
    let user = match require_auth(&req, &pool).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };

    // Parse request body
    let borrow_req: BorrowRequest = match req.json() {
        Ok(r) => r,
        Err(e) => {
            log::warn!("Invalid borrow request: {}", e);
            return Response::bad_request()
                .json(&ApiResponse::<()>::error("Invalid request body. Expected: {\"book_id\": <number>}"));
        }
    };

    // Check if book exists and is available
    let book = match Book::find_by_id(&pool, borrow_req.book_id).await {
        Ok(Some(b)) => b,
        Ok(None) => {
            return Response::not_found()
                .json(&ApiResponse::<()>::error("Book not found"));
        }
        Err(e) => {
            log::error!("Database error: {}", e);
            return Response::internal_error()
                .json(&ApiResponse::<()>::error("Internal server error"));
        }
    };

    if !book.is_available() {
        return Response::bad_request()
            .json(&ApiResponse::<()>::error("Book is not available for borrowing"));
    }

    // Check if user already has this book borrowed
    match LendingRecord::find_active_by_user_and_book(&pool, user.id, borrow_req.book_id).await {
        Ok(Some(_)) => {
            return Response::bad_request()
                .json(&ApiResponse::<()>::error("You already have this book borrowed"));
        }
        Err(e) => {
            log::error!("Database error: {}", e);
            return Response::internal_error()
                .json(&ApiResponse::<()>::error("Internal server error"));
        }
        _ => {}
    }

    // Decrement available copies
    if let Err(e) = Book::decrement_available(&pool, borrow_req.book_id).await {
        log::error!("Failed to update book availability: {}", e);
        return Response::internal_error()
            .json(&ApiResponse::<()>::error("Failed to update book availability"));
    }

    // Create lending record
    match LendingRecord::create(&pool, user.id, borrow_req.book_id).await {
        Ok(record) => {
            log::info!("User {} borrowed book: {}", user.username, book.title);
            Response::ok()
                .json(&ApiResponse::success_with_message(
                    BorrowResponse {
                        lending_id: record.id,
                        book: BookInfo {
                            id: book.id,
                            title: book.title,
                            author: book.author,
                        },
                        borrowed_at: record.borrowed_at,
                        due_date: record.due_date,
                    },
                    "Book borrowed successfully"
                ))
        }
        Err(e) => {
            // Try to restore availability
            let _ = Book::increment_available(&pool, borrow_req.book_id).await;
            log::error!("Failed to create lending record: {}", e);
            Response::internal_error()
                .json(&ApiResponse::<()>::error("Failed to borrow book"))
        }
    }
}

/// Return a book
/// POST /api/lending/return
pub async fn return_book(req: Request, pool: Arc<DbPool>) -> Response {
    // Require authentication
    let user = match require_auth(&req, &pool).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };

    // Parse request body
    #[derive(serde::Deserialize)]
    struct ReturnReq {
        lending_id: i64,
    }

    let return_req: ReturnReq = match req.json() {
        Ok(r) => r,
        Err(e) => {
            log::warn!("Invalid return request: {}", e);
            return Response::bad_request()
                .json(&ApiResponse::<()>::error("Invalid request body. Expected: {\"lending_id\": <number>}"));
        }
    };

    // Find the lending record
    let record = match LendingRecord::find_by_id(&pool, return_req.lending_id).await {
        Ok(Some(r)) => r,
        Ok(None) => {
            return Response::not_found()
                .json(&ApiResponse::<()>::error("Lending record not found"));
        }
        Err(e) => {
            log::error!("Database error: {}", e);
            return Response::internal_error()
                .json(&ApiResponse::<()>::error("Internal server error"));
        }
    };

    // Verify the record belongs to this user
    if record.user_id != user.id && !user.is_admin() {
        return Response::forbidden()
            .json(&ApiResponse::<()>::error("You can only return your own borrowed books"));
    }

    // Check if already returned
    if record.status == "returned" {
        return Response::bad_request()
            .json(&ApiResponse::<()>::error("This book has already been returned"));
    }

    // Return the book
    if let Err(e) = LendingRecord::return_book(&pool, return_req.lending_id).await {
        log::error!("Failed to update lending record: {}", e);
        return Response::internal_error()
            .json(&ApiResponse::<()>::error("Failed to return book"));
    }

    // Increment available copies
    if let Err(e) = Book::increment_available(&pool, record.book_id).await {
        log::error!("Failed to update book availability: {}", e);
        // Don't fail the request - book is marked as returned
    }

    log::info!("User {} returned book ID: {}", user.username, record.book_id);
    Response::ok()
        .json(&ApiResponse::<()>::message("Book returned successfully"))
}

/// Get user's currently borrowed books
/// GET /api/lending/my-books
pub async fn my_books(req: Request, pool: Arc<DbPool>) -> Response {
    // Require authentication
    let user = match require_auth(&req, &pool).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };

    match LendingRecord::find_active_by_user(&pool, user.id).await {
        Ok(records) => {
            Response::ok().json(&ApiResponse::success(records))
        }
        Err(e) => {
            log::error!("Failed to fetch lending records: {}", e);
            Response::internal_error()
                .json(&ApiResponse::<()>::error("Failed to fetch borrowed books"))
        }
    }
}

/// Get user's lending history
/// GET /api/lending/history
pub async fn lending_history(req: Request, pool: Arc<DbPool>) -> Response {
    // Require authentication
    let user = match require_auth(&req, &pool).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };

    match LendingRecord::find_history_by_user(&pool, user.id).await {
        Ok(records) => {
            Response::ok().json(&ApiResponse::success(records))
        }
        Err(e) => {
            log::error!("Failed to fetch lending history: {}", e);
            Response::internal_error()
                .json(&ApiResponse::<()>::error("Failed to fetch lending history"))
        }
    }
}
