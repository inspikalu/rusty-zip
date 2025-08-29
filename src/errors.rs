use std::fmt;

#[derive(Debug)]
pub enum RzipError {
    InsufficientArgs,
    InvalidCommand(String),
    IoError(std::io::Error),
}

impl fmt::Display for RzipError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            RzipError::InsufficientArgs => write!(f, "Insufficient arguments provided."),
            RzipError::InvalidCommand(cmd) => write!(
                f,
                "Invalid command: '{}'. Please use 'encode' or 'decode'.",
                cmd
            ),
            RzipError::IoError(e) => write!(f, "An I/O error occurred: {}", e),
        }
    }
}

impl std::error::Error for RzipError {}

impl From<std::io::Error> for RzipError {
    fn from(err: std::io::Error) -> RzipError {
        RzipError::IoError(err)
    }
}
