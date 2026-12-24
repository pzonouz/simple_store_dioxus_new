use dioxus::fullstack::MultipartFormData;
use dioxus::{prelude::*, CapturedError};

use crate::types::{File, FileCreate};

#[server]
pub async fn upload(mut form: MultipartFormData) -> Result<(), CapturedError> {
    println!("upload_trigged");
    while let Ok(Some(field)) = form.next_field().await {
        let name = field.name().unwrap_or("<none>").to_string();
        println!("{name}");
    }
    Ok(())
}

#[server]
pub async fn get_files() -> Result<Vec<File>, CapturedError> {
    use crate::database;
    let db = database::get_db().await;
    let files = sqlx::query_as!(File, "SELECT id,name,url FROM files")
        .fetch_all(db)
        .await?;
    Ok(files)
}
#[server]
pub async fn get_file(id: String) -> Result<File, CapturedError> {
    use uuid::Uuid;

    use crate::database;
    let db = database::get_db().await;
    let id_uuid = Uuid::parse_str(&id)?;
    let category = sqlx::query_as!(File, "SELECT id,name,url FROM files WHERE id=$1", id_uuid)
        .fetch_one(db)
        .await?;
    Ok(category)
}

#[server]
pub async fn create_file(file: FileCreate) -> Result<(), CapturedError> {
    use crate::database;
    let db = database::get_db().await;
    let _ = sqlx::query!(
        "INSERT INTO files (name,url) VALUES ($1,$2)",
        &file.name,
        file.url
    )
    .execute(db)
    .await?;
    Ok(())
}
#[server]
pub async fn edit_file(file: FileCreate, id: String) -> Result<(), CapturedError> {
    use uuid::Uuid;

    use crate::database;
    let db = database::get_db().await;
    let uuid_id = Uuid::parse_str(&id)?;
    let _ = sqlx::query!(
        "UPDATE files SET name=$1,url=$2
         WHERE id=$3",
        &file.name,
        file.url,
        uuid_id
    )
    .execute(db)
    .await?;
    Ok(())
}
#[server]
pub async fn delete_file(id: String) -> Result<(), CapturedError> {
    use crate::database;
    use uuid::Uuid;
    let db = database::get_db().await;
    let uuid_id = Uuid::parse_str(&id)?;
    sqlx::query!("DELETE FROM files WHERE id = $1", uuid_id)
        .execute(db)
        .await?;
    Ok(())
}
