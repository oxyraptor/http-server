use std::io::{BufRead, BufReader};
use std::net::TcpStream;
use std::{collections::HashMap, str::FromStr};

#[derive(Debug)]
pub enum HttpMethod {
    Get,
    Post,
    Put,
    Delete,
}

#[derive(Debug)]
pub struct HttpRequest {
    pub method: HttpMethod,
    pub path: String,
    pub version: String,
    pub header: HashMap<String, String>,
}

impl FromStr for HttpMethod {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "GET" => Ok(HttpMethod::Get),
            "POST" => Ok(HttpMethod::Post),
            "PUT" => Ok(HttpMethod::Put),
            "DELETE" => Ok(HttpMethod::Delete),
            other => Err(format!("Unknown Http Method: '{}'", other)),
        }
    }
}

impl HttpRequest {
    pub fn parse(lines: Vec<String>) -> Result<Self, String> {
        let mut iter = lines.into_iter();

        let request_line = iter
            .next()
            .ok_or_else(|| String::from("Empty Http Request!"))?;

        let mut parts = request_line.split(' ');
        let method: HttpMethod = parts
            .next()
            .ok_or_else(|| String::from("missing request method!"))?
            .parse()?;

        let path = parts
            .next()
            .ok_or_else(|| String::from("missing request path!"))?
            .to_string();

        let version = parts
            .next()
            .ok_or_else(|| String::from("missing http version!"))?
            .to_string();

        let mut header = HashMap::new();
        for line in iter {
            if let Some((name, value)) = line.split_once(':') {
                header.insert(name.trim().to_string(), value.trim().to_string());
            }
        }

        Ok(HttpRequest {
            method,
            path,
            version,
            header,
        })
    }
}
