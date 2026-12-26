use serde::{Deserialize, Serialize};
use validator::Validate;

#[derive(Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct FileType {
    pub id: uuid::Uuid,
    pub name: String,
    pub url: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize, Validate)]
pub struct FileCreate {
    #[validate(length(min = 1, message = "نام را وارد کنید"))]
    pub name: String,
    #[validate(length(min = 1, message = "فایل انتخاب کنید"))]
    pub url: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize, Validate)]
pub struct FileUpload {
    #[validate(length(min = 1, message = "نام را وارد کنید"))]
    pub name: String,
}
