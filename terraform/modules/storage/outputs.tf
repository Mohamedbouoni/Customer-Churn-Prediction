output "storage_account_id" {
  description = "Storage account ID"
  value       = azurerm_storage_account.main.id
}

output "storage_account_name" {
  description = "Storage account name"
  value       = azurerm_storage_account.main.name
}

output "ml_models_container_name" {
  description = "ML models container name"
  value       = azurerm_storage_container.ml_models.name
}

output "training_data_container_name" {
  description = "Training data container name"
  value       = azurerm_storage_container.training_data.name
}

output "prediction_logs_container_name" {
  description = "Prediction logs container name"
  value       = azurerm_storage_container.prediction_logs.name
}

output "primary_access_key" {
  description = "Storage account primary access key"
  value       = azurerm_storage_account.main.primary_access_key
  sensitive   = true
}
