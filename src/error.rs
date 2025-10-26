use actix_web::{http::StatusCode, HttpResponse, ResponseError};
use thiserror::Error;
use serde::Serialize;


#[derive(Debug, Error)]
pub enum AppError {
    #[error("Todo not found")]
    NotFound,
    #[error("Bad request: {0}")]
    BadRequest(String),
    #[error("Internal server error")]
    Internal,
}


#[derive(Serialize)]
struct ErrorBody { error: String }

impl ResponseError for AppError {
    fn status_code(&self) -> StatusCode {
        match self {
            AppError::NotFound => StatusCode::NOT_FOUND,
            AppError::BadRequest(_) => StatusCode::BAD_REQUEST,
            AppError::Internal => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn error_response(&self) -> HttpResponse {
        let body = ErrorBody { error: self.to_string() };
        HttpResponse::build(self.status_code()).json(body)
    }
}