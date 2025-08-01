use crate::common::{generate_jwt, AppError};
use sea_orm::{QueryFilter, Set};
use sea_orm::{ActiveModelTrait, ColumnTrait};
use sea_orm::{DatabaseConnection, EntityTrait};
use crate::entities::users;
use crate::objects::auth::LoginInput;

pub async fn user_login(db: &DatabaseConnection, input: &LoginInput) -> Result<String, AppError> {
    // 1. 校验验证码

    // 2. 查找或创建用户
    let user = find_or_create_user(db, input).await?;

    // 3. 生成 JWT Token
    let token = generate_jwt(user.id)
        .map_err(|e| AppError::program_with("生成 Token 失败", e))?;

    // 4. 返回 Token
    Ok(token)
}

async fn find_or_create_user(db: &DatabaseConnection, input: &LoginInput) -> Result<users::Model, AppError> {
    // 根据手机号查找用户
    if let Some(user) = users::Entity::find()
        .filter(users::Column::PhoneNumber.eq(&input.phone_number))
        .one(db)
        .await
        .map_err(|e| AppError::program_with("查找用户失败", e))?
    {
        return Ok(user);
    }
    // 用户不存在则新建
    let new_user = users::ActiveModel {
        phone_number: Set(input.phone_number.to_string()),
        username: Set(input.username.to_string()),
        ..Default::default()
    };
    new_user
        .insert(db)
        .await
        .map_err(|e| AppError::program_with("创建用户失败", e))
}