#!/bin/bash
# Destroy all Azure infrastructure and Kubernetes resources

set -e

echo "🗑️  ML Platform - Destroy Script"
echo "================================"
echo ""
echo "⚠️  WARNING: This will delete ALL infrastructure!"
echo "   - Kubernetes deployments"
echo "   - Azure AKS cluster"
echo "   - Azure Container Registry"
echo "   - All storage and networking"
echo ""

read -p "Are you ABSOLUTELY sure? Type 'destroy' to confirm: " confirm
if [ "$confirm" != "destroy" ]; then
    echo "Cancelled."
    exit 0
fi

# Delete Kubernetes resources
echo ""
echo "🗑️  Deleting Kubernetes resources..."
kubectl delete namespace ml-platform --ignore-not-found=true

# Delete ingress controller
echo "🗑️  Deleting NGINX Ingress Controller..."
kubectl delete -f https://raw.githubusercontent.com/kubernetes/ingress-nginx/controller-v1.8.2/deploy/static/provider/cloud/deploy.yaml --ignore-not-found=true

# Destroy Terraform infrastructure
echo ""
echo "🗑️  Destroying Azure infrastructure..."
cd terraform
terraform destroy -auto-approve
cd ..

echo ""
echo "✅ All resources destroyed successfully!"
