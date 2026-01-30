//! Book Handlers
//! Handles book CRUD operations

use std::sync::Arc;
use crate::db::DbPool;
use crate::http::{Request, Response, ApiResponse};
use crate::models::{Book, CreateBookRequest, UpdateBookRequest};
use crate::handlers::auth::{require_admin, get_current_user};

/// Get all books
/// GET /api/books
pub async fn list_books(_req: Request, pool: Arc<DbPool>) -> Response {
    match Book::find_all(&pool).await {
        Ok(books) => {
            Response::ok().json(&ApiResponse::success(books))
        }
        Err(e) => {
            log::error!("Failed to fetch books: {}", e);
            Response::internal_error()
                .json(&ApiResponse::<()>::error("Failed to fetch books"))
        }
    }
}

/// Get available books only
/// GET /api/books/available
pub async fn list_available_books(_req: Request, pool: Arc<DbPool>) -> Response {
    match Book::find_available(&pool).await {
        Ok(books) => {
            Response::ok().json(&ApiResponse::success(books))
        }
        Err(e) => {
            log::error!("Failed to fetch books: {}", e);
            Response::internal_error()
                .json(&ApiResponse::<()>::error("Failed to fetch books"))
        }
    }
}

/// Search books
/// GET /api/books/search?q=query
pub async fn search_books(req: Request, pool: Arc<DbPool>) -> Response {
    let query = req.query("q").map(|s| s.as_str()).unwrap_or("");
    
    if query.is_empty() {
        return Response::bad_request()
            .json(&ApiResponse::<()>::error("Search query is required"));
    }

    match Book::search(&pool, query).await {
        Ok(books) => {
            Response::ok().json(&ApiResponse::success(books))
        }
        Err(e) => {
            log::error!("Failed to search books: {}", e);
            Response::internal_error()
                .json(&ApiResponse::<()>::error("Failed to search books"))
        }
    }
}

/// Get a single book by ID
/// GET /api/books/:id
pub async fn get_book(req: Request, pool: Arc<DbPool>) -> Response {
    let id: i64 = match req.param("id").and_then(|s| s.parse().ok()) {
        Some(id) => id,
        None => {
            return Response::bad_request()
                .json(&ApiResponse::<()>::error("Invalid book ID"));
        }
    };

    match Book::find_by_id(&pool, id).await {
        Ok(Some(book)) => {
            Response::ok().json(&ApiResponse::success(book))
        }
        Ok(None) => {
            Response::not_found()
                .json(&ApiResponse::<()>::error("Book not found"))
        }
        Err(e) => {
            log::error!("Failed to fetch book: {}", e);
            Response::internal_error()
                .json(&ApiResponse::<()>::error("Failed to fetch book"))
        }
    }
}

/// Create a new book (admin only)
/// POST /api/books
pub async fn create_book(req: Request, pool: Arc<DbPool>) -> Response {
    // Require admin authentication
    if let Err(resp) = require_admin(&req, &pool).await {
        return resp;
    }

    // Parse request body
    let create_req: CreateBookRequest = match req.json() {
        Ok(r) => r,
        Err(e) => {
            log::warn!("Invalid book creation request: {}", e);
            return Response::bad_request()
                .json(&ApiResponse::<()>::error("Invalid request body"));
        }
    };

    // Validate input
    if create_req.title.trim().is_empty() {
        return Response::bad_request()
            .json(&ApiResponse::<()>::error("Title is required"));
    }
    if create_req.author.trim().is_empty() {
        return Response::bad_request()
            .json(&ApiResponse::<()>::error("Author is required"));
    }
    if create_req.isbn.trim().is_empty() {
        return Response::bad_request()
            .json(&ApiResponse::<()>::error("ISBN is required"));
    }

    // Check if ISBN already exists
    match Book::find_by_isbn(&pool, &create_req.isbn).await {
        Ok(Some(_)) => {
            return Response::new(crate::http::StatusCode::Conflict)
                .json(&ApiResponse::<()>::error("A book with this ISBN already exists"));
        }
        Err(e) => {
            log::error!("Database error: {}", e);
            return Response::internal_error()
                .json(&ApiResponse::<()>::error("Internal server error"));
        }
        _ => {}
    }

    // Create book
    match Book::create(&pool, &create_req).await {
        Ok(book) => {
            log::info!("Created book: {} by {}", book.title, book.author);
            Response::created()
                .json(&ApiResponse::success_with_message(book, "Book created successfully"))
        }
        Err(e) => {
            log::error!("Failed to create book: {}", e);
            Response::internal_error()
                .json(&ApiResponse::<()>::error("Failed to create book"))
        }
    }
}

/// Update a book (admin only)
/// PUT /api/books/:id
pub async fn update_book(req: Request, pool: Arc<DbPool>) -> Response {
    // Require admin authentication
    if let Err(resp) = require_admin(&req, &pool).await {
        return resp;
    }

    let id: i64 = match req.param("id").and_then(|s| s.parse().ok()) {
        Some(id) => id,
        None => {
            return Response::bad_request()
                .json(&ApiResponse::<()>::error("Invalid book ID"));
        }
    };

    // Parse request body
    let update_req: UpdateBookRequest = match req.json() {
        Ok(r) => r,
        Err(e) => {
            log::warn!("Invalid book update request: {}", e);
            return Response::bad_request()
                .json(&ApiResponse::<()>::error("Invalid request body"));
        }
    };

    // Update book
    match Book::update(&pool, id, &update_req).await {
        Ok(Some(book)) => {
            log::info!("Updated book: {}", book.title);
            Response::ok()
                .json(&ApiResponse::success_with_message(book, "Book updated successfully"))
        }
        Ok(None) => {
            Response::not_found()
                .json(&ApiResponse::<()>::error("Book not found"))
        }
        Err(e) => {
            log::error!("Failed to update book: {}", e);
            Response::internal_error()
                .json(&ApiResponse::<()>::error("Failed to update book"))
        }
    }
}

/// Delete a book (admin only)
/// DELETE /api/books/:id
pub async fn delete_book(req: Request, pool: Arc<DbPool>) -> Response {
    // Require admin authentication
    if let Err(resp) = require_admin(&req, &pool).await {
        return resp;
    }

    let id: i64 = match req.param("id").and_then(|s| s.parse().ok()) {
        Some(id) => id,
        None => {
            return Response::bad_request()
                .json(&ApiResponse::<()>::error("Invalid book ID"));
        }
    };

    // Delete book
    match Book::delete(&pool, id).await {
        Ok(true) => {
            log::info!("Deleted book with ID: {}", id);
            Response::ok()
                .json(&ApiResponse::<()>::message("Book deleted successfully"))
        }
        Ok(false) => {
            Response::not_found()
                .json(&ApiResponse::<()>::error("Book not found"))
        }
        Err(e) => {
            log::error!("Failed to delete book: {}", e);
            Response::internal_error()
                .json(&ApiResponse::<()>::error("Failed to delete book"))
        }
    }
}

/// Get books by genre
/// GET /api/books/genre/:genre
pub async fn books_by_genre(req: Request, pool: Arc<DbPool>) -> Response {
    let genre = match req.param("genre") {
        Some(g) => g.clone(),
        None => {
            return Response::bad_request()
                .json(&ApiResponse::<()>::error("Genre is required"));
        }
    };

    match Book::find_by_genre(&pool, &genre).await {
        Ok(books) => {
            Response::ok().json(&ApiResponse::success(books))
        }
        Err(e) => {
            log::error!("Failed to fetch books by genre: {}", e);
            Response::internal_error()
                .json(&ApiResponse::<()>::error("Failed to fetch books"))
        }
    }
}
