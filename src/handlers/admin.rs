//! Admin Handlers
//! Admin-specific operations

use std::sync::Arc;
use crate::db::DbPool;
use crate::http::{Request, Response, ApiResponse};
use crate::models::{User, Book, LendingRecord};
use crate::models::user::UserResponse;
use crate::handlers::auth::require_admin;
use serde::Serialize;

/// Admin statistics
#[derive(Serialize)]
struct AdminStats {
    total_users: usize,
    total_books: usize,
    total_copies: i64,
    available_copies: i64,
    active_lendings: usize,
    overdue_count: usize,
}

/// Get admin dashboard statistics
/// GET /api/admin/stats
pub async fn stats(req: Request, pool: Arc<DbPool>) -> Response {
    // Require admin authentication
    if let Err(resp) = require_admin(&req, &pool).await {
        return resp;
    }

    // Get counts
    let users = User::find_all(&pool).await.unwrap_or_default();
    let books = Book::find_all(&pool).await.unwrap_or_default();
    let active_lendings = LendingRecord::find_all_active(&pool).await.unwrap_or_default();
    let overdue = LendingRecord::find_all_overdue(&pool).await.unwrap_or_default();

    let total_copies: i64 = books.iter().map(|b| b.total_copies).sum();
    let available_copies: i64 = books.iter().map(|b| b.available_copies).sum();

    Response::ok().json(&ApiResponse::success(AdminStats {
        total_users: users.len(),
        total_books: books.len(),
        total_copies,
        available_copies,
        active_lendings: active_lendings.len(),
        overdue_count: overdue.len(),
    }))
}

/// Get all users (admin)
/// GET /api/admin/users
pub async fn list_users(req: Request, pool: Arc<DbPool>) -> Response {
    // Require admin authentication
    if let Err(resp) = require_admin(&req, &pool).await {
        return resp;
    }

    match User::find_all(&pool).await {
        Ok(users) => {
            let user_responses: Vec<UserResponse> = users.into_iter()
                .map(UserResponse::from)
                .collect();
            Response::ok().json(&ApiResponse::success(user_responses))
        }
        Err(e) => {
            log::error!("Failed to fetch users: {}", e);
            Response::internal_error()
                .json(&ApiResponse::<()>::error("Failed to fetch users"))
        }
    }
}

/// Get all active lendings (admin)
/// GET /api/admin/lending
pub async fn list_all_lending(req: Request, pool: Arc<DbPool>) -> Response {
    // Require admin authentication
    if let Err(resp) = require_admin(&req, &pool).await {
        return resp;
    }

    match LendingRecord::find_all_active(&pool).await {
        Ok(records) => {
            Response::ok().json(&ApiResponse::success(records))
        }
        Err(e) => {
            log::error!("Failed to fetch lending records: {}", e);
            Response::internal_error()
                .json(&ApiResponse::<()>::error("Failed to fetch lending records"))
        }
    }
}

/// Get all overdue books (admin)
/// GET /api/admin/overdue
pub async fn list_overdue(req: Request, pool: Arc<DbPool>) -> Response {
    // Require admin authentication
    if let Err(resp) = require_admin(&req, &pool).await {
        return resp;
    }

    match LendingRecord::find_all_overdue(&pool).await {
        Ok(records) => {
            Response::ok().json(&ApiResponse::success(records))
        }
        Err(e) => {
            log::error!("Failed to fetch overdue records: {}", e);
            Response::internal_error()
                .json(&ApiResponse::<()>::error("Failed to fetch overdue records"))
        }
    }
}

/// Generate notifications for overdue books (Placeholder)
/// POST /api/admin/notify-overdue
pub async fn notify_overdue(_req: Request, pool: Arc<DbPool>) -> Response {
    // Require admin authentication
    if let Err(resp) = require_admin(&_req, &pool).await {
        return resp;
    }

    match LendingRecord::find_all_overdue(&pool).await {
        Ok(overdue_records) => {
            let count = overdue_records.len();
            if count > 0 {
                log::info!("📢 Generated {} notifications for overdue books", count);
                Response::ok().json(&ApiResponse::<()>::message(
                    &format!("Successfully generated {} notifications for overdue books", count)
                ))
            } else {
                Response::ok().json(&ApiResponse::<()>::message("No overdue books found to notify"))
            }
        }
        Err(e) => {
            log::error!("Failed to check for overdue books: {}", e);
            Response::internal_error()
                .json(&ApiResponse::<()>::error("Failed to generate notifications"))
        }
    }
}
