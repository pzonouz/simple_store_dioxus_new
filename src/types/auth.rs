pub struct User {
    id: uuid::Uuid,
    email: String,
    first_name: String,
    last_name: String,
    phone: String,
    address: String,
}
pub struct LoginUser {
    pub password: String,
}

pub struct CreateUser {
    email: String,
    first_name: String,
    last_name: String,
    phone: String,
    address: String,
}
