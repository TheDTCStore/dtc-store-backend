use crate::common::{ApiResponse, AppError};
use crate::objects::home_page::CategoryItem;
use crate::service::home_page::{query_category, query_config};
use axum::routing::get;
use axum::{Extension, Json, Router};
use sea_orm::DatabaseConnection;

pub fn routes() -> Router {
    Router::new()
        .route("/config", get(config))
        .route("/category", get(home_category))
}
pub async fn config(
    Extension(db): Extension<DatabaseConnection>,
) -> Result<Json<ApiResponse<sea_orm::prelude::Json>>, AppError> {
    let config = query_config(&db).await?;
    Ok(Json(ApiResponse::ok(config)))
}
pub async fn home_category(
    Extension(db): Extension<DatabaseConnection>,
) -> Result<Json<ApiResponse<Vec<CategoryItem>>>, AppError> {
    let category = query_category(&db).await?;
    Ok(Json(ApiResponse::ok(category)))
}

