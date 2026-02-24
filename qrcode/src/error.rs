use core::fmt;

#[derive(Debug)]
pub enum ErrorQr {
    NameNotFound(String),
    FormatNotFound(String),
    PathSaveNotFound(String),
    InvalidInput(String),
}

impl fmt::Display for ErrorQr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErrorQr::NameNotFound(v) => write!(f, " name {} not found", v),
            ErrorQr::FormatNotFound(v) => write!(f, "format {} not found", v),
            ErrorQr::PathSaveNotFound(v) => write!(f, "path save {} not found", v),
            ErrorQr::InvalidInput(v) => write!(f, "input  {} invalid", v),
        }
    }
}
