use crate::common::{ApiResponse, AppError};
use crate::objects::auth::LoginInput;
use crate::service::auth::user_login;
use axum::routing::post;
use axum::{Extension, Json, Router};
use sea_orm::DatabaseConnection;

pub fn routes() -> Router {
    Router::new()
        .route("/login", post(login))
}

pub async fn login(
    Extension(db): Extension<DatabaseConnection>,
    Json(payload): Json<LoginInput>,
) -> Result<Json<ApiResponse<String>>, AppError> {
    let token = user_login(&db, &payload).await?;
    Ok(Json(ApiResponse::ok(token)))
}
