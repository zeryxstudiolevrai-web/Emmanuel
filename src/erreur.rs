use std::{fmt, io};

#[derive(Debug)]
pub enum ErreurApplication {
    BaseDeDonnees(String),
    Fichier(String),
    Json(String),
    Validation(String),
    Generic(String),
}

impl fmt::Display for ErreurApplication {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BaseDeDonnees(message) => write!(formatter, "Base de donnees: {message}"),
            Self::Fichier(message) => write!(formatter, "Fichier: {message}"),
            Self::Json(message) => write!(formatter, "JSON: {message}"),
            Self::Validation(message) => write!(formatter, "Validation: {message}"),
            Self::Generic(message) => write!(formatter, "{message}"),
        }
    }
}

impl std::error::Error for ErreurApplication {}

impl From<rusqlite::Error> for ErreurApplication {
    fn from(error: rusqlite::Error) -> Self {
        Self::BaseDeDonnees(error.to_string())
    }
}

impl From<reqwest::Error> for ErreurApplication {
    fn from(error: reqwest::Error) -> Self {
        Self::Generic(error.to_string())
    }
}

impl From<io::Error> for ErreurApplication {
    fn from(error: io::Error) -> Self {
        Self::Fichier(error.to_string())
    }
}

impl From<serde_json::Error> for ErreurApplication {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error.to_string())
    }
}
