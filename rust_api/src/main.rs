mod models;
mod handlers;
mod routes;
mod auth;

use axum::Router;
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use std::env;
use dotenvy::dotenv;
use tracing_subscriber;

type Db = PgPool;

fn init_tracing() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();
}

#[tokio::main]
async fn main() {
    dotenv().ok();
    init_tracing();
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let db: Db = PgPoolOptions::new().max_connections(5).connect(&database_url).await.expect("❌ Failed to connect to PostgreSQL");

    let app: Router = routes::create_routes(db);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("Failed to bind port 3000");

    println!("Server running on http://127.0.0.1:3000");

    axum::serve(listener, app).await.unwrap();
}
