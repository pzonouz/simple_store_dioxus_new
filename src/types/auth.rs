use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
pub struct Me {
    pub email: String,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
}
pub struct LoginUser {
    pub password: String,
}
