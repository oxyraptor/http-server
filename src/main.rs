use std::{
    fs,
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    os::linux::raw::stat,
    result,
};
mod request;
mod response;
use request::HttpRequest;

use crate::response::{HttpResponse, HttpStatus};

fn handle_connection(stream: &mut TcpStream) -> std::io::Result<()> {
    let mut reader = BufReader::new(&mut *stream);
    let http_request: Vec<String> = reader
        .lines()
        .map(|result| result.expect("failed to read lines"))
        .take_while(|line| !line.is_empty())
        .collect();

    let response = match HttpRequest::parse(http_request) {
        Ok(req) => {
            let (status, filename) = match req.path.as_str() {
                "/" => (HttpStatus::Ok, "index.html"),
                _ => (HttpStatus::NotFound, "404.html"),
            };

            let body = fs::read_to_string(filename)?;

            HttpResponse::new(status, "text/html; charset=uf-8", body)
        }

        Err(err) => {
            eprintln!("Bad Request: {}", err);
            HttpResponse::new(
                HttpStatus::BadRequest,
                "text/plain; charset=uft-8",
                format!("400 Bad Request: {}", err),
            )
        }
    };

    stream.write_all(&response.to_bytes())?;
    stream.flush()?;

    Ok(())
}

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:7878")?;

    for stream in listener.incoming() {
        let mut stream = stream?;
        handle_connection(&mut stream)?;
    }
    Ok(())
}
