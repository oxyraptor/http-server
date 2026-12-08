use std::fs;
use std::thread;
use std::time::Duration;

use crate::request::{HttpMethod, HttpRequest};
use crate::response::{HttpResponse, HttpStatus};

pub fn router(req: &HttpRequest) -> HttpResponse {
    match (&req.method, req.path.as_str()) {
        (HttpMethod::Get, "/") => serve_file(HttpStatus::Ok, "index.html"),
        (HttpMethod::Get, "/sleep") => {
            thread::sleep(Duration::from_secs(5));
            serve_file(HttpStatus::Ok, "index.html")
        }
        (_, "/") | (_, "/sleep") => HttpResponse::new(
            HttpStatus::MethodNotAllowed,
            "text/plain; charset=utf-8",
            String::from("405 Method Not Allowed"),
        ),
        _ => serve_file(HttpStatus::NotFound, "404.html"),
    }
}

fn serve_file(status: HttpStatus, filename: &str) -> HttpResponse {
    match fs::read_to_string(filename) {
        Ok(body) => HttpResponse::new(status, "text/html; charset=utf-8", body),
        Err(e) => {
            eprintln!("Failed to read '{}': {}", filename, e);
            HttpResponse::new(
                HttpStatus::InternalServerError,
                "text/plain; charset=utf-8",
                String::from("500 Internal Server Error"),
            )
        }
    }
}
