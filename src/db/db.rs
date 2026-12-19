use sqlx::postgres::{PgPool, PgPoolOptions};
use std::env;
use tokio::sync::OnceCell;

static POOL: OnceCell<PgPool> = OnceCell::const_new();

async fn init_db() -> &'static PgPool {
    POOL.get_or_init(|| async {
        PgPoolOptions::new()
            .max_connections(5)
            .connect(&env::var("DATABASE_URL".to_string()).unwrap())
            .await
            .expect("Cannot conenct DB")
    })
    .await
}
pub async fn get_db() -> &'static PgPool {
    init_db().await;
    POOL.get().unwrap()
}
