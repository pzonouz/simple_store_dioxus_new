use dioxus::prelude::*;
use dioxus::CapturedError;

use crate::types::Me;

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
    println!("Trigged");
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
    session.insert("user", email).await?;
    Ok(())
}

#[get("/api/me",session:tower_sessions::Session)]
pub async fn me() -> Result<Option<Me>, CapturedError> {
    use crate::database::get_db;
    let email: Option<String> = session.get("user").await?;
    if email.is_some() {
        let Some(v) = email else { return Ok(None) };
        let db = get_db().await;
        let user = sqlx::query_as!(
            Me,
            "SELECT email,first_name,last_name,phone,address,is_admin FROM users WHERE email = $1",
            v
        )
        .fetch_one(db)
        .await?;
        Ok(Some(user))
    } else {
        Ok(None)
    }
}

#[get("/api/logout",session:tower_sessions::Session)]
pub async fn logout() -> Result<(), CapturedError> {
    session.flush().await?;
    Ok(())
}
