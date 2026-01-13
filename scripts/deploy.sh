#!/bin/bash
# Deploy ML Platform to Azure Kubernetes Service

set -e  # Exit on error

echo "🚀 ML Platform - Deployment Script"
echo "==================================="

# Step 1: Provision infrastructure with Terraform
echo ""
echo "📦 Step 1: Provisioning Azure Infrastructure..."
cd terraform

if [ ! -f terraform.tfvars ]; then
    echo "❌ Error: terraform.tfvars not found!"
    echo "   Copy terraform.tfvars.example to terraform.tfvars and customize it."
    exit 1
fi

echo "   Initializing Terraform..."
terraform init

echo "   Validating configuration..."
terraform validate

echo "   Planning infrastructure..."
terraform plan -out=tfplan

read -p "   Do you want to apply this plan? (yes/no): " confirm
if [ "$confirm" != "yes" ]; then
    echo "   Deployment cancelled."
    exit 0
fi

echo "   Applying infrastructure..."
terraform apply tfplan

# Get outputs
ACR_NAME=$(terraform output -raw acr_name)
ACR_LOGIN_SERVER=$(terraform output -raw acr_login_server)
AKS_CLUSTER_NAME=$(terraform output -raw aks_cluster_name)
RESOURCE_GROUP=$(terraform output -raw resource_group_name)

cd ..

# Step 2: Configure kubectl
echo ""
echo "🔧 Step 2: Configuring kubectl..."
az aks get-credentials --resource-group ${RESOURCE_GROUP} --name ${AKS_CLUSTER_NAME} --overwrite-existing

# Step 3: Install NGINX Ingress Controller
echo ""
echo "🌐 Step 3: Installing NGINX Ingress Controller..."
kubectl apply -f https://raw.githubusercontent.com/kubernetes/ingress-nginx/controller-v1.8.2/deploy/static/provider/cloud/deploy.yaml

echo "   Waiting for ingress controller to be ready..."
kubectl wait --namespace ingress-nginx \
  --for=condition=ready pod \
  --selector=app.kubernetes.io/component=controller \
  --timeout=120s

# Step 4: Build and push images
echo ""
echo "🐳 Step 4: Building and pushing Docker images..."
export ACR_NAME=${ACR_NAME}
export IMAGE_TAG="v1.0.0"
bash scripts/build-and-push.sh

# Step 5: Update Kubernetes manifests with ACR URL
echo ""
echo "📝 Step 5: Updating Kubernetes manifests..."
find k8s -type f -name "*.yaml" -exec sed -i "s|\${ACR_LOGIN_SERVER}|${ACR_LOGIN_SERVER}|g" {} +

# Step 6: Deploy to Kubernetes
echo ""
echo "☸️  Step 6: Deploying to Kubernetes..."
kubectl apply -f k8s/namespace.yaml
kubectl apply -f k8s/configmap.yaml
kubectl apply -f k8s/pvc.yaml
kubectl apply -f k8s/ml-service.yaml
kubectl apply -f k8s/rust-api.yaml
kubectl apply -f k8s/frontend.yaml
kubectl apply -f k8s/prometheus.yaml
kubectl apply -f k8s/grafana.yaml
kubectl apply -f k8s/ingress.yaml

# Step 7: Wait for deployments
echo ""
echo "⏳ Step 7: Waiting for deployments to be ready..."
kubectl wait --for=condition=available --timeout=300s \
  deployment/ml-service \
  deployment/rust-api \
  deployment/frontend \
  deployment/prometheus \
  deployment/grafana \
  -n ml-platform

# Step 8: Get access information
echo ""
echo "✅ Deployment Complete!"
echo "======================="
echo ""
echo "📊 Access Information:"
INGRESS_IP=$(kubectl get svc ingress-nginx-controller -n ingress-nginx -o jsonpath='{.status.loadBalancer.ingress[0].ip}')
echo "   Public IP: ${INGRESS_IP}"
echo ""
echo "🌐 Services:"
echo "   Frontend:    http://${INGRESS_IP}/"
echo "   API:         http://${INGRESS_IP}/api"
echo "   Prometheus:  http://${INGRESS_IP}/prometheus"
echo "   Grafana:     http://${INGRESS_IP}/grafana"
echo ""
echo "🔐 Grafana Login:"
echo "   Username: admin"
echo "   Password: mlplatform2024"
echo ""
echo "📋 Useful Commands:"
echo "   View pods:        kubectl get pods -n ml-platform"
echo "   View logs:        kubectl logs -f <pod-name> -n ml-platform"
echo "   Scale deployment: kubectl scale deployment/<name> --replicas=N -n ml-platform"
echo "   Delete all:       bash scripts/destroy.sh"
