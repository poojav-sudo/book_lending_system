//! Authentication Handlers
//! Handles user registration, login, and logout

use std::sync::Arc;
use crate::db::DbPool;
use crate::http::{Request, Response, ApiResponse};
use crate::models::{User, UserRole, CreateUserRequest, LoginRequest, Session};
use crate::models::user::{UserResponse, LoginResponse};

/// Register a new user
/// POST /api/auth/register
pub async fn register(req: Request, pool: Arc<DbPool>) -> Response {
    // Parse request body
    let create_req: CreateUserRequest = match req.json() {
        Ok(r) => r,
        Err(e) => {
            log::warn!("Invalid registration request: {}", e);
            return Response::bad_request()
                .json(&ApiResponse::<()>::error("Invalid request body"));
        }
    };

    // Validate input
    if create_req.username.trim().is_empty() {
        return Response::bad_request()
            .json(&ApiResponse::<()>::error("Username is required"));
    }
    if create_req.email.trim().is_empty() {
        return Response::bad_request()
            .json(&ApiResponse::<()>::error("Email is required"));
    }
    if create_req.password.len() < 6 {
        return Response::bad_request()
            .json(&ApiResponse::<()>::error("Password must be at least 6 characters"));
    }

    // Check if username already exists
    match User::find_by_username(&pool, &create_req.username).await {
        Ok(Some(_)) => {
            return Response::new(crate::http::StatusCode::Conflict)
                .json(&ApiResponse::<()>::error("Username already exists"));
        }
        Err(e) => {
            log::error!("Database error: {}", e);
            return Response::internal_error()
                .json(&ApiResponse::<()>::error("Internal server error"));
        }
        _ => {}
    }

    // Check if email already exists
    match User::find_by_email(&pool, &create_req.email).await {
        Ok(Some(_)) => {
            return Response::new(crate::http::StatusCode::Conflict)
                .json(&ApiResponse::<()>::error("Email already exists"));
        }
        Err(e) => {
            log::error!("Database error: {}", e);
            return Response::internal_error()
                .json(&ApiResponse::<()>::error("Internal server error"));
        }
        _ => {}
    }

    // Hash password
    let password_hash = match User::hash_password(&create_req.password) {
        Ok(hash) => hash,
        Err(e) => {
            log::error!("Password hashing error: {}", e);
            return Response::internal_error()
                .json(&ApiResponse::<()>::error("Failed to process password"));
        }
    };

    // Create user (default role: lender)
    match User::create(&pool, &create_req.username, &create_req.email, &password_hash, &UserRole::Lender).await {
        Ok(user) => {
            log::info!("New user registered: {}", user.username);
            Response::created()
                .json(&ApiResponse::success_with_message(
                    UserResponse::from(user),
                    "User registered successfully"
                ))
        }
        Err(e) => {
            log::error!("Failed to create user: {}", e);
            Response::internal_error()
                .json(&ApiResponse::<()>::error("Failed to create user"))
        }
    }
}

/// User login
/// POST /api/auth/login
pub async fn login(req: Request, pool: Arc<DbPool>) -> Response {
    // Parse request body
    let login_req: LoginRequest = match req.json() {
        Ok(r) => r,
        Err(e) => {
            log::warn!("Invalid login request: {}", e);
            return Response::bad_request()
                .json(&ApiResponse::<()>::error("Invalid request body"));
        }
    };

    // Find user by username
    let user = match User::find_by_username(&pool, &login_req.username).await {
        Ok(Some(u)) => u,
        Ok(None) => {
            return Response::unauthorized()
                .json(&ApiResponse::<()>::error("Invalid username or password"));
        }
        Err(e) => {
            log::error!("Database error: {}", e);
            return Response::internal_error()
                .json(&ApiResponse::<()>::error("Internal server error"));
        }
    };

    // Verify password
    if !user.verify_password(&login_req.password) {
        return Response::unauthorized()
            .json(&ApiResponse::<()>::error("Invalid username or password"));
    }

    // Create session
    match Session::create(&pool, user.id).await {
        Ok(session) => {
            log::info!("User logged in: {}", user.username);
            Response::ok()
                .json(&ApiResponse::success(LoginResponse {
                    token: session.token,
                    user: UserResponse::from(user),
                }))
        }
        Err(e) => {
            log::error!("Failed to create session: {}", e);
            Response::internal_error()
                .json(&ApiResponse::<()>::error("Failed to create session"))
        }
    }
}

/// User logout
/// POST /api/auth/logout
pub async fn logout(req: Request, pool: Arc<DbPool>) -> Response {
    // Get token from Authorization header
    let token = match get_auth_token(&req) {
        Some(t) => t,
        None => {
            return Response::unauthorized()
                .json(&ApiResponse::<()>::error("No authorization token provided"));
        }
    };

    // Delete session
    match Session::delete_by_token(&pool, &token).await {
        Ok(true) => {
            log::info!("User logged out");
            Response::ok()
                .json(&ApiResponse::<()>::message("Logged out successfully"))
        }
        Ok(false) => {
            Response::ok()
                .json(&ApiResponse::<()>::message("Already logged out"))
        }
        Err(e) => {
            log::error!("Failed to delete session: {}", e);
            Response::internal_error()
                .json(&ApiResponse::<()>::error("Internal server error"))
        }
    }
}

/// Get current user
/// GET /api/auth/me
pub async fn me(req: Request, pool: Arc<DbPool>) -> Response {
    match get_current_user(&req, &pool).await {
        Some(user) => {
            Response::ok()
                .json(&ApiResponse::success(UserResponse::from(user)))
        }
        None => {
            Response::unauthorized()
                .json(&ApiResponse::<()>::error("Not authenticated"))
        }
    }
}

/// Helper function to extract auth token from request
pub fn get_auth_token(req: &Request) -> Option<String> {
    req.authorization()
        .and_then(|auth| {
            if auth.starts_with("Bearer ") {
                Some(auth.trim_start_matches("Bearer ").to_string())
            } else {
                Some(auth.clone())
            }
        })
}

/// Helper function to get current authenticated user
pub async fn get_current_user(req: &Request, pool: &DbPool) -> Option<User> {
    let token = get_auth_token(req)?;
    Session::validate_token(pool, &token).await.ok().flatten()
}

/// Helper function to require authentication
pub async fn require_auth(req: &Request, pool: &DbPool) -> Result<User, Response> {
    get_current_user(req, pool).await.ok_or_else(|| {
        Response::unauthorized()
            .json(&ApiResponse::<()>::error("Authentication required"))
    })
}

/// Helper function to require admin role
pub async fn require_admin(req: &Request, pool: &DbPool) -> Result<User, Response> {
    let user = require_auth(req, pool).await?;
    
    if !user.is_admin() {
        return Err(Response::forbidden()
            .json(&ApiResponse::<()>::error("Admin access required")));
    }
    
    Ok(user)
}
