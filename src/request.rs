use std::{collections::HashMap, str::FromStr};

enum HttpMethod {
    Get,
    Post,
    Put,
    Delete,
}

pub struct HttpMethod{
    method:HttpMethod,
    path: String,
    version: String,
    header: HashMap<String, String>,
}

impl  FromStr for HttpMethod {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err>;
}