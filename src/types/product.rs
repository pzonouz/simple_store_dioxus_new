use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Serialize, Deserialize, Default, Debug)]
pub struct Product {
    pub id: uuid::Uuid,
    pub name: String,
    pub count: String,
    pub price: String,
    pub description: String,
    pub image_url: String,
    pub category: uuid::Uuid,
    pub category_name: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct ProductCreate {
    pub name: String,
    pub count: String,
    pub price: String,
    pub image_url: String,
    pub description: String,
    pub category: uuid::Uuid,
}
