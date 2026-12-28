use dioxus::prelude::*;
use dioxus::CapturedError;

#[server]
pub async fn register_user(email: String, password: String) -> Result<(), CapturedError> {
    use crate::database::get_db;
    use argon2::{Argon2, PasswordHasher};
    let argon = Argon2::default();
    let pass_hash = argon.hash_password(&password.into_bytes())?.to_string();
    let db = get_db().await;
    sqlx::query!(
        "INSERT INTO users (email,password) VALUES ($1,$2)",
        email,
        pass_hash
    )
    .fetch_one(db)
    .await?;
    Ok(())
}

#[post("/api/login",session:tower_sessions::Session)]
pub async fn login_user(email: String, password: String) -> Result<(), CapturedError> {
    use crate::{database::get_db, types::LoginUser};
    use argon2::{Argon2, PasswordHash, PasswordVerifier};
    let argon = Argon2::default();
    let db = get_db().await;
    let user = sqlx::query_as!(
        LoginUser,
        "SELECT password FROM users WHERE email = $1",
        email
    )
    .fetch_one(db)
    .await?;
    let parsed_hash = PasswordHash::new(&user.password)?;
    argon.verify_password(&password.into_bytes(), &parsed_hash)?;
    session.cycle_id().await?;
    session.insert("user", email).await?;
    Ok(())
}

#[get("/api/me",session:tower_sessions::Session)]
pub async fn me() -> Result<Option<String>, CapturedError> {
    let user = session.get("user").await?;
    Ok(user)
}

#[get("/api/logout",session:tower_sessions::Session)]
pub async fn logout() -> Result<(), CapturedError> {
    session.flush().await?;
    Ok(())
}
