use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use thiserror::Error;

use serde::{Deserialize, Serialize};

/// Error type.
#[derive(Error, Debug, Clone, Serialize, Deserialize)]
pub enum Error {
    #[error("Invalid data error: {0}")]
    InvalidData(String),
    #[error("DB error: {0}")]
    Db(String),
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        match self {
            Error::InvalidData(error) => (StatusCode::BAD_REQUEST, Json(error)).into_response(),
            Error::Db(error) => (StatusCode::INTERNAL_SERVER_ERROR, Json(error)).into_response(),
        }
    }
}
