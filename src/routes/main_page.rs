use crate::common::{ApiResponse, AppError};
use crate::objects::home_page::CategoryItem;
use crate::objects::main_page::{CategoryProduct, PaginationParams, ProductDetail};
use crate::service::main_page::{query_category, query_products_paginated};
use crate::service::main_page::{query_category_detail_paginated, query_product_detail};
use axum::extract::{Path, Query};
use axum::routing::get;
use axum::{Extension, Json, Router};
use sea_orm::DatabaseConnection;

pub fn routes() -> Router {
    Router::new()
        .route("/category", get(main_category))
        .route("/category/{id}", get(category_detail))
        .route("/product/all", get(all_products_paginated))
        .route("/product/{id}", get(product_detail))
}
pub async fn main_category(
    Extension(db): Extension<DatabaseConnection>,
) -> Result<Json<ApiResponse<Vec<CategoryItem>>>, AppError> {
    let category = query_category(&db).await?;
    Ok(Json(ApiResponse::ok(category)))
}
pub async fn category_detail(
    Path(id): Path<i32>,
    Extension(db): Extension<DatabaseConnection>,
    Query(params): Query<PaginationParams>,
) -> Result<Json<ApiResponse<Vec<CategoryProduct>>>, AppError> {
    let page = params.page.max(1);
    let page_size = params.page_size.min(100).max(1);
    let detail = query_category_detail_paginated(&db, id, page, page_size).await?;
    Ok(Json(ApiResponse::ok(detail)))
}
pub async fn all_products_paginated(
    Extension(db): Extension<DatabaseConnection>,
    Query(params): Query<PaginationParams>,
) -> Result<Json<ApiResponse<Vec<CategoryProduct>>>, AppError> {
    let page = params.page.max(1); // 默认第1页，且至少为1
    let page_size = params.page_size.min(100).max(1); // 默认10条，最大100条，最小1条
    let products = query_products_paginated(&db, page, page_size).await?;
    Ok(Json(ApiResponse::ok(products)))
}
pub async fn product_detail(
    Path(id): Path<i32>,
    Extension(db): Extension<DatabaseConnection>,
) -> Result<Json<ApiResponse<ProductDetail>>, AppError> {
    let product_detail = query_product_detail(&db, id).await?;
    Ok(Json(ApiResponse::ok(product_detail)))
}
