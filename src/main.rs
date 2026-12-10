use std::{
    fs,
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
};
mod request;
mod response;
mod router;
mod thread_pool;
use request::HttpRequest;

use crate::{
    request::HttpMethod,
    response::{HttpResponse, HttpStatus},
    thread_pool::ThreadPool,
};

fn handle_connection(stream: &mut TcpStream) -> std::io::Result<()> {
    let mut http_request = Vec::new();
    {
        let reader = BufReader::new(&mut *stream);
        for line in reader.lines() {
            let line = line?;
            if line.is_empty() {
                break;
            }
            http_request.push(line);
        }
    }

    let response = match HttpRequest::parse(http_request) {
        Ok(req) => router::router(&req),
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

    let pool = ThreadPool::new(4);
    println!("Listening on http://127.0.0.1:7878 with 4 workers...");
    for stream in listener.incoming().take(2) {
        match stream {
            Ok(mut stream) => {
                pool.execute(move || {
                    if let Err(e) = handle_connection(&mut stream) {
                        eprintln!("Error handling connection: {}", e);
                    }
                });
            }
            Err(e) => {
                eprintln!("Failed to accept incoming connection: {}", e);
            }
        }
    }
    println!("shutting dowm.");
    Ok(())
}
