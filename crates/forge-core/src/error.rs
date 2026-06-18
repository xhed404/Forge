use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub enum ForgeError {
    Io(std::io::Error),
    InvalidInput(String),
    Query(String),
}

impl Display for ForgeError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(f, "io error: {error}"),
            Self::InvalidInput(message) => write!(f, "invalid input: {message}"),
            Self::Query(message) => write!(f, "query error: {message}"),
        }
    }
}

impl std::error::Error for ForgeError {}

impl From<std::io::Error> for ForgeError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

pub type Result<T> = std::result::Result<T, ForgeError>;
