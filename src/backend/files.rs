use dioxus::{fullstack::MultipartFormData, prelude::*, CapturedError};
use mimetype_detector::MimeKind;
use std::fs::{self, File};
use std::{env, io::Write};

use crate::types::{FileType, FileUpload};

#[server]
pub async fn get_files() -> Result<Vec<FileType>, CapturedError> {
    use crate::database;
    let db = database::get_db().await;
    let files = sqlx::query_as!(FileType, "SELECT id,name,url FROM files")
        .fetch_all(db)
        .await?;
    Ok(files)
}
#[server]
pub async fn get_file(id: String) -> Result<FileType, CapturedError> {
    use uuid::Uuid;

    use crate::database;
    let db = database::get_db().await;
    let id_uuid = Uuid::parse_str(&id)?;
    let category = sqlx::query_as!(
        FileType,
        "SELECT id,name,url FROM files WHERE id=$1",
        id_uuid
    )
    .fetch_one(db)
    .await?;
    Ok(category)
}
#[server]
pub async fn create_file(mut form: MultipartFormData) -> Result<(), CapturedError> {
    use crate::database;
    let mut main_file_name = "".to_string();
    let mut main_name = "".to_string();
    let current_dir = env::current_dir()?;
    let current_dir_string = current_dir.clone().into_string().unwrap();
    while let Ok(Some(field)) = form.next_field().await {
        let name = field.name().map(str::to_owned).unwrap_or("".to_string());
        match name.as_str() {
            "name" => {
                let text = field.text().await?;
                main_name = text;
            }
            "file" => {
                let file_name = field
                    .file_name()
                    .map(str::to_owned)
                    .unwrap_or("".to_string());
                if !file_name.is_empty() {
                    use mimetype_detector::detect;
                    let bytes = field.bytes().await?;
                    let mime_type = detect(&bytes);
                    let mime_type_kind = mime_type.kind();
                    if mime_type_kind == MimeKind::IMAGE || mime_type_kind == MimeKind::DOCUMENT {
                        let mime_type_ext = mime_type.extension();
                        main_file_name =
                            uuid::Uuid::new_v4().to_string()[..16].replace("-", "") + mime_type_ext;
                        let path = format!("{}/uploads/{}", current_dir_string, main_file_name);
                        let mut fd: File = File::create_new(path)?;
                        fd.write_all(&bytes)?;
                    } else {
                        return Err(CapturedError::msg("Unsupported MimeType"));
                    }
                }
            }
            _ => {}
        }
    }

    let file_url = format!("uploads/{}", main_file_name);
    let db = database::get_db().await;
    let _ = sqlx::query!(
        "INSERT INTO files (name,url) VALUES ($1,$2)",
        main_name,
        file_url
    )
    .execute(db)
    .await?;
    Ok(())
}
#[server]
pub async fn edit_file(file: FileUpload, id: uuid::Uuid) -> Result<(), CapturedError> {
    use crate::database;
    let db = database::get_db().await;
    let _ = sqlx::query!(
        "UPDATE files SET name=$2
         WHERE id=$1",
        id,
        &file.name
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
    let file = get_file(id).await?;
    let current_dir = env::current_dir()?;
    let current_dir_str = current_dir.to_str().unwrap();
    let path = current_dir_str.to_string() + "/" + &file.url;
    println!("{path}");
    fs::remove_file(path)?;
    sqlx::query!("DELETE FROM files WHERE id = $1", uuid_id)
        .execute(db)
        .await?;
    Ok(())
}
