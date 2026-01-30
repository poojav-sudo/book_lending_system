//! Library Book Lending System
//! A RESTful API backend with HTML frontend for managing book lending
//! 
//! Built with Rust, without web frameworks (raw HTTP handling)

mod db;
mod http;
mod models;
mod handlers;

use http::{Router, Server};

/// Application configuration
const SERVER_ADDR: &str = "127.0.0.1:8080";
const DATABASE_URL: &str = "sqlite:library.db";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .format_timestamp_secs()
        .init();

    log::info!("📚 Library Book Lending System starting up...");

    // Initialize database
    let pool = db::init_pool(DATABASE_URL).await?;
    db::run_migrations(&pool).await?;

    // Create router with all routes
    let router = create_router();

    // Start server
    let server = Server::new(SERVER_ADDR, router, pool);
    server.run().await?;

    Ok(())
}

/// Create the application router with all API endpoints
fn create_router() -> Router {
    let mut router = Router::new();

    // ==================== Authentication ====================
    // POST /api/auth/register - Register a new user
    router.post("/api/auth/register", handlers::auth::register);
    
    // POST /api/auth/login - User login
    router.post("/api/auth/login", handlers::auth::login);
    
    // POST /api/auth/logout - User logout
    router.post("/api/auth/logout", handlers::auth::logout);
    
    // GET /api/auth/me - Get current authenticated user
    router.get("/api/auth/me", handlers::auth::me);

    // ==================== Books ====================
    // GET /api/books - List all books
    router.get("/api/books", handlers::books::list_books);
    
    // GET /api/books/available - List available books only
    router.get("/api/books/available", handlers::books::list_available_books);
    
    // GET /api/books/search - Search books (query: ?q=searchterm)
    router.get("/api/books/search", handlers::books::search_books);
    
    // GET /api/books/genre/:genre - Get books by genre
    router.get("/api/books/genre/:genre", handlers::books::books_by_genre);
    
    // GET /api/books/:id - Get a single book by ID
    router.get("/api/books/:id", handlers::books::get_book);
    
    // POST /api/books - Create a new book (admin only)
    router.post("/api/books", handlers::books::create_book);
    
    // PUT /api/books/:id - Update a book (admin only)
    router.put("/api/books/:id", handlers::books::update_book);
    
    // DELETE /api/books/:id - Delete a book (admin only)
    router.delete("/api/books/:id", handlers::books::delete_book);

    // ==================== Lending ====================
    // POST /api/lending/borrow - Borrow a book
    router.post("/api/lending/borrow", handlers::lending::borrow_book);
    
    // POST /api/lending/return - Return a book
    router.post("/api/lending/return", handlers::lending::return_book);
    
    // GET /api/lending/my-books - Get user's currently borrowed books
    router.get("/api/lending/my-books", handlers::lending::my_books);
    
    // GET /api/lending/history - Get user's lending history
    router.get("/api/lending/history", handlers::lending::lending_history);

    // ==================== Admin ====================
    // GET /api/admin/stats - Get dashboard statistics
    router.get("/api/admin/stats", handlers::admin::stats);
    
    // GET /api/admin/users - List all users
    router.get("/api/admin/users", handlers::admin::list_users);
    
    // GET /api/admin/lending - List all active lendings
    router.get("/api/admin/lending", handlers::admin::list_all_lending);
    
    // GET /api/admin/overdue - List overdue books
    router.get("/api/admin/overdue", handlers::admin::list_overdue);
    
    // POST /api/admin/notify-overdue - Generate notifications for overdue books
    router.post("/api/admin/notify-overdue", handlers::admin::notify_overdue);

    log::info!("Registered {} API routes", 19);
    router
}
