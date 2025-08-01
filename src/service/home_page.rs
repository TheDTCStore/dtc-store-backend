use crate::common::AppError;
use crate::entities::homepage;
use crate::objects::home_page::CategoryItem;
use crate::service::utils::query_active_categories;
use sea_orm::prelude::Json;
use sea_orm::QueryFilter;
use sea_orm::{ColumnTrait, EntityTrait};
use sea_orm::DatabaseConnection;

pub async fn query_config(db: &DatabaseConnection) -> Result<Json, AppError> {
    let homepage_data = homepage::Entity::find()
        .filter(homepage::Column::IsActive.eq(true))
        .one(db)
        .await
        .map_err(|e| AppError::program_with("查询首页配置失败", e))?
        .ok_or_else(|| AppError::business_wrong("未找到首页配置数据"))?;

    Ok(homepage_data.config)
}
pub async fn query_category(db: &DatabaseConnection) -> Result<Vec<CategoryItem>, AppError> {
    let result = query_active_categories(db).await?;
    Ok(result)
}
