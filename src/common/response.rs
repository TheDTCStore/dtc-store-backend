use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use thiserror::Error;

#[derive(Serialize)]
pub struct ApiResponse<T> {
    pub code: u16,
    pub data: Option<T>,
}

impl<T> ApiResponse<T> {
    /// 构造成功响应并包裹 Json，用于 controller 层
    pub fn ok(data: T) -> Self {
        Self {
            code: 0,
            data: Some(data),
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
    #[error("Business logic error: {0}")]
    BusinessError(String),

    #[error("Parameter error: {0}")]
    ParameterError(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code, message) = match &self {
            AppError::BusinessError(msg) => (StatusCode::BAD_REQUEST, 1000, msg.clone()),
            AppError::ParameterError(msg) => (StatusCode::BAD_REQUEST, 2000, msg.clone()),
        };

        let body = Json(ErrorResponse { code, message });

        (status, body).into_response()
    }
}
