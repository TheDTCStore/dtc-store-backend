use crate::common::AppError::{BusinessError, ParameterError, ProgramError};
use axum::{
    Json,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use thiserror::Error;
use tracing::error;

#[derive(Serialize)]
pub struct ApiResponse<T> {
    pub code: u16,
    pub data: Option<T>,
    pub message: Option<String>,
}

impl<T> ApiResponse<T> {
    pub fn ok(data: T) -> Self {
        Self {
            code: 0,
            data: Some(data),
            message: None,
        }
    }
    pub fn error(code: u16, message: impl Into<String>) -> Self {
        Self {
            code,
            data: None,
            message: Some(message.into()),
        }
    }
}

#[derive(Serialize)]
struct ErrorResponse {
    code: u16,       // 错误码
    message: String, // 错误信息
}

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Business logic error: {0} {1:?}")]
    BusinessError(String, Option<String>),

    #[error("Parameter error: {0} {1:?}")]
    ParameterError(String, Option<String>),

    #[error("Program error: {0} {1:?}")]
    ProgramError(String, Option<String>),
}

impl AppError {
    pub fn program_with(user_msg: impl Into<String>, e: impl std::fmt::Debug) -> Self {
        ProgramError(user_msg.into(), Some(format!("{:?}", e)))
    }
    pub fn business_with(user_msg: impl Into<String>, e: impl std::fmt::Debug) -> Self {
        BusinessError(user_msg.into(), Some(format!("{:?}", e)))
    }
    pub fn business_wrong(user_msg: impl Into<String>) -> Self {
        BusinessError(user_msg.into(), None)
    }
    pub fn parameter_wrong(user_msg: impl Into<String>) -> Self {
        ParameterError(user_msg.into(), None)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        if let BusinessError(_, Some(internal)) = &self {
            error!("❌ BusinessError: {}", internal);
        }
        if let ParameterError(_, Some(internal)) = &self {
            error!("❌ ParameterError: {}", internal);
        }
        if let ProgramError(_, Some(internal)) = &self {
            error!("❌ ProgramError: {}", internal);
        }

        let (code, message) = match self {
            BusinessError(external, _) => (1000, external),
            ParameterError(external, _) => (2000, external),
            ProgramError(external, _) => (3000, external),
        };

        let body = Json(ApiResponse::<()>::error(code, message));

        body.into_response()
    }
}
