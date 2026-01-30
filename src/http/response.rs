//! HTTP Response Builder
//! Builds HTTP responses with proper formatting

use serde::Serialize;
use std::collections::HashMap;

/// HTTP Status codes
#[derive(Debug, Clone, Copy)]
pub enum StatusCode {
    Ok = 200,
    Created = 201,
    NoContent = 204,
    BadRequest = 400,
    Unauthorized = 401,
    Forbidden = 403,
    NotFound = 404,
    MethodNotAllowed = 405,
    Conflict = 409,
    InternalServerError = 500,
}

impl StatusCode {
    pub fn reason_phrase(&self) -> &'static str {
        match self {
            StatusCode::Ok => "OK",
            StatusCode::Created => "Created",
            StatusCode::NoContent => "No Content",
            StatusCode::BadRequest => "Bad Request",
            StatusCode::Unauthorized => "Unauthorized",
            StatusCode::Forbidden => "Forbidden",
            StatusCode::NotFound => "Not Found",
            StatusCode::MethodNotAllowed => "Method Not Allowed",
            StatusCode::Conflict => "Conflict",
            StatusCode::InternalServerError => "Internal Server Error",
        }
    }
}

/// HTTP Response builder
#[derive(Debug)]
pub struct Response {
    status: StatusCode,
    headers: HashMap<String, String>,
    body: Vec<u8>,
}

impl Response {
    /// Create a new response with the given status code
    pub fn new(status: StatusCode) -> Self {
        let mut headers = HashMap::new();
        headers.insert("Content-Type".to_string(), "text/html; charset=utf-8".to_string());
        headers.insert("Connection".to_string(), "close".to_string());
        
        Response {
            status,
            headers,
            body: Vec::new(),
        }
    }

    /// Create an OK (200) response
    pub fn ok() -> Self {
        Self::new(StatusCode::Ok)
    }

    /// Create a Created (201) response
    pub fn created() -> Self {
        Self::new(StatusCode::Created)
    }

    /// Create a Bad Request (400) response
    pub fn bad_request() -> Self {
        Self::new(StatusCode::BadRequest)
    }

    /// Create an Unauthorized (401) response
    pub fn unauthorized() -> Self {
        Self::new(StatusCode::Unauthorized)
    }

    /// Create a Forbidden (403) response
    pub fn forbidden() -> Self {
        Self::new(StatusCode::Forbidden)
    }

    /// Create a Not Found (404) response
    pub fn not_found() -> Self {
        Self::new(StatusCode::NotFound)
    }

    /// Create an Internal Server Error (500) response
    pub fn internal_error() -> Self {
        Self::new(StatusCode::InternalServerError)
    }

    /// Set a header
    pub fn header(mut self, key: &str, value: &str) -> Self {
        self.headers.insert(key.to_string(), value.to_string());
        self
    }

    /// Set the response body as plain text
    pub fn body(mut self, content: &str) -> Self {
        self.body = content.as_bytes().to_vec();
        self.headers.insert("Content-Type".to_string(), "text/html; charset=utf-8".to_string());
        self
    }

    /// Set the response body as JSON
    pub fn json<T: Serialize>(mut self, data: &T) -> Self {
        match serde_json::to_string(data) {
            Ok(json) => {
                self.body = json.into_bytes();
                self.headers.insert("Content-Type".to_string(), "application/json".to_string());
            }
            Err(e) => {
                log::error!("Failed to serialize JSON response: {}", e);
                self.body = b"{}".to_vec();
            }
        }
        self
    }

    /// Set the response body as raw bytes (for binary files)
    pub fn bytes(mut self, content: Vec<u8>, content_type: &str) -> Self {
        self.body = content;
        self.headers.insert("Content-Type".to_string(), content_type.to_string());
        self
    }

    /// Add CORS headers
    pub fn with_cors(mut self) -> Self {
        self.headers.insert("Access-Control-Allow-Origin".to_string(), "*".to_string());
        self.headers.insert("Access-Control-Allow-Methods".to_string(), "GET, POST, PUT, DELETE, OPTIONS".to_string());
        self.headers.insert("Access-Control-Allow-Headers".to_string(), "Content-Type, Authorization".to_string());
        self
    }

    /// Convert the response to bytes for sending over the network
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut response = format!(
            "HTTP/1.1 {} {}\r\n",
            self.status as u16,
            self.status.reason_phrase()
        );

        // Add Content-Length header
        response.push_str(&format!("Content-Length: {}\r\n", self.body.len()));

        // Add other headers
        for (key, value) in &self.headers {
            if key != "Content-Length" {
                response.push_str(&format!("{}: {}\r\n", key, value));
            }
        }

        response.push_str("\r\n");

        let mut bytes = response.into_bytes();
        bytes.extend_from_slice(&self.body);
        bytes
    }
}

/// Standard JSON response structures
#[derive(Serialize)]
pub struct ApiResponse<T: Serialize> {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        ApiResponse {
            success: true,
            message: None,
            data: Some(data),
            error: None,
        }
    }

    pub fn success_with_message(data: T, message: &str) -> Self {
        ApiResponse {
            success: true,
            message: Some(message.to_string()),
            data: Some(data),
            error: None,
        }
    }
}

impl ApiResponse<()> {
    pub fn error(message: &str) -> ApiResponse<()> {
        ApiResponse {
            success: false,
            message: None,
            data: None,
            error: Some(message.to_string()),
        }
    }

    pub fn message(msg: &str) -> ApiResponse<()> {
        ApiResponse {
            success: true,
            message: Some(msg.to_string()),
            data: None,
            error: None,
        }
    }
}
