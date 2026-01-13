use prometheus::{
    register_counter_vec, register_histogram_vec, register_int_counter, register_int_gauge,
    CounterVec, Histogram, HistogramVec, IntCounter, IntGauge,
};
use once_cell::sync::Lazy;

// HTTP request metrics
pub static HTTP_REQUESTS_TOTAL: Lazy<CounterVec> = Lazy::new(|| {
    register_counter_vec!(
        "http_requests_total",
        "Total number of HTTP requests",
        &["method", "endpoint", "status"]
    )
    .unwrap()
});

pub static HTTP_REQUEST_DURATION: Lazy<HistogramVec> = Lazy::new(|| {
    register_histogram_vec!(
        "http_request_duration_seconds",
        "HTTP request latency in seconds",
        &["method", "endpoint"]
    )
    .unwrap()
});

pub static ACTIVE_CONNECTIONS: Lazy<IntGauge> = Lazy::new(|| {
    register_int_gauge!(
        "active_connections",
        "Number of active HTTP connections"
    )
    .unwrap()
});

// ML service metrics
pub static ML_SERVICE_CALLS_TOTAL: Lazy<CounterVec> = Lazy::new(|| {
    register_counter_vec!(
        "ml_service_calls_total",
        "Total calls to ML service",
        &["endpoint", "status"]
    )
    .unwrap()
});

pub static ML_SERVICE_DURATION: Lazy<HistogramVec> = Lazy::new(|| {
    register_histogram_vec!(
        "ml_service_duration_seconds",
        "ML service call duration",
        &["endpoint"]
    )
    .unwrap()
});

// Validation metrics
pub static VALIDATION_ERRORS_TOTAL: Lazy<IntCounter> = Lazy::new(|| {
    register_int_counter!(
        "validation_errors_total",
        "Total number of validation errors"
    )
    .unwrap()
});

// Rate limit metrics
pub static RATE_LIMIT_EXCEEDED_TOTAL: Lazy<IntCounter> = Lazy::new(|| {
    register_int_counter!(
        "rate_limit_exceeded_total",
        "Total number of rate limit exceeded responses"
    )
    .unwrap()
});

pub fn init_metrics() {
    // Initialize all metrics by accessing them
    Lazy::force(&HTTP_REQUESTS_TOTAL);
    Lazy::force(&HTTP_REQUEST_DURATION);
    Lazy::force(&ACTIVE_CONNECTIONS);
    Lazy::force(&ML_SERVICE_CALLS_TOTAL);
    Lazy::force(&ML_SERVICE_DURATION);
    Lazy::force(&VALIDATION_ERRORS_TOTAL);
    Lazy::force(&RATE_LIMIT_EXCEEDED_TOTAL);
    
    tracing::info!("📊 Prometheus metrics initialized");
}
