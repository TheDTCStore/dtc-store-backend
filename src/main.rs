mod common;
mod entities;
mod objects;
mod routes;
mod service;

use axum::middleware::from_fn;
use axum::{Extension, Router};
use dotenvy::from_filename;
use sea_orm::Database;
use std::env;
use std::sync::Arc;
use tokio::sync::Mutex;
use tower::ServiceBuilder;
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;
use crate::common::jwt_middleware;

type RedisConn = Arc<Mutex<redis::aio::MultiplexedConnection>>;

#[tokio::main]
async fn main() {
    // 环境变量
    let env = env::var("APP_ENV").unwrap_or_else(|_| "".into());
    let file = match env.as_str() {
        "production" => ".prod.env",
        _ => ".dev.env", // 默认是 dev
    };
    from_filename(file).expect(&format!("Failed to load {}", file));

    // 日志
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    // PostgresSQL数据库连接
    let db_url = env::var("DATABASE_URL").expect("❌ DATABASE_URL must be set");
    let db = Database::connect(&db_url)
        .await
        .expect("❌ Failed to connect to PostgresSQL database");

    // Redis连接
    let redis_url = env::var("REDIS_URL").expect("❌ REDIS_URL must be set");
    let redis_client =
        redis::Client::open(redis_url.as_str()).expect("❌ Failed to create Redis client");
    let redis_conn = redis_client
        .get_multiplexed_async_connection()
        .await
        .expect("❌ Failed to connect to Redis");
    let shared_redis_conn: RedisConn = Arc::new(Mutex::new(redis_conn));

    // 路由
    let app = Router::new()
        .nest("/auth", routes::auth::routes())
        .nest("/home-page", routes::home_page::routes())
        .nest("/main-page", routes::main_page::routes())
        .layer(
            ServiceBuilder::new()
                .layer(Extension(db.clone()))
                .layer(Extension(shared_redis_conn.clone()))
                .layer(from_fn(jwt_middleware)) // JWT认证中间层
                .layer(TraceLayer::new_for_http()), //日志
        );

    // 服务器
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080")
        .await
        .unwrap();

    tracing::info!("✅ Server listening on http://0.0.0.0:8080");
    tracing::info!("✅ Connected to PgSQL at: {}", db_url);
    tracing::info!("✅ Connected to Redis at: {}", redis_url);

    axum::serve(listener, app).await.unwrap();
}
