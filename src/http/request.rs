//! HTTP Request Parser
//! Parses raw HTTP requests into structured data

use std::collections::HashMap;

/// HTTP method types
#[derive(Debug, Clone, PartialEq)]
pub enum Method {
    GET,
    POST,
    PUT,
    DELETE,
    OPTIONS,
    Unknown(String),
}

impl From<&str> for Method {
    fn from(s: &str) -> Self {
        match s.to_uppercase().as_str() {
            "GET" => Method::GET,
            "POST" => Method::POST,
            "PUT" => Method::PUT,
            "DELETE" => Method::DELETE,
            "OPTIONS" => Method::OPTIONS,
            other => Method::Unknown(other.to_string()),
        }
    }
}

impl std::fmt::Display for Method {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Method::GET => write!(f, "GET"),
            Method::POST => write!(f, "POST"),
            Method::PUT => write!(f, "PUT"),
            Method::DELETE => write!(f, "DELETE"),
            Method::OPTIONS => write!(f, "OPTIONS"),
            Method::Unknown(s) => write!(f, "{}", s),
        }
    }
}

/// Represents a parsed HTTP request
#[derive(Debug, Clone)]
pub struct Request {
    pub method: Method,
    pub path: String,
    pub query_params: HashMap<String, String>,
    pub headers: HashMap<String, String>,
    pub body: String,
    pub path_params: HashMap<String, String>,
}

impl Request {
    /// Parse a raw HTTP request string into a Request struct
    pub fn parse(raw: &str) -> Option<Self> {
        let (head, body) = match raw.split_once("\r\n\r\n") {
            Some(parts) => parts,
            None => match raw.split_once("\n\n") {
                Some(parts) => parts,
                None => (raw, ""),
            },
        };

        let mut lines = head.lines();
        
        // Parse the request line (e.g., "GET /path HTTP/1.1")
        let request_line = lines.next()?;
        let parts: Vec<&str> = request_line.split_whitespace().collect();
        
        if parts.len() < 2 {
            return None;
        }

        let method = Method::from(parts[0]);
        let full_path = parts[1];
        
        // Parse path and query string
        let (path, query_params) = Self::parse_path_and_query(full_path);
        
        // Parse headers
        let mut headers = HashMap::new();
        for line in lines {
            if let Some((key, value)) = line.split_once(':') {
                headers.insert(
                    key.trim().to_lowercase(),
                    value.trim().to_string()
                );
            }
        }
        
        Some(Request {
            method,
            path,
            query_params,
            headers,
            body: body.to_string(),
            path_params: HashMap::new(),
        })
    }

    /// Parse path and query parameters
    fn parse_path_and_query(full_path: &str) -> (String, HashMap<String, String>) {
        let mut query_params = HashMap::new();
        
        if let Some((path, query)) = full_path.split_once('?') {
            for pair in query.split('&') {
                if let Some((key, value)) = pair.split_once('=') {
                    query_params.insert(
                        Self::url_decode(key),
                        Self::url_decode(value)
                    );
                }
            }
            (path.to_string(), query_params)
        } else {
            (full_path.to_string(), query_params)
        }
    }

    /// Simple URL decoding
    fn url_decode(s: &str) -> String {
        let mut result = String::new();
        let mut chars = s.chars().peekable();
        
        while let Some(c) = chars.next() {
            if c == '%' {
                let hex: String = chars.by_ref().take(2).collect();
                if let Ok(byte) = u8::from_str_radix(&hex, 16) {
                    result.push(byte as char);
                }
            } else if c == '+' {
                result.push(' ');
            } else {
                result.push(c);
            }
        }
        
        result
    }

    /// Get a header value
    pub fn header(&self, key: &str) -> Option<&String> {
        self.headers.get(&key.to_lowercase())
    }

    /// Get the Content-Type header
    pub fn content_type(&self) -> Option<&String> {
        self.header("content-type")
    }

    /// Get the Authorization header
    pub fn authorization(&self) -> Option<&String> {
        self.header("authorization")
    }

    /// Parse JSON body
    pub fn json<T: serde::de::DeserializeOwned>(&self) -> Result<T, serde_json::Error> {
        serde_json::from_str(&self.body)
    }

    /// Get a path parameter
    pub fn param(&self, key: &str) -> Option<&String> {
        self.path_params.get(key)
    }

    /// Get a query parameter
    pub fn query(&self, key: &str) -> Option<&String> {
        self.query_params.get(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_get() {
        let raw = "GET /api/books HTTP/1.1\r\nHost: localhost\r\n\r\n";
        let req = Request::parse(raw).unwrap();
        
        assert_eq!(req.method, Method::GET);
        assert_eq!(req.path, "/api/books");
    }

    #[test]
    fn test_parse_with_query() {
        let raw = "GET /api/books?genre=fiction&page=1 HTTP/1.1\r\nHost: localhost\r\n\r\n";
        let req = Request::parse(raw).unwrap();
        
        assert_eq!(req.path, "/api/books");
        assert_eq!(req.query("genre"), Some(&"fiction".to_string()));
        assert_eq!(req.query("page"), Some(&"1".to_string()));
    }

    #[test]
    fn test_parse_post_with_body() {
        let raw = "POST /api/auth/login HTTP/1.1\r\nContent-Type: application/json\r\n\r\n{\"username\":\"test\"}";
        let req = Request::parse(raw).unwrap();
        
        assert_eq!(req.method, Method::POST);
        assert_eq!(req.body, "{\"username\":\"test\"}");
    }
}
