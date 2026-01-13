mod auth;
mod handlers;
mod metrics;
mod middleware;
mod ml_client;
mod validation;

use axum::{
    routing::{get, post},
    Router,
};
use sqlx::mysql::MySqlPoolOptions;
use std::net::SocketAddr;
use tower_http::cors::{Any, CorsLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() {
    // Load environment variables
    dotenv::dotenv().ok();

    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "rust_api=info,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Initialize metrics
    metrics::init_metrics();

    // Initialize Database
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = MySqlPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await
        .expect("Failed to connect to database");
    
    tracing::info!("✅ Connected to MySQL database");

    // Shared State
    let state = auth::AppState { db: pool };

    // Configure CORS
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // Build router
    let app = Router::new()
        .route("/health", get(handlers::health_check))
        // Auth Routes
        .route("/auth/login", post(auth::login_handler))
        .route("/auth/register", post(auth::register_handler))
        // Protected Routes (TODO: Add middleware)
        .route("/predict", post(handlers::predict))
        .route("/explain", post(handlers::explain))
        .route("/stats", get(handlers::stats))
        .route("/metadata", get(handlers::metadata))
        .route("/metrics", get(handlers::metrics))
        .layer(cors)
        .layer(axum::middleware::from_fn(middleware::rate_limit))
        .layer(axum::middleware::from_fn(middleware::request_logger))
        .with_state(state);

    // Start server
    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    tracing::info!("🚀 Rust API Gateway listening on {}", addr);
    tracing::info!("📊 Metrics available at http://{}/metrics", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
