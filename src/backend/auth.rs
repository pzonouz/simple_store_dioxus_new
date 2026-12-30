use dioxus::prelude::*;
use dioxus::CapturedError;
use jiff::Timestamp;
use jiff::ToSpan;
use jiff::ZonedDateTime;

use crate::types::Me;
#[server]
pub async fn mail_send_by_gmail(
    from: String,
    from_email: String,
    to: String,
    to_email: String,
    subject: String,
    html_body: String,
    text_body: String,
) -> Result<(), CapturedError> {
    use mail_send::{mail_builder::MessageBuilder, SmtpClientBuilder};
    use std::env::var;
    let gmail_username = var("GMAIL_USERNAME").expect("no GMAIL_USERNAME");
    let gmail_password = var("GMAIL_PASSWORD").expect("no GMAIL_PASSWORD");
    // Build a simple multipart message
    let message = MessageBuilder::new()
        .from((from, from_email))
        .to(vec![(to, to_email)])
        .subject(subject)
        .html_body(html_body)
        .text_body(text_body);

    let mut conn = SmtpClientBuilder::new("smtp.gmail.com", 587)
        .unwrap()
        .implicit_tls(false)
        .credentials((gmail_username.as_str(), gmail_password.as_str()))
        .connect()
        .await?;
    conn.send(message).await?;
    Ok(())
}
#[server]
pub async fn user_activation_mail_send(
    token: String,
    first_name: Option<String>,
    email: String,
) -> Result<(), CapturedError> {
    use std::env::var;
    let base_url = var("BASE_URL").expect("no BASE_URL");
    let store_name = var("STORE_NAME").expect("no STORE_NAME");
    let store_email = var("STORE_EMAIL").expect("no STORE_EMAIL");
    let template = format!(
        r#"
    <a href="{}/auth/activation/{}">برای فعالسازی کلیک کنید</a>
    "#,
        base_url, token
    );
    mail_send_by_gmail(
        store_name,
        store_email,
        first_name.unwrap_or(email.clone()),
        email,
        "ایمیل فعالسازی حساب".to_string(),
        template.to_string(),
        "".to_string(),
    )
    .await?;
    Ok(())
}

#[server]
pub async fn user_reset_password_send(token: String, email: String) -> Result<(), CapturedError> {
    use std::env::var;
    let base_url = var("BASE_URL").expect("no BASE_URL");
    let store_name = var("STORE_NAME").expect("no STORE_NAME");
    let store_email = var("STORE_EMAIL").expect("no STORE_EMAIL");
    let template = format!(
        r#"
    <a href="{}/auth/reset-password-callback/{}">برای بازنشانی پسورد کلیک کنید</a>
    "#,
        base_url, token
    );
    mail_send_by_gmail(
        store_name,
        store_email,
        "".to_string(),
        email,
        "ایمیل بازنشانی پسورد".to_string(),
        template.to_string(),
        "".to_string(),
    )
    .await?;
    Ok(())
}
#[server]
pub async fn register_user(email: String, password: String) -> Result<(), CapturedError> {
    use std::ops::Add;

    use crate::database::get_db;
    use argon2::{Argon2, PasswordHasher};
    use sqlx::types::time;
    let argon = Argon2::default();
    let pass_hash = argon.hash_password(&password.into_bytes())?.to_string();
    let db = get_db().await;
    let now = ZonedDateTime::now();
    let span = 3.day();
    let expiration_datetime = now.add(span).timestamp();
    let expiration_offsetdatetime =
        time::OffsetDateTime::from_unix_timestamp_nanos(expiration_datetime.as_nanosecond())
            .unwrap();
    let token = &&uuid::Uuid::new_v4().to_string().replace("-", "")[..16];
    //Delete not activated email and replace on next lines
    sqlx::query!(
        "DELETE FROM users WHERE email=$1 AND is_active=false",
        email
    )
    .execute(db)
    .await?;

    sqlx::query!(
        "INSERT INTO users (email,password,token,token_expiration_date) VALUES ($1,$2,$3,$4)",
        email,
        pass_hash,
        token,
        expiration_offsetdatetime
    )
    .execute(db)
    .await?;
    user_activation_mail_send(token.to_string(), None, email.clone()).await?;

    Ok(())
}

#[server]
pub async fn reset_password(email: String) -> Result<(), CapturedError> {
    use std::ops::Add;

    use crate::database::get_db;
    use sqlx::types::time;
    let db = get_db().await;
    let now = ZonedDateTime::now();
    let span = 3.day();
    let expiration_datetime = now.add(span).timestamp();
    let expiration_offsetdatetime =
        time::OffsetDateTime::from_unix_timestamp_nanos(expiration_datetime.as_nanosecond())
            .unwrap();
    let token = &&uuid::Uuid::new_v4().to_string().replace("-", "")[..16];
    sqlx::query!(
        "UPDATE users SET token=$1 ,token_expiration_date=$2",
        token,
        expiration_offsetdatetime
    )
    .execute(db)
    .await?;
    user_reset_password_send(token.to_string(), email).await?;

    Ok(())
}
#[server]
pub async fn reset_password_callback(token: String, password: String) -> Result<(), CapturedError> {
    use argon2::{Argon2, PasswordHasher};

    use crate::database::get_db;
    let db = get_db().await;
    let now = Timestamp::now().as_nanosecond();
    let row = sqlx::query!(
        "SELECT token_expiration_date FROM users WHERE token=$1",
        token,
    )
    .fetch_optional(db)
    .await?;
    match row {
        Some(v) => {
            let token_expiration_date = v.token_expiration_date.unwrap().unix_timestamp_nanos();
            if token_expiration_date < now {
                return Err(CapturedError::from_display(
                    "توکن منقضی شده است".to_string(),
                ));
            }
            let argon = Argon2::default();
            let password_hash = argon.hash_password(&password.into_bytes())?.to_string();
            sqlx::query!(
                "UPDATE users SET password=$1 WHERE token=$2",
                password_hash,
                token,
            )
            .execute(db)
            .await?;

            sqlx::query!("UPDATE users SET token='' WHERE token=$1", token,)
                .execute(db)
                .await?;
        }
        None => {
            return Err(CapturedError::from_display("توکن نا معتبر"));
        }
    }

    Ok(())
}
#[server]
pub async fn activate_user(token: String) -> Result<(), CapturedError> {
    use crate::database::get_db;

    let db = get_db().await;
    let row = sqlx::query!(
        "SELECT token_expiration_date FROM users WHERE token=$1",
        token,
    )
    .fetch_one(db)
    .await?;
    let now = Timestamp::now().as_nanosecond();
    let token_expiration_date = row.token_expiration_date.unwrap().unix_timestamp_nanos();
    if token_expiration_date < now {
        return Err(CapturedError::from_display(
            "توکن منقضی شده است. دوباره ثبت نام کنید".to_string(),
        ));
    }

    sqlx::query!("UPDATE users SET is_active=True WHERE token=$1", token)
        .execute(db)
        .await?;
    sqlx::query!("UPDATE users SET token='' WHERE token=$1", token)
        .execute(db)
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
        "SELECT password FROM users WHERE email = $1 AND is_active=True",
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
