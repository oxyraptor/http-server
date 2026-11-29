use std::{
    io::{BufRead, BufReader},
    net::{TcpListener, TcpStream},
    result,
};

mod request;

fn handle_connection(stream: &mut TcpStream) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream);
    let http_request: Vec<String> = reader
        .lines()
        .map(|result| result.expect("failed toread lines"))
        .take_while(|line| !line.is_empty())
        .collect();

    println!("request header:\n{:#?}", http_request);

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
