use crate::common::AppError;
use crate::entities::{
    attribute_values, attributes, product_metadata, product_skus, products, sku_attribute_values,
};
use crate::objects::home_page::CategoryItem;
use crate::objects::main_page::{
    AttributeValue, CategoryProduct, ProductAttribute, ProductDetail, ProductMetadata, ProductSku,
};
use crate::service::utils::query_active_categories;
use sea_orm::{ColumnTrait, EntityTrait};
use sea_orm::{DatabaseConnection, QuerySelect};
use sea_orm::{QueryFilter, QueryOrder};

pub async fn query_category(db: &DatabaseConnection) -> Result<Vec<CategoryItem>, AppError> {
    let result = query_active_categories(db).await?;
    Ok(result)
}

pub async fn query_category_detail_paginated(
    db: &DatabaseConnection,
    id: i32,
    page: u64,
    page_size: u64,
) -> Result<Vec<CategoryProduct>, AppError> {
    let limit = Some(page_size);
    let offset = Some((page - 1) * page_size);

    let result = products::Entity::find()
        .select_only()
        .column(products::Column::Id)
        .column(products::Column::Name)
        .column(products::Column::Description)
        .column(products::Column::BasePrice)
        .filter(products::Column::CategoryId.eq(id))
        .filter(products::Column::IsActive.eq(true))
        .limit(limit)
        .offset(offset)
        .into_model::<CategoryProduct>()
        .all(db)
        .await
        .map_err(|e| AppError::program_with("查询分类商品分页失败", e))?;

    Ok(result)
}

pub async fn query_products_paginated(
    db: &DatabaseConnection,
    page: u64,
    page_size: u64,
) -> Result<Vec<CategoryProduct>, AppError> {
    let limit = Some(page_size);
    let offset = Some((page - 1) * page_size);

    let result = products::Entity::find()
        .select_only()
        .column(products::Column::Id)
        .column(products::Column::Name)
        .column(products::Column::Description)
        .column(products::Column::BasePrice)
        .filter(products::Column::IsActive.eq(true))
        .limit(limit)
        .offset(offset)
        .into_model::<CategoryProduct>()
        .all(db)
        .await
        .map_err(|e| AppError::program_with("查询商品分页失败", e))?;

    Ok(result)
}
pub async fn query_product_detail(
    db: &DatabaseConnection,
    id: i32,
) -> Result<ProductDetail, AppError> {
    // 1. Fetch product
    let product = products::Entity::find_by_id(id)
        .one(db)
        .await
        .map_err(|e| AppError::program_with("未发现商品", e))?
        .ok_or(AppError::business_wrong("商品不存在"))?;

    // 2. Fetch metadata
    let metadata = product_metadata::Entity::find()
        .filter(product_metadata::Column::ProductId.eq(id))
        .one(db)
        .await
        .map_err(|e| AppError::program_with("查询商品 metadata 失败", e))?;

    // 3. Fetch attributes and values
    let attributes_with_values = fetch_attributes_with_values(&db, id).await?;

    // 4. Fetch SKUs and their attribute values
    let skus = fetch_skus_with_attributes(&db, id).await?;

    let detail = ProductDetail {
        id: product.id,
        name: product.name,
        description: product.description,
        category_id: product.category_id,
        base_price: product.base_price,
        metadata: metadata.map(|m| ProductMetadata {
            specs: m.specs,
            images: m.images,
            description: m.description,
            member_benefits: m.member_benefits,
        }),
        attributes: attributes_with_values,
        skus,
    };
    Ok(detail)
}

async fn fetch_attributes_with_values(
    db: &DatabaseConnection,
    product_id: i32,
) -> Result<Vec<ProductAttribute>, AppError> {
    // 查询所有属性
    let attrs = attributes::Entity::find()
        .filter(attributes::Column::ProductId.eq(product_id))
        .order_by_asc(attributes::Column::SortOrder)
        .all(db)
        .await
        .map_err(|e| AppError::program_with("查询所有属性失败", e))?;

    let mut result = Vec::new();

    for attr in attrs {
        // 对每个属性，查询其属性值
        let values = attribute_values::Entity::find()
            .filter(attribute_values::Column::AttributeId.eq(attr.id))
            .order_by_asc(attribute_values::Column::SortOrder)
            .all(db)
            .await
            .map_err(|e| AppError::program_with("查询属性值失败", e))?;

        result.push(ProductAttribute {
            id: attr.id,
            name: attr.name,
            sort_order: attr.sort_order,
            values: values
                .into_iter()
                .map(|val| AttributeValue {
                    id: val.id,
                    value: val.value,
                    sort_order: val.sort_order,
                })
                .collect(),
        });
    }
    Ok(result)
}

async fn fetch_skus_with_attributes(
    db: &DatabaseConnection,
    product_id: i32,
) -> Result<Vec<ProductSku>, AppError> {
    // 查询该产品所有 SKU
    let skus = product_skus::Entity::find()
        .filter(product_skus::Column::ProductId.eq(product_id))
        .all(db)
        .await
        .map_err(|e| AppError::program_with("查询该产品所有SKU失败", e))?;

    let mut result = Vec::new();

    for sku in skus {
        // 对每个 SKU 查询对应的属性值ID
        let attr_values = sku_attribute_values::Entity::find()
            .filter(sku_attribute_values::Column::SkuId.eq(sku.id))
            .all(db)
            .await
            .map_err(|e| AppError::program_with("查询SKU查询对应的属性值ID", e))?;
        let value_ids = attr_values
            .into_iter()
            .map(|av| av.attribute_value_id)
            .collect();
        result.push(ProductSku {
            id: sku.id,
            sku_code: sku.sku_code,
            price: sku.price,
            stock: sku.stock,
            attribute_value_ids: value_ids,
        });
    }
    Ok(result)
}
