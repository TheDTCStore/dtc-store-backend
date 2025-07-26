use crate::common::{ApiResponse, AppError};
use crate::objects::{UserInput, UserOutput, UserResponse};
use crate::service::create_user;
use axum::routing::post;
use axum::{Extension, Router, extract::Path, response::Json, routing::get};
use sea_orm::DatabaseConnection;

pub fn routes() -> Router {
    Router::new()
        .route("/{user_id}", get(search_by_user_id))
        .route("/user_add", post(user_add))
}

// 解析URL参数，返回string
async fn search_by_user_id(Path(user_id): Path<u32>) -> Json<UserResponse> {
    let user_name = "Alice".to_string();
    Json(UserResponse { user_id, user_name })
}
pub async fn user_add(
    Extension(db): Extension<DatabaseConnection>,
    Json(payload): Json<UserInput>,
) -> Result<Json<ApiResponse<UserOutput>>, AppError> {
    let result = create_user(&db, &payload).await?;
    Ok(Json(ApiResponse::ok(result)))
}
