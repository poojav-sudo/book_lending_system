//! HTTP Router
//! Routes incoming requests to appropriate handlers

use super::request::{Method, Request};
use super::response::Response;
use crate::db::DbPool;
use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

/// Type alias for async handler functions
pub type HandlerFn = Box<
    dyn Fn(Request, Arc<DbPool>) -> Pin<Box<dyn Future<Output = Response> + Send>>
        + Send
        + Sync,
>;

/// A single route definition
struct Route {
    method: Method,
    pattern: String,
    pattern_parts: Vec<String>,
    handler: HandlerFn,
}

impl Route {
    fn new(method: Method, pattern: &str, handler: HandlerFn) -> Self {
        let pattern_parts: Vec<String> = pattern
            .trim_matches('/')
            .split('/')
            .map(|s| s.to_string())
            .collect();

        Route {
            method,
            pattern: pattern.to_string(),
            pattern_parts,
            handler,
        }
    }

    /// Check if this route matches the given path and extract path parameters
    fn matches(&self, method: &Method, path: &str) -> Option<HashMap<String, String>> {
        // Check method matches
        if self.method != *method {
            return None;
        }

        let path_parts: Vec<&str> = path.trim_matches('/').split('/').collect();

        // Check if the number of parts matches
        if path_parts.len() != self.pattern_parts.len() {
            return None;
        }

        let mut params = HashMap::new();

        // Check each part
        for (pattern_part, path_part) in self.pattern_parts.iter().zip(path_parts.iter()) {
            if pattern_part.starts_with(':') {
                // This is a parameter - extract it
                let param_name = pattern_part.trim_start_matches(':');
                params.insert(param_name.to_string(), path_part.to_string());
            } else if pattern_part != *path_part {
                // Static part doesn't match
                return None;
            }
        }

        Some(params)
    }
}

/// HTTP Router for routing requests to handlers
pub struct Router {
    routes: Vec<Route>,
}

impl Router {
    /// Create a new router
    pub fn new() -> Self {
        Router { routes: Vec::new() }
    }

    /// Add a GET route
    pub fn get<F, Fut>(&mut self, pattern: &str, handler: F)
    where
        F: Fn(Request, Arc<DbPool>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Response> + Send + 'static,
    {
        self.add_route(Method::GET, pattern, handler);
    }

    /// Add a POST route
    pub fn post<F, Fut>(&mut self, pattern: &str, handler: F)
    where
        F: Fn(Request, Arc<DbPool>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Response> + Send + 'static,
    {
        self.add_route(Method::POST, pattern, handler);
    }

    /// Add a PUT route
    pub fn put<F, Fut>(&mut self, pattern: &str, handler: F)
    where
        F: Fn(Request, Arc<DbPool>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Response> + Send + 'static,
    {
        self.add_route(Method::PUT, pattern, handler);
    }

    /// Add a DELETE route
    pub fn delete<F, Fut>(&mut self, pattern: &str, handler: F)
    where
        F: Fn(Request, Arc<DbPool>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Response> + Send + 'static,
    {
        self.add_route(Method::DELETE, pattern, handler);
    }

    /// Add an OPTIONS route (for CORS preflight)
    pub fn options<F, Fut>(&mut self, pattern: &str, handler: F)
    where
        F: Fn(Request, Arc<DbPool>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Response> + Send + 'static,
    {
        self.add_route(Method::OPTIONS, pattern, handler);
    }

    /// Internal method to add a route
    fn add_route<F, Fut>(&mut self, method: Method, pattern: &str, handler: F)
    where
        F: Fn(Request, Arc<DbPool>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Response> + Send + 'static,
    {
        let wrapped_handler: HandlerFn = Box::new(move |req, pool| {
            let fut = handler(req, pool);
            Box::pin(fut)
        });

        self.routes.push(Route::new(method, pattern, wrapped_handler));
    }

    /// Route a request to the appropriate handler
    pub async fn route(&self, mut request: Request, pool: Arc<DbPool>) -> Response {
        log::debug!("Routing {} {}", request.method, request.path);

        // Handle CORS preflight for all routes
        if request.method == Method::OPTIONS {
            return Response::ok()
                .with_cors()
                .header("Access-Control-Max-Age", "86400");
        }

        // Find matching route
        for route in &self.routes {
            if let Some(params) = route.matches(&request.method, &request.path) {
                // Set path parameters
                request.path_params = params;
                
                // Call the handler
                return (route.handler)(request, pool).await.with_cors();
            }
        }

        // No matching route found
        log::warn!("No route found for {} {}", request.method, request.path);
        Response::not_found()
            .json(&serde_json::json!({
                "success": false,
                "error": format!("Route not found: {} {}", request.method, request.path)
            }))
            .with_cors()
    }
}

impl Default for Router {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_route_matching() {
        let route = Route::new(
            Method::GET,
            "/api/books/:id",
            Box::new(|_, _| Box::pin(async { Response::ok() })),
        );

        // Should match
        let params = route.matches(&Method::GET, "/api/books/123");
        assert!(params.is_some());
        assert_eq!(params.unwrap().get("id"), Some(&"123".to_string()));

        // Should not match wrong method
        let params = route.matches(&Method::POST, "/api/books/123");
        assert!(params.is_none());

        // Should not match wrong path
        let params = route.matches(&Method::GET, "/api/users/123");
        assert!(params.is_none());
    }
}
