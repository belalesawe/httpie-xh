use std::fmt;

#[derive(Debug)]
pub enum Error {
    RequestBuild(String),
    Network(String),
    Config(String),
    Compression(String),
    InvalidArgument(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::RequestBuild(msg) => write!(f, "Request build error: {}", msg),
            Error::Network(msg) => write!(f, "Network error: {}", msg),
            Error::Config(msg) => write!(f, "Config error: {}", msg),
            Error::Compression(msg) => write!(f, "Compression error: {}", msg),
            Error::InvalidArgument(msg) => write!(f, "Invalid argument: {}", msg),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;
