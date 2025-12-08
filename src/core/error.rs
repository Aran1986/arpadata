// Location: arpadata/src/core/error.rs

use actix_web::{http::StatusCode, HttpResponse, ResponseError};
use std::fmt;

/// Application-wide error type
#[derive(Debug)]
pub enum AppError {
    /// Database errors
    Database(sqlx::Error),
    
    /// LM Studio connection errors
    LMStudioConnection(String),
    
    /// Code validation errors
    ValidationError(String),
    
    /// Job not found
    JobNotFound(uuid::Uuid),
    
    /// Invalid configuration
    InvalidConfig(String),
    
    /// I/O errors
    Io(std::io::Error),
    
    /// Serialization errors
    Serialization(String),
    
    /// Generic errors
    Internal(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Database(e) => write!(f, "Database error: {}", e),
            Self::LMStudioConnection(msg) => write!(f, "LM Studio error: {}", msg),
            Self::ValidationError(msg) => write!(f, "Validation error: {}", msg),
            Self::JobNotFound(id) => write!(f, "Job not found: {}", id),
            Self::InvalidConfig(msg) => write!(f, "Invalid configuration: {}", msg),
            Self::Io(e) => write!(f, "I/O error: {}", e),
            Self::Serialization(msg) => write!(f, "Serialization error: {}", msg),
            Self::Internal(msg) => write!(f, "Internal error: {}", msg),
        }
    }
}

impl std::error::Error for AppError {}

impl ResponseError for AppError {
    fn error_response(&self) -> HttpResponse {
        let status = self.status_code();
        let message = self.to_string();
        
        HttpResponse::build(status).json(serde_json::json!({
            "error": message,
            "success": false
        }))
    }

    fn status_code(&self) -> StatusCode {
        match self {
            Self::Database(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::LMStudioConnection(_) => StatusCode::SERVICE_UNAVAILABLE,
            Self::ValidationError(_) => StatusCode::BAD_REQUEST,
            Self::JobNotFound(_) => StatusCode::NOT_FOUND,
            Self::InvalidConfig(_) => StatusCode::BAD_REQUEST,
            Self::Io(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::Serialization(_) => StatusCode::BAD_REQUEST,
            Self::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

// Conversions from common error types
impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        Self::Database(err)
    }
}

impl From<std::io::Error> for AppError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}

impl From<serde_json::Error> for AppError {
    fn from(err: serde_json::Error) -> Self {
        Self::Serialization(err.to_string())
    }
}

impl From<reqwest::Error> for AppError {
    fn from(err: reqwest::Error) -> Self {
        Self::LMStudioConnection(err.to_string())
    }
}

/// Result type alias for convenience
pub type Result<T> = std::result::Result<T, AppError>;