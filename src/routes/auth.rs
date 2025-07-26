use crate::common::{ApiResponse, AppError};
use crate::objects::UserInput;
use crate::service::{login_user, register_user};
use axum::routing::get;
use axum::{Extension, Json, Router};
use sea_orm::DatabaseConnection;

/// # 描述
/// 权限子路由
pub fn routes() -> Router {
    Router::new()
        .route("/register", get(register))
        .route("/login", get(login))
}

pub async fn register(
    Extension(db): Extension<DatabaseConnection>,
    Json(payload): Json<UserInput>,
) -> Result<Json<ApiResponse<()>>, AppError> {
    register_user(&db, &payload).await?;
    Ok(Json(ApiResponse::ok(())))
}

pub async fn login(
    Extension(db): Extension<DatabaseConnection>,
    Json(payload): Json<UserInput>,
) -> Result<Json<ApiResponse<String>>, AppError> {
    let token = login_user(&db, &payload).await?;
    Ok(Json(ApiResponse::ok(token)))
}
