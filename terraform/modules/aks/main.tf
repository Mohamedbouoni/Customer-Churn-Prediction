# AKS Cluster Module

resource "azurerm_kubernetes_cluster" "main" {
  name                = "${var.project_name}-aks-${var.environment}"
  location            = var.location
  resource_group_name = var.resource_group_name
  dns_prefix          = "${var.project_name}-${var.environment}"
  kubernetes_version  = var.kubernetes_version

  # System node pool - for Kubernetes system components
  default_node_pool {
    name                = "system"
    node_count          = var.system_node_count
    vm_size             = var.system_node_vm_size
    vnet_subnet_id      = var.subnet_id
    type                = "VirtualMachineScaleSets"
    enable_auto_scaling = false
    z
    # Node labels
    node_labels = {
      "workload" = "system"
    }
  }

  # Managed identity for the cluster
  identity {
    type = "SystemAssigned"
  }

  # Network configuration
  network_profile {
    network_plugin    = "azure"
    network_policy    = "azure"
    load_balancer_sku = "standard"
    service_cidr      = "10.1.0.0/16"
    dns_service_ip    = "10.1.0.10"
  }

  # Enable monitoring
  oms_agent {
    log_analytics_workspace_id = azurerm_log_analytics_workspace.main.id
  }

  # RBAC and Azure AD integration
  azure_active_directory_role_based_access_control {
    managed            = true
    azure_rbac_enabled = true
  }

  tags = var.tags
}

# User node pool - for application workloads with auto-scaling
resource "azurerm_kubernetes_cluster_node_pool" "user" {
  name                  = "user"
  kubernetes_cluster_id = azurerm_kubernetes_cluster.main.id
  vm_size               = var.user_node_vm_size
  vnet_subnet_id        = var.subnet_id
  
  # Auto-scaling configuration
  enable_auto_scaling = var.enable_auto_scaling
  node_count          = var.user_node_count
  min_count           = var.enable_auto_scaling ? var.user_node_min_count : null
  max_count           = var.enable_auto_scaling ? var.user_node_max_count : null
  
  # Node labels and taints
  node_labels = {
    "workload" = "application"
  }
  
  # Enable spot instances for cost optimization (creative addition!)
  priority        = "Regular"  # Change to "Spot" for cost savings
  eviction_policy = "Delete"
  spot_max_price  = -1  # Pay up to regular price
  
  tags = var.tags
}

# Log Analytics Workspace for monitoring
resource "azurerm_log_analytics_workspace" "main" {
  name                = "${var.project_name}-logs-${var.environment}"
  location            = var.location
  resource_group_name = var.resource_group_name
  sku                 = "PerGB2018"
  retention_in_days   = 30
  
  tags = var.tags
}
