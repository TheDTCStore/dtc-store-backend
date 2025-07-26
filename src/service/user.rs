use crate::common::AppError;
use crate::entities::users;
use crate::objects::{UserInput, UserOutput};
use sea_orm::{ActiveModelTrait, DatabaseConnection, Set};
use std::fmt::format;

pub async fn create_user(
    db: &DatabaseConnection,
    input: &UserInput,
) -> Result<UserOutput, AppError> {
    let new_user = users::ActiveModel {
        username: Set(input.username.clone()),
        email: Set(input.email.clone()),
        password_hash: Set(input.password.clone()),
        ..Default::default()
    };

    let inserted = new_user
        .insert(db)
        .await
        .map_err(|e| AppError::BusinessError("create_user:用户创建失败".to_string()))?;

    Ok(UserOutput {
        id: inserted.id as i32,
        username: inserted.username,
        email: inserted.email,
    })
}
