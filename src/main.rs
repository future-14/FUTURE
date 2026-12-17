use archive::{database, server};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db = database::connect().await?;
    let site = archive::site::Site::new(env::var("PUBLIC_ORIGIN").ok().as_deref())?;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8787").await?;
    println!("Local: http://{}", listener.local_addr()?);
    axum::serve(listener, server::app(db, site))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}
