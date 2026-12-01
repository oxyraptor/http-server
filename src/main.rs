use std::{
    io::{BufRead, BufReader},
    net::{TcpListener, TcpStream},
    result,
};

mod request;
use request::HttpRequest;

fn handle_connection(stream: &mut TcpStream) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream);
    let http_request: Vec<String> = reader
        .lines()
        .map(|result| result.expect("failed to read lines"))
        .take_while(|line| !line.is_empty())
        .collect();

    match HttpRequest::parse(http_request) {
        Ok(request) => {
            println!("parsed request:\n {:#?}", request);
        }

        Err(err) => {
            eprintln!("Failed to parse request: {}", err);
        }
    }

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
