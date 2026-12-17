use crate::contact::Inquiry;
use sqlx::{MySqlConnection, MySqlPool, mysql::MySqlPoolOptions};
use std::time::Duration;

pub async fn connect() -> Result<MySqlPool, Box<dyn std::error::Error>> {
    let _ = dotenvy::dotenv();
    let url = std::env::var("DATABASE_URL")?;
    let pool = MySqlPoolOptions::new()
        .max_connections(6)
        .acquire_timeout(Duration::from_secs(4))
        .connect(&url)
        .await?;
    Ok(pool)
}

pub async fn write(db: &mut MySqlConnection, data: &Inquiry) -> sqlx::Result<usize> {
    let (accepted,): (i32,) = sqlx::query_as("CALL submit_inquiry(?, ?, ?)")
        .bind(&data.name)
        .bind(&data.email)
        .bind(&data.message)
        .fetch_one(db)
        .await?;
    Ok(accepted as usize)
}

pub async fn submit(pool: &MySqlPool, data: &Inquiry) -> sqlx::Result<usize> {
    let mut tx = pool.begin().await?;
    let result = write(&mut tx, data).await?;
    tx.commit().await?;
    Ok(result)
}
