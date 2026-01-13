use reqwest::Client;
use serde_json::Value;
use std::time::Duration;
use std::env;
use crate::validation::CustomerData;
use crate::metrics::{ML_SERVICE_CALLS_TOTAL, ML_SERVICE_DURATION};

pub struct MLClient {
    client: Client,
    base_url: String,
}

impl MLClient {
    pub fn new() -> Self {
        let base_url = env::var("ML_SERVICE_URL")
            .unwrap_or_else(|_| "http://ml-service:8001".to_string());

        let client = Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .unwrap();

        Self { client, base_url }
    }

    pub async fn predict(&self, data: CustomerData, company_id: i32) -> Result<Value, String> {
        let url = format!("{}/predict", self.base_url);
        let timer = ML_SERVICE_DURATION
            .with_label_values(&["predict"])
            .start_timer();

        let payload = serde_json::json!({
            "data": data,
            "company_id": company_id
        });

        tracing::debug!("Calling ML service: {}", url);

        let response = self
            .client
            .post(&url)
            .json(&payload)
            .send()
            .await;

        let result = match response {
            Ok(resp) => {
                let status = resp.status();
                ML_SERVICE_CALLS_TOTAL
                    .with_label_values(&["predict", status.as_str()])
                    .inc();

                if status.is_success() {
                    resp.json::<Value>()
                        .await
                        .map_err(|e| format!("Failed to parse ML response: {}", e))
                } else {
                    Err(format!("ML service error: {}", status))
                }
            }
            Err(e) => {
                ML_SERVICE_CALLS_TOTAL
                    .with_label_values(&["predict", "error"])
                    .inc();
                Err(format!("Failed to call ML service: {}", e))
            }
        };

        timer.observe_duration();
        result
    }

    pub async fn get_stats(&self, company_id: i32) -> Result<Value, String> {
        let url = format!("{}/stats?company_id={}", self.base_url, company_id);
        let timer = ML_SERVICE_DURATION
            .with_label_values(&["stats"])
            .start_timer();

        tracing::debug!("Calling ML service: {}", url);

        let response = self.client.get(&url).send().await;

        let result = match response {
            Ok(resp) => {
                let status = resp.status();
                ML_SERVICE_CALLS_TOTAL
                    .with_label_values(&["stats", status.as_str()])
                    .inc();

                if status.is_success() {
                    resp.json::<Value>()
                        .await
                        .map_err(|e| format!("Failed to parse stats response: {}", e))
                } else {
                    Err(format!("ML service error: {}", status))
                }
            }
            Err(e) => {
                ML_SERVICE_CALLS_TOTAL
                    .with_label_values(&["stats", "error"])
                    .inc();
                Err(format!("Failed to call ML service: {}", e))
            }
        };

        timer.observe_duration();
        result
    }

    pub async fn get_metadata(&self) -> Result<Value, String> {
        let url = format!("{}/metadata", self.base_url);
        let timer = ML_SERVICE_DURATION
            .with_label_values(&["metadata"])
            .start_timer();

        tracing::debug!("Calling ML service: {}", url);
        let response = self.client.get(&url).send().await;

        let result = match response {
            Ok(resp) => {
                let status = resp.status();
                ML_SERVICE_CALLS_TOTAL
                    .with_label_values(&["metadata", status.as_str()])
                    .inc();

                if status.is_success() {
                    resp.json::<Value>()
                        .await
                        .map_err(|e| format!("Failed to parse metadata response: {}", e))
                } else {
                    Err(format!("ML service error: {}", status))
                }
            }
            Err(e) => {
                ML_SERVICE_CALLS_TOTAL
                    .with_label_values(&["metadata", "error"])
                    .inc();
                Err(format!("Failed to call ML service: {}", e))
            }
        };

        timer.observe_duration();
        result
    }

    pub async fn explain(&self, data: CustomerData) -> Result<Value, String> {
        let url = format!("{}/explain", self.base_url);
        let timer = ML_SERVICE_DURATION
            .with_label_values(&["explain"])
            .start_timer();

        let payload = serde_json::json!({
            "data": data
        });

        tracing::debug!("Calling ML service: {}", url);
        let response = self.client.post(&url).json(&payload).send().await;

        let result = match response {
            Ok(resp) => {
                let status = resp.status();
                ML_SERVICE_CALLS_TOTAL
                    .with_label_values(&["explain", status.as_str()])
                    .inc();

                if status.is_success() {
                    resp.json::<Value>()
                        .await
                        .map_err(|e| format!("Failed to parse explain response: {}", e))
                } else {
                    Err(format!("ML service error: {}", status))
                }
            }
            Err(e) => {
                ML_SERVICE_CALLS_TOTAL
                    .with_label_values(&["explain", "error"])
                    .inc();
                Err(format!("Failed to call ML service: {}", e))
            }
        };

        timer.observe_duration();
        result
    }
}

impl Default for MLClient {
    fn default() -> Self {
        Self::new()
    }
}
