use crate::types::{Category, CategoryCreate};
use dioxus::{prelude::*, CapturedError};
use uuid::Uuid;

#[server]
pub async fn get_categories() -> Result<Vec<Category>, CapturedError> {
    use crate::database;
    let db = database::get_db().await;
    let categories = sqlx::query_as!(
        Category,
        "SELECT c.id,c.name,c.parent,p.name as parent_name FROM categories c
         LEFT JOIN categories p ON p.id=c.parent"
    )
    .fetch_all(db)
    .await?;
    Ok(categories)
}
#[server]
pub async fn get_category(id: String) -> Result<Category, CapturedError> {
    use crate::database;
    let db = database::get_db().await;
    let id_uuid = Uuid::parse_str(&id)?;
    let category = sqlx::query_as!(
        Category,
        "SELECT c.id,c.name,c.parent,p.name as parent_name FROM categories c
         LEFT JOIN categories p ON p.id=c.parent WHERE c.id = $1",
        id_uuid
    )
    .fetch_one(db)
    .await?;
    Ok(category)
}
#[server]
pub async fn get_no_children_categories() -> Result<Vec<Category>, CapturedError> {
    use crate::database;
    let db = database::get_db().await;
    let categories = sqlx::query_as!(
        Category,
        "SELECT c.id,c.name,c.parent,'' as parent_name FROM categories c
        WHERE NOT EXISTS(
        SELECT 1 FROM categories ch WHERE ch.parent=c.id)"
    )
    .fetch_all(db)
    .await?;
    Ok(categories)
}
#[server]
pub async fn create_category(category: CategoryCreate) -> Result<(), CapturedError> {
    use crate::database;
    let db = database::get_db().await;
    let _ = sqlx::query!(
        "INSERT INTO categories (name,parent) VALUES ($1,$2)",
        &category.name,
        category.parent
    )
    .execute(db)
    .await?;
    Ok(())
}
#[server]
pub async fn edit_category(category: CategoryCreate, id: String) -> Result<(), CapturedError> {
    use crate::database;
    let db = database::get_db().await;
    let uuid_id = Uuid::parse_str(&id)?;
    let _ = sqlx::query!(
        "UPDATE categories SET name=$1,parent=$2
         WHERE id=$3",
        &category.name,
        category.parent,
        uuid_id
    )
    .execute(db)
    .await?;
    Ok(())
}
#[server]
pub async fn delete_category(id: String) -> Result<(), CapturedError> {
    use crate::database;
    let db = database::get_db().await;

    let uuid_id = Uuid::parse_str(&id)?;

    sqlx::query!("DELETE FROM categories WHERE id = $1", uuid_id)
        .execute(db)
        .await?;
    Ok(())
}
