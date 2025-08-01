use sea_orm::FromQueryResult;
use sea_orm::prelude::{Decimal, Json};
use serde::{Deserialize, Serialize};

#[derive(Debug, FromQueryResult, Serialize)]
pub struct CategoryProduct {
    pub id: i32,
    pub name: String,
    pub description: Option<String>,
    pub base_price: Decimal,
}

#[derive(Serialize)]
pub struct ProductDetail {
    pub id: i32,
    pub name: String,
    pub description: Option<String>,
    pub category_id: Option<i32>,
    pub base_price: Decimal,
    pub metadata: Option<ProductMetadata>,
    pub attributes: Vec<ProductAttribute>,
    pub skus: Vec<ProductSku>,
}

#[derive(Serialize)]
pub struct ProductMetadata {
    pub specs: Option<Json>,
    pub images: Option<Json>,
    pub description: Option<String>,
    pub member_benefits: Option<Json>,
}

#[derive(Serialize)]
pub struct ProductAttribute {
    pub id: i32,
    pub name: String,
    pub sort_order: Option<i32>,
    pub values: Vec<AttributeValue>,
}

#[derive(Serialize)]
pub struct AttributeValue {
    pub id: i32,
    pub value: String,
    pub sort_order: Option<i32>,
}

#[derive(Serialize)]
pub struct ProductSku {
    pub id: i32,
    pub sku_code: String,
    pub price: Decimal,
    pub stock: Option<i32>,
    pub attribute_value_ids: Vec<i32>,
}
#[derive(Deserialize)]
pub struct PaginationParams {
    pub page: u64,
    pub page_size: u64,
}
