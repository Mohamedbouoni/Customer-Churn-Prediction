# Azure Deployment Guide

This guide will walk you through deploying the ML Platform to Azure Cloud using Terraform and Kubernetes.

## Prerequisites

Before you begin, ensure you have the following installed:

1. **Azure CLI** - [Installation Guide](https://docs.microsoft.com/en-us/cli/azure/install-azure-cli)
   ```bash
   az --version
   ```

2. **Terraform** - [Installation Guide](https://developer.hashicorp.com/terraform/tutorials/aws-get-started/install-cli)
   ```bash
   terraform --version
   ```

3. **kubectl** - [Installation Guide](https://kubernetes.io/docs/tasks/tools/)
   ```bash
   kubectl version --client
   ```

4. **Docker** - [Installation Guide](https://docs.docker.com/get-docker/)
   ```bash
   docker --version
   ```

## Step 1: Azure Login

```bash
az login
az account set --subscription "YOUR_SUBSCRIPTION_ID"
```

## Step 2: Configure Terraform

1. Navigate to the `terraform` directory:
   ```bash
   cd terraform
   ```

2. Copy the example variables file:
   ```bash
   cp terraform.tfvars.example terraform.tfvars
   ```

3. Edit `terraform.tfvars` with your preferred settings:
   ```hcl
   project_name = "mlplatform"
   environment  = "dev"
   location     = "eastus"  # Change to your preferred region
   
   # Adjust node sizes based on your budget
   system_node_vm_size = "Standard_B2s"
   user_node_vm_size   = "Standard_D2s_v3"
   ```

## Step 3: Deploy Infrastructure

Run the automated deployment script:

```bash
bash scripts/deploy.sh
```

This script will:
1. ✅ Provision Azure infrastructure (AKS, ACR, VNet, Storage)
2. ✅ Configure kubectl
3. ✅ Install NGINX Ingress Controller
4. ✅ Build and push Docker images
5. ✅ Deploy all services to Kubernetes
6. ✅ Configure monitoring (Prometheus + Grafana)

**Estimated Time**: 15-20 minutes

## Step 4: Verify Deployment

Check that all pods are running:

```bash
kubectl get pods -n ml-platform
```

You should see:
- `ml-service` (2 replicas)
- `rust-api` (3 replicas)
- `frontend` (2 replicas)
- `prometheus` (1 replica)
- `grafana` (1 replica)

## Step 5: Access Your Application

Get the public IP address:

```bash
kubectl get svc ingress-nginx-controller -n ingress-nginx
```

Access the services:
- **Frontend**: `http://<PUBLIC_IP>/`
- **API**: `http://<PUBLIC_IP>/api`
- **Grafana**: `http://<PUBLIC_IP>/grafana` (admin / mlplatform2024)
- **Prometheus**: `http://<PUBLIC_IP>/prometheus`

## Monitoring with Grafana

1. Navigate to `http://<PUBLIC_IP>/grafana`
2. Login with `admin / mlplatform2024`
3. Go to **Dashboards** → **ML Platform Monitoring**
4. View real-time metrics:
   - API request rate
   - Prediction latency (p50, p95)
   - Pod CPU/Memory usage
   - Total predictions

## Auto-Scaling

The Rust API will automatically scale based on load:
- **Min replicas**: 2
- **Max replicas**: 10
- **Triggers**: CPU > 70% or Memory > 80%

Test auto-scaling:
```bash
# Generate load
for i in {1..1000}; do
  curl http://<PUBLIC_IP>/api/predict -X POST -d '{"features": [1,2,3,4,5]}'
done

# Watch pods scale
kubectl get hpa -n ml-platform -w
```

## Updating the Application

To deploy new code:

1. Update your code
2. Build and push new images:
   ```bash
   export ACR_NAME="your-acr-name"
   export IMAGE_TAG="v1.1.0"
   bash scripts/build-and-push.sh
   ```
3. Update deployments:
   ```bash
   kubectl set image deployment/ml-service ml-service=<ACR>.azurecr.io/ml-service:v1.1.0 -n ml-platform
   kubectl set image deployment/rust-api rust-api=<ACR>.azurecr.io/rust-api:v1.1.0 -n ml-platform
   kubectl set image deployment/frontend frontend=<ACR>.azurecr.io/frontend:v1.1.0 -n ml-platform
   ```

## Cost Optimization

### Estimated Monthly Costs

| Component | Size | Estimated Cost |
|-----------|------|----------------|
| AKS Cluster | 1x B2s + 2x D2s_v3 | ~$100 |
| Load Balancer | Standard | ~$20 |
| Storage | 25GB | ~$2 |
| **Total** | | **~$122/month** |

### Cost-Saving Tips

1. **Use Spot Instances**: Edit `terraform/modules/aks/main.tf`:
   ```hcl
   priority = "Spot"
   ```
   Saves ~60% on compute costs.

2. **Scale Down Night/Weekend**: Set up auto-shutdown:
   ```bash
   az aks stop --name <cluster-name> --resource-group <rg-name>
   az aks start --name <cluster-name> --resource-group <rg-name>
   ```

3. **Use Lower Tier Nodes**: In `terraform.tfvars`:
   ```hcl
   user_node_vm_size = "Standard_B2s"  # $30/month instead of $70
   ```

## Troubleshooting

### Pods not starting?
```bash
kubectl describe pod <pod-name> -n ml-platform
kubectl logs <pod-name> -n ml-platform
```

### Can't access services?
```bash
# Check ingress
kubectl get ingress -n ml-platform

# Check public IP
kubectl get svc -n ingress-nginx
```

### High costs?
```bash
# Check node usage
kubectl top nodes

# Scale down if needed
kubectl scale deployment/rust-api --replicas=1 -n ml-platform
```

## Cleanup

To destroy all infrastructure:

```bash
bash scripts/destroy.sh
```

This will delete:
- All Kubernetes deployments
- AKS cluster
- Container registry
- Networking resources
- Storage accounts

**Cost stops immediately after deletion.**

## Support

For issues or questions:
1. Check logs: `kubectl logs <pod-name> -n ml-platform`
2. View events: `kubectl get events -n ml-platform --sort-by='.lastTimestamp'`
3. Review Terraform state: `cd terraform && terraform show`
