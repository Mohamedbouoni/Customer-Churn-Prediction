use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ValidationError {
    #[error("Tenure must be between 0 and 100, got {0}")]
    InvalidTenure(f64),
    
    #[error("MonthlyCharges must be between 0 and 10000, got {0}")]
    InvalidCharges(f64),
    
    #[error("Contract must be one of: Month-to-month, One year, Two year. Got: {0}")]
    InvalidContract(String),
    
    #[error("InternetService must be one of: Fiber optic, DSL, No. Got: {0}")]
    InvalidInternetService(String),
    
    #[error("Missing required field: {0}")]
    MissingField(String),
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct CustomerData {
    pub tenure: Option<f64>,
    #[serde(rename = "MonthlyCharges")]
    pub monthly_charges: Option<f64>,
    #[serde(rename = "Contract")]
    pub contract: Option<String>,
    #[serde(rename = "InternetService")]
    pub internet_service: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct PredictRequest {
    pub data: CustomerData,
}

impl CustomerData {
    pub fn validate(&self) -> Result<(), ValidationError> {
        // Validate tenure
        if let Some(tenure) = self.tenure {
            if tenure < 0.0 || tenure > 100.0 {
                return Err(ValidationError::InvalidTenure(tenure));
            }
        } else {
            return Err(ValidationError::MissingField("tenure".to_string()));
        }

        // Validate monthly charges
        if let Some(charges) = self.monthly_charges {
            if charges < 0.0 || charges > 10000.0 {
                return Err(ValidationError::InvalidCharges(charges));
            }
        } else {
            return Err(ValidationError::MissingField("MonthlyCharges".to_string()));
        }

        // Validate contract
        if let Some(ref contract) = self.contract {
            let valid_contracts = ["Month-to-month", "One year", "Two year"];
            if !valid_contracts.contains(&contract.as_str()) {
                return Err(ValidationError::InvalidContract(contract.clone()));
            }
        } else {
            return Err(ValidationError::MissingField("Contract".to_string()));
        }

        // Validate internet service
        if let Some(ref service) = self.internet_service {
            let valid_services = ["Fiber optic", "DSL", "No"];
            if !valid_services.contains(&service.as_str()) {
                return Err(ValidationError::InvalidInternetService(service.clone()));
            }
        } else {
            return Err(ValidationError::MissingField("InternetService".to_string()));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_data() {
        let data = CustomerData {
            tenure: Some(12.0),
            monthly_charges: Some(70.0),
            contract: Some("Month-to-month".to_string()),
            internet_service: Some("Fiber optic".to_string()),
        };
        assert!(data.validate().is_ok());
    }

    #[test]
    fn test_invalid_tenure() {
        let data = CustomerData {
            tenure: Some(150.0),
            monthly_charges: Some(70.0),
            contract: Some("Month-to-month".to_string()),
            internet_service: Some("Fiber optic".to_string()),
        };
        assert!(data.validate().is_err());
    }

    #[test]
    fn test_invalid_contract() {
        let data = CustomerData {
            tenure: Some(12.0),
            monthly_charges: Some(70.0),
            contract: Some("Invalid".to_string()),
            internet_service: Some("Fiber optic".to_string()),
        };
        assert!(data.validate().is_err());
    }
}
