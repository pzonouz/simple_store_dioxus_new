use crate::types::{Product, ProductCreate};
use dioxus::{prelude::*, CapturedError};
use uuid::Uuid;

#[server]
pub async fn get_products() -> Result<Vec<Product>, CapturedError> {
    use crate::database;
    let db = database::get_db().await;
    let products = sqlx::query_as!(
        Product,
        r#"SELECT
         p.id,
        p.name,
        p.count,
        p.price,
        p.description,
        p.image_url,
        p.category,
        COALESCE(c.name,'') as "category_name!"
        FROM products p
        LEFT JOIN categories c ON p.category=c.id"#
    )
    .fetch_all(db)
    .await?;
    Ok(products)
}
#[server]
pub async fn get_product(id: String) -> Result<Product, CapturedError> {
    use crate::database;
    let db = database::get_db().await;
    let id_uuid = Uuid::parse_str(&id)?;
    let category = sqlx::query_as!(
        Product,
        r#"SELECT
        p.id,
        p.name,
        p.count,
        p.price,
        p.description,
        p.image_url,
        p.category,
        COALESCE(c.name,'') as "category_name!"
        FROM products p
        LEFT JOIN categories c ON p.category=c.id
        WHERE p.id=$1
        "#,
        id_uuid
    )
    .fetch_one(db)
    .await?;
    Ok(category)
}
#[server]
pub async fn create_product(product: ProductCreate) -> Result<(), CapturedError> {
    use crate::database;
    let db = database::get_db().await;
    let _ = sqlx::query!(
        "INSERT INTO products (name,category,price,count,description,image_url) VALUES ($1,$2,$3,$4,$5,$6)",
        &product.name,
        &product.category,
        &product.price,
        &product.count,
        &product.description,
        &product.image_url
    )
    .execute(db)
    .await?;
    Ok(())
}
#[server]
pub async fn edit_product(product: ProductCreate, id: String) -> Result<(), CapturedError> {
    use crate::database;
    let db = database::get_db().await;
    let uuid_id = Uuid::parse_str(&id)?;
    let _ = sqlx::query!(
        "UPDATE products SET name=$2,category=$3,price=$4,count=$5,description=$6,image_url=$7
         WHERE id=$1",
        uuid_id,
        &product.name,
        &product.category,
        &product.price,
        &product.count,
        &product.description,
        product.image_url,
    )
    .execute(db)
    .await?;
    Ok(())
}
#[server]
pub async fn delete_product(id: String) -> Result<(), CapturedError> {
    use crate::database;
    let db = database::get_db().await;

    let uuid_id = Uuid::parse_str(&id)?;

    sqlx::query!("DELETE FROM products WHERE id = $1", uuid_id)
        .execute(db)
        .await?;
    Ok(())
}
