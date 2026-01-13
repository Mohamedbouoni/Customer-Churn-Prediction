# Backend configuration for Terraform state
# Uncomment after creating the storage account manually or use local state for initial setup

# terraform {
#   backend "azurerm" {
#     resource_group_name  = "mlplatform-tfstate-rg"
#     storage_account_name = "mlplatformtfstate"
#     container_name       = "tfstate"
#     key                  = "terraform.tfstate"
#   }
# }

# For initial setup, use local backend (default)
# After first apply, create storage account and migrate state:
# 1. Create storage account: az storage account create --name mlplatformtfstate --resource-group mlplatform-tfstate-rg --location eastus --sku Standard_LRS
# 2. Create container: az storage container create --name tfstate --account-name mlplatformtfstate
# 3. Uncomment above block and run: terraform init -migrate-state
