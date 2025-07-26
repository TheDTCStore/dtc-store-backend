use crate::RedisConn;
use crate::common::{ApiResponse, AppError};
use axum::{Extension, Json, Router, routing::get};
use redis::AsyncCommands;
use std::iter::Product;

/// # 描述
/// 商品子路由
pub fn routes() -> Router {
    Router::new()
        .route("/", get(product_root))
        .route("/list", get(product_list))
}

/// # 描述
/// 商品模块根路径接口
/// # 参数
/// - `Extension(redis)`: 共享的 Redis 异步连接（使用 `Arc<Mutex<...>>` 包装）
/// # 返回
/// 静态字符串：`"商品模块根路径，已写入 Redis"`,测试token中的user_id能不能解析出来
async fn product_root(
    Extension(redis): Extension<RedisConn>,
    Extension(user_id): Extension<i64>,
) -> Result<Json<ApiResponse<i64>>, AppError> {
    let mut conn = redis.lock().await;
    // 设置一个简单key，比如 "product_root" -> "hello redis"
    conn.set::<&str, &str, ()>("product_root", "hello redis")
        .await
        .map_err(|e| AppError::BusinessError("Redis放入失败".into()))?;
    Ok(Json(ApiResponse::ok(user_id)))
}

async fn product_list(
    Extension(redis): Extension<RedisConn>,
) -> Result<Json<ApiResponse<String>>, AppError> {
    let mut conn = redis.lock().await;
    let value: Option<String> = conn
        .get("product_root")
        .await
        .map_err(|e| AppError::BusinessError(e.to_string()))?;
    match value {
        Some(val) => Ok(Json(ApiResponse::ok(val))),
        None => Err(AppError::BusinessError("提取失败".to_string())),
    }
}
