use sea_orm::FromQueryResult;
use serde::Serialize;

#[derive(Debug, FromQueryResult, Serialize)]
pub struct CategoryItem {
    pub id: i32,
    pub name: String,
}
