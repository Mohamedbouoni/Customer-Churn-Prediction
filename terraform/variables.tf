# Variables for Azure ML Platform Infrastructure

variable "project_name" {
  description = "Project name used for resource naming"
  type        = string
  default     = "mlplatform"
}

variable "environment" {
  description = "Environment name (dev, staging, prod)"
  type        = string
  default     = "dev"
}

variable "location" {
  description = "Azure region for resources"
  type        = string
  default     = "eastus"
}

variable "tags" {
  description = "Common tags for all resources"
  type        = map(string)
  default = {
    Project     = "ML-Platform"
    ManagedBy   = "Terraform"
    Environment = "dev"
  }
}

# Networking
variable "vnet_address_space" {
  description = "Address space for virtual network"
  type        = list(string)
  default     = ["10.0.0.0/16"]
}

variable "aks_subnet_prefix" {
  description = "Subnet prefix for AKS cluster"
  type        = list(string)
  default     = ["10.0.1.0/24"]
}

# AKS Configuration
variable "kubernetes_version" {
  description = "Kubernetes version"
  type        = string
  default     = "1.28.3"
}

variable "system_node_count" {
  description = "Number of system nodes"
  type        = number
  default     = 1
}

variable "system_node_vm_size" {
  description = "VM size for system nodes"
  type        = string
  default     = "Standard_B2s"
}

variable "user_node_count" {
  description = "Initial number of user nodes"
  type        = number
  default     = 2
}

variable "user_node_vm_size" {
  description = "VM size for user nodes"
  type        = string
  default     = "Standard_D2s_v3"
}

variable "enable_auto_scaling" {
  description = "Enable auto-scaling for user node pool"
  type        = bool
  default     = true
}

variable "user_node_min_count" {
  description = "Minimum nodes when auto-scaling"
  type        = number
  default     = 2
}

variable "user_node_max_count" {
  description = "Maximum nodes when auto-scaling"
  type        = number
  default     = 5
}

# Azure Container Registry
variable "acr_sku" {
  description = "ACR SKU (Basic, Standard, Premium)"
  type        = string
  default     = "Standard"
}
