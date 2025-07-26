use axum::Json;
use bcrypt::{hash, verify};
use sea_orm::ColumnTrait;
use sea_orm::QueryFilter;
use sea_orm::{ActiveModelTrait, DatabaseConnection, EntityTrait, Set};

use crate::common::{ApiResponse, AppError, generate_jwt};
use crate::{entities::users, objects::user::UserInput};

pub async fn register_user(db: &DatabaseConnection, input: &UserInput) -> Result<(), AppError> {
    // 加密密码
    let hashed_password = hash(input.password.clone(), 12)
        .map_err(|_e| AppError::BusinessError("register_user:密码加密失败".to_string()))?;

    // 插入数据
    let new_user = users::ActiveModel {
        username: Set(input.username.clone()),
        email: Set(input.email.clone()),
        password_hash: Set(hashed_password),
        ..Default::default()
    };

    new_user
        .insert(db)
        .await
        .map_err(|_e| AppError::BusinessError("register_user:用户创建失败".to_string()))?;

    Ok(())
}

pub async fn login_user(db: &DatabaseConnection, input: &UserInput) -> Result<String, AppError> {
    // 1. 根据用户名查询用户
    let user = users::Entity::find()
        .filter(users::Column::Username.eq(input.username.clone()))
        .one(db)
        .await
        .map_err(|e| AppError::BusinessError("login_user:找不到用户".into()))?;

    // 2. 如果没找到用户
    let user = match user {
        Some(u) => u,
        None => return Err(AppError::BusinessError("login_user:找不到用户".into())),
    };

    // 3. 验证密码
    let valid = verify(&input.password, &user.password_hash)
        .map_err(|_| AppError::BusinessError("密码验证失败".into()))?;

    if !valid {
        return Err(AppError::BusinessError("用户名或密码错误".into()));
    }

    // 4. 生成 JWT Token，假设有一个 generate_jwt 函数
    let token =
        generate_jwt(user.id).map_err(|_| AppError::BusinessError("生成Token失败".into()))?;

    // 5. 返回 token
    Ok(token)
}
