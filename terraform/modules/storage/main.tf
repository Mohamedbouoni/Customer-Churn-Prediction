# Storage Module for ML Models and Data

resource "azurerm_storage_account" "main" {
  name                     = "${var.project_name}sa${var.suffix}"
  resource_group_name      = var.resource_group_name
  location                 = var.location
  account_tier             = "Standard"
  account_replication_type = "LRS"
  
  # Enable blob versioning for model tracking
  blob_properties {
    versioning_enabled = true
    
    delete_retention_policy {
      days = 30
    }
  }

  tags = var.tags
}

# Container for ML models
resource "azurerm_storage_container" "ml_models" {
  name                  = "ml-models"
  storage_account_name  = azurerm_storage_account.main.name
  container_access_type = "private"
}

# Container for training data
resource "azurerm_storage_container" "training_data" {
  name                  = "training-data"
  storage_account_name  = azurerm_storage_account.main.name
  container_access_type = "private"
}

# Container for prediction logs
resource "azurerm_storage_container" "prediction_logs" {
  name                  = "prediction-logs"
  storage_account_name  = azurerm_storage_account.main.name
  container_access_type = "private"
}
