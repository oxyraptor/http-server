use std::fmt::{self};
use std::{collections::HashMap, fmt::Write};

pub enum HttpStatus {
    Ok,
    NotFound,
    BadRequest,
    InternalServerError,
    MethodNotAllowed,
}

impl fmt::Display for HttpStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HttpStatus::Ok => write!(f, "200 OK"),
            HttpStatus::NotFound => write!(f, "404 NOT FOUND"),
            HttpStatus::BadRequest => write!(f, "400 BAD REQUEST"),
            HttpStatus::InternalServerError => write!(f, "500 Internal Server Error"),
            HttpStatus::MethodNotAllowed => write!(f, "405 Method Not Allowed"),
            
        }
    }
}

pub struct HttpResponse {
    status: HttpStatus,
    headers: HashMap<String, String>,
    body: String,
}

impl HttpResponse {
    pub fn new(status: HttpStatus, context_type: &str, body: String) -> Self {
        let mut headers = HashMap::new();
        headers.insert(String::from("Content-Type"), context_type.to_string());
        Self {
            status,
            headers,
            body,
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut response = format!("HTTP/1.1 {}\r\n", self.status);

        for (key, value) in &self.headers {
            let _ = write!(response, "{key}: {value}\r\n");
        }

        if !self.headers.contains_key("Content-Length") {
            let _ = write!(response, "Content-Length: {}\r\n", self.body.len());
        }

        response.push_str("\r\n");
        response.push_str(&self.body);

        response.into_bytes()
    }
}
