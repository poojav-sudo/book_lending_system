//! HTTP Server Module
//! A simple HTTP server implementation without frameworks

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use std::sync::Arc;
use crate::db::DbPool;

pub mod request;
pub mod response;
pub mod router;

pub use request::{Method, Request};
pub use response::{Response, ApiResponse, StatusCode};
pub use router::Router;

/// HTTP Server that handles incoming connections
pub struct Server {
    addr: String,
    router: Arc<Router>,
    pool: Arc<DbPool>,
}

impl Server {
    /// Create a new server instance
    pub fn new(addr: &str, router: Router, pool: DbPool) -> Self {
        Server {
            addr: addr.to_string(),
            router: Arc::new(router),
            pool: Arc::new(pool),
        }
    }

    /// Start the server and begin accepting connections
    pub async fn run(self) -> std::io::Result<()> {
        let listener = TcpListener::bind(&self.addr).await?;
        log::info!("🚀 Server running at http://{}", self.addr);
        log::info!("📚 Library Book Lending System is ready!");

        loop {
            match listener.accept().await {
                Ok((mut socket, addr)) => {
                    let router = Arc::clone(&self.router);
                    let pool = Arc::clone(&self.pool);

                    // Spawn a new task to handle this connection
                    tokio::spawn(async move {
                        log::debug!("New connection from: {}", addr);

                        // Read the request
                        let mut buffer = vec![0; 8192];
                        let bytes_read = match socket.read(&mut buffer).await {
                            Ok(n) if n > 0 => n,
                            Ok(_) => {
                                log::debug!("Empty request from {}", addr);
                                return;
                            }
                            Err(e) => {
                                log::error!("Failed to read from socket: {}", e);
                                return;
                            }
                        };

                        // Parse the request
                        let raw_request = String::from_utf8_lossy(&buffer[..bytes_read]);
                        
                        let response = match Request::parse(&raw_request) {
                            Some(request) => {
                                log::info!("{} {} from {}", request.method, request.path, addr);
                                
                                // Check if this is a static file request
                                if request.path.starts_with("/static/") || 
                                   request.path == "/" ||
                                   request.path.ends_with(".html") ||
                                   request.path.ends_with(".css") ||
                                   request.path.ends_with(".js") {
                                    serve_static_file(&request.path).await
                                } else {
                                    router.route(request, pool).await
                                }
                            }
                            None => {
                                log::warn!("Failed to parse request from {}", addr);
                                Response::bad_request()
                                    .json(&serde_json::json!({
                                        "success": false,
                                        "error": "Invalid HTTP request"
                                    }))
                            }
                        };

                        // Send the response
                        if let Err(e) = socket.write_all(&response.to_bytes()).await {
                            log::error!("Failed to write response: {}", e);
                        }
                    });
                }
                Err(e) => {
                    log::error!("Failed to accept connection: {}", e);
                }
            }
        }
    }
}

/// Serve static files from the static directory
async fn serve_static_file(path: &str) -> Response {
    let file_path = if path == "/" {
        "static/index.html".to_string()
    } else if path.starts_with("/static/") {
        path.trim_start_matches('/').to_string()
    } else {
        format!("static{}", path)
    };

    log::debug!("Serving static file: {}", file_path);

    match tokio::fs::read(&file_path).await {
        Ok(content) => {
            let content_type = get_content_type(&file_path);
            Response::ok().bytes(content, content_type)
        }
        Err(_) => {
            log::debug!("Static file not found: {}", file_path);
            Response::not_found()
                .body("<html><body><h1>404 Not Found</h1></body></html>")
        }
    }
}

/// Get content type based on file extension
fn get_content_type(path: &str) -> &'static str {
    if path.ends_with(".html") {
        "text/html; charset=utf-8"
    } else if path.ends_with(".css") {
        "text/css; charset=utf-8"
    } else if path.ends_with(".js") {
        "application/javascript; charset=utf-8"
    } else if path.ends_with(".json") {
        "application/json"
    } else if path.ends_with(".png") {
        "image/png"
    } else if path.ends_with(".jpg") || path.ends_with(".jpeg") {
        "image/jpeg"
    } else if path.ends_with(".svg") {
        "image/svg+xml"
    } else if path.ends_with(".ico") {
        "image/x-icon"
    } else {
        "application/octet-stream"
    }
}
