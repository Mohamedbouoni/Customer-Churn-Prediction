variable "resource_group_name" {
  description = "Name of the resource group"
  type        = string
}

variable "location" {
  description = "Azure region"
  type        = string
}

variable "project_name" {
  description = "Project name"
  type        = string
}

variable "environment" {
  description = "Environment name"
  type        = string
}

variable "vnet_address_space" {
  description = "Virtual network address space"
  type        = list(string)
}

variable "aks_subnet_prefix" {
  description = "AKS subnet prefix"
  type        = list(string)
}

variable "tags" {
  description = "Resource tags"
  type        = map(string)
}
