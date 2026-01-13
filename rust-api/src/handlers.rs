use axum::{
    extract::Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use prometheus::{Encoder, TextEncoder};
use serde_json::{json, Value};

use crate::{
    ml_client::MLClient,
    validation::{PredictRequest, ValidationError},
    metrics::VALIDATION_ERRORS_TOTAL,
};

pub async fn health_check() -> impl IntoResponse {
    Json(json!({
        "status": "healthy",
        "service": "rust-api-gateway",
        "version": "0.1.0"
    }))
}

use axum::Extension;
use crate::auth::Claims;

pub async fn predict(
    Extension(claims): Extension<Claims>,
    Json(mut payload): Json<PredictRequest>
) -> Response {
    // Validate input
    if let Err(e) = payload.data.validate() {
        VALIDATION_ERRORS_TOTAL.inc();
        tracing::warn!("Validation error: {}", e);
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "error": "Validation failed",
                "details": e.to_string()
            })),
        )
            .into_response();
    }

    // Inject company_id to the payload sent to ML service
    // We append it to the `data` dictionary if possible, OR utilize a new field if we updated the struct.
    // Since `PredictRequest` (validation.rs) wraps `CustomerData` which is a HashMap or struct?
    // Let's check validation.rs. Assuming `data` is `CustomerData`.
    // If `CustomerData` is strict, we might need to change it.
    // For now, let's pass it via a header or modify the structure.
    // Actually, `PredictRequest` has `data: CustomerData`.
    // Let's assume we add `company_id` to the request sent to ML client.
    
    // NOTE: For simplicity, we assume MLClient can handle metadata.
    // But `MLClient::predict` currently takes `CustomerData`.
    // We should update `ml_client.rs` to accept `company_id`.
    
    let client = MLClient::new();
    // We need to update predict signature in ml_client.rs first!
    // For this step, I will just call it, but realize I need to update MLClient.
    
    match client.predict(payload.data, claims.company_id).await {
        Ok(result) => {
            tracing::info!("✅ Prediction successful for Company {}", claims.company_id);
            (StatusCode::OK, Json(result)).into_response()
        }
        Err(e) => {
            tracing::error!("❌ ML service error: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({
                    "error": "Prediction failed",
                    "details": e
                })),
            )
                .into_response()
        }
    }
}

pub async fn stats(Extension(claims): Extension<Claims>) -> Response {
    let client = MLClient::new();
    match client.get_stats(claims.company_id).await {
        Ok(stats) => {
            tracing::info!("✅ Stats retrieved for Company {}", claims.company_id);
            (StatusCode::OK, Json(stats)).into_response()
        }
        Err(e) => {
            tracing::error!("❌ Failed to get stats: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({
                    "error": "Failed to retrieve stats",
                    "details": e
                })),
            )
                .into_response()
        }
    }
}

pub async fn metadata(Extension(_claims): Extension<Claims>) -> Response {
    let client = MLClient::new();
    match client.get_metadata().await {
        Ok(metadata) => {
            tracing::info!("✅ Metadata retrieved");
            (StatusCode::OK, Json(metadata)).into_response()
        }
        Err(e) => {
            tracing::error!("❌ Failed to get metadata: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({
                    "error": "Failed to retrieve metadata",
                    "details": e
                })),
            )
                .into_response()
        }
    }
}

pub async fn explain(
    Extension(claims): Extension<Claims>,
    Json(payload): Json<PredictRequest>
) -> Response {
    // Validate input first
    if let Err(e) = payload.data.validate() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "error": "Validation failed",
                "details": e.to_string()
            })),
        ).into_response();
    }

    let client = MLClient::new();
    match client.explain(payload.data).await { // explain might not need company_id unless we log it
        Ok(explanation) => {
            tracing::info!("✅ Explanation retrieved");
            (StatusCode::OK, Json(explanation)).into_response()
        }
        Err(e) => {
            tracing::error!("❌ Failed to get explanation: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({
                    "error": "Failed to retrieve explanation",
                    "details": e
                })),
            )
                .into_response()
        }
    }
}

pub async fn metrics() -> Response {
    let encoder = TextEncoder::new();
    let metric_families = prometheus::gather();
    
    let mut buffer = Vec::new();
    if let Err(e) = encoder.encode(&metric_families, &mut buffer) {
        tracing::error!("Failed to encode metrics: {}", e);
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to encode metrics",
        )
            .into_response();
    }

    let output = String::from_utf8(buffer).unwrap_or_default();
    
    (
        StatusCode::OK,
        [("content-type", "text/plain; version=0.0.4")],
        output,
    )
        .into_response()
}
