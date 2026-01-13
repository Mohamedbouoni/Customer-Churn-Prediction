use axum::{
    body::Body,
    extract::Request,
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
};
use governor::{
    clock::DefaultClock,
    state::{InMemoryState, NotKeyed},
    Quota, RateLimiter,
};
use std::{num::NonZeroU32, sync::Arc, time::Instant};
use once_cell::sync::Lazy;

use crate::metrics::{ACTIVE_CONNECTIONS, HTTP_REQUESTS_TOTAL, HTTP_REQUEST_DURATION, RATE_LIMIT_EXCEEDED_TOTAL};

// Rate limiter: 100 requests per minute
static RATE_LIMITER: Lazy<Arc<RateLimiter<NotKeyed, InMemoryState, DefaultClock>>> =
    Lazy::new(|| {
        let quota = Quota::per_minute(NonZeroU32::new(100).unwrap());
        Arc::new(RateLimiter::direct(quota))
    });

pub async fn rate_limit(request: Request, next: Next) -> Response {
    if RATE_LIMITER.check().is_err() {
        RATE_LIMIT_EXCEEDED_TOTAL.inc();
        tracing::warn!("⚠️  Rate limit exceeded");
        return (
            StatusCode::TOO_MANY_REQUESTS,
            "Rate limit exceeded. Maximum 100 requests per minute.",
        )
            .into_response();
    }

    next.run(request).await
}

// Auth middleware
use jsonwebtoken::{decode, DecodingKey, Validation};
use crate::auth::Claims;
use axum::{
    extract::{Request},
    middleware::Next,
    response::Response,
    http::{header, StatusCode},
};

const JWT_SECRET: &[u8] = b"secret_key_change_this_in_production"; // TODO: Use env

pub async fn auth_middleware(mut request: Request, next: Next) -> Result<Response, StatusCode> {
    let auth_header = request.headers()
        .get(header::AUTHORIZATION)
        .and_then(|header| header.to_str().ok());

    match auth_header {
        Some(auth_header) if auth_header.starts_with("Bearer ") => {
            let token = &auth_header[7..];
            // Validate token
            let token_data = decode::<Claims>(
                token,
                &DecodingKey::from_secret(JWT_SECRET),
                &Validation::default(),
            ).map_err(|_| StatusCode::UNAUTHORIZED)?;

            // Inject claims into request extensions
            request.extensions_mut().insert(token_data.claims);
            
            Ok(next.run(request).await)
        }
        _ => Err(StatusCode::UNAUTHORIZED),
    }
}

pub async fn request_logger(request: Request, next: Next) -> Response {
    let method = request.method().clone();
    let uri = request.uri().clone();
    let start = Instant::now();

    // Increment active connections
    ACTIVE_CONNECTIONS.inc();

    let response = next.run(request).await;

    // Decrement active connections
    ACTIVE_CONNECTIONS.dec();

    let elapsed = start.elapsed();
    let status = response.status();

    // Record metrics
    HTTP_REQUESTS_TOTAL
        .with_label_values(&[
            method.as_str(),
            uri.path(),
            status.as_str(),
        ])
        .inc();

    HTTP_REQUEST_DURATION
        .with_label_values(&[method.as_str(), uri.path()])
        .observe(elapsed.as_secs_f64());

    tracing::info!(
        "{} {} - {} - {:.3}s",
        method,
        uri,
        status,
        elapsed.as_secs_f64()
    );

    response
}
