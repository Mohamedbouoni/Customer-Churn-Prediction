# Azure Container Registry Module

resource "azurerm_container_registry" "main" {
  name                = "${var.project_name}acr${var.suffix}"
  resource_group_name = var.resource_group_name
  location            = var.location
  sku                 = var.sku
  admin_enabled       = true

  # Enable geo-replication for Premium SKU
  dynamic "georeplications" {
    for_each = var.sku == "Premium" ? var.geo_replications : []
    content {
      location = georeplications.value
      tags     = var.tags
    }
  }

  tags = var.tags
}
