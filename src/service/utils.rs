use sea_orm::QueryFilter;
use sea_orm::{ColumnTrait, EntityTrait};
use sea_orm::{DatabaseConnection, QuerySelect};
use crate::common::AppError;
use crate::entities::categories;
use crate::objects::home_page::CategoryItem;

pub async fn query_active_categories(
    db: &DatabaseConnection,
) -> Result<Vec<CategoryItem>, AppError> {
    let result = categories::Entity::find()
        .select_only()
        .column(categories::Column::Id)
        .column(categories::Column::Name)
        .filter(categories::Column::IsActive.eq(true))
        .into_model::<CategoryItem>()
        .all(db)
        .await
        .map_err(|e| AppError::program_with("查询商品分类失败", e))?;
    Ok(result)
}
