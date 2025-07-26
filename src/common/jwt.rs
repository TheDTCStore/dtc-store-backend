use axum::{
    body::Body,
    http::{Request, StatusCode},
    middleware::Next,
    response::Response,
};
use chrono::{Duration, Utc};
use jsonwebtoken::{
    Algorithm, DecodingKey, EncodingKey, Header, TokenData, Validation, decode, encode,
};
use serde::{Deserialize, Serialize};
use std::env;
use tracing::info;

/// JWT中的负载内容
#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String, // 一般是用户ID
    pub exp: usize,  // 过期时间
    pub iat: usize,  // 签发时间
}

/// 签发JWT
pub fn generate_jwt(user_id: i64) -> Result<String, jsonwebtoken::errors::Error> {
    let secret = env::var("JWT_SECRET").expect("❌ JWT_SECRET must be set in .env");

    let now = Utc::now();
    let exp = now + Duration::hours(24);

    let claims = Claims {
        sub: user_id.to_string(),
        iat: now.timestamp() as usize,
        exp: exp.timestamp() as usize,
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
}

/// JWT中间件
pub async fn jwt_middleware(mut req: Request<Body>, next: Next) -> Result<Response, StatusCode> {
    let path = req.uri().path();

    // 排除无需验证的路由
    let excluded_paths = ["/auth/login", "/auth/register"];
    if excluded_paths.contains(&path) || req.method() == axum::http::Method::OPTIONS {
        return Ok(next.run(req).await);
    }

    // 获取 Authorization 头部
    let auth_header = req
        .headers()
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;

    // 验证 Bearer 前缀
    if !auth_header.starts_with("Bearer ") {
        return Err(StatusCode::UNAUTHORIZED);
    }

    let token = auth_header.trim_start_matches("Bearer ").trim();

    // 解码 token
    let secret = env::var("JWT_SECRET").expect("❌ JWT_SECRET must be set in .env");
    let token_data: TokenData<Claims> = decode(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::new(Algorithm::HS256),
    )
    .map_err(|err| {
        tracing::warn!("JWT 解码失败: {}", err);
        StatusCode::UNAUTHORIZED
    })?;


    // 将 user_id 传递到下一次
    let user_id = token_data.claims.sub.parse::<i64>()
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

    req.extensions_mut().insert(user_id);

    Ok(next.run(req).await)
}
