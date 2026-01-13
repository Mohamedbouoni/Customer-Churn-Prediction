#!/bin/bash
# Build and push Docker images to Azure Container Registry

set -e  # Exit on error

echo "🚀 ML Platform - Build and Push Script"
echo "======================================"

# Load environment variables
if [ -f .env ]; then
    export $(cat .env | grep -v '^#' | xargs)
fi

# Check required variables
if [ -z "$ACR_NAME" ]; then
    echo "❌ Error: ACR_NAME environment variable not set"
    exit 1
fi

if [ -z "$IMAGE_TAG" ]; then
    echo "⚠️  Warning: IMAGE_TAG not set, using 'latest'"
    IMAGE_TAG="latest"
fi

ACR_LOGIN_SERVER="${ACR_NAME}.azurecr.io"

echo "📦 ACR: ${ACR_LOGIN_SERVER}"
echo "🏷️  Tag: ${IMAGE_TAG}"
echo ""

# Login to ACR
echo "🔐 Logging into Azure Container Registry..."
az acr login --name ${ACR_NAME}

# Build and push ML Service
echo ""
echo "🐍 Building ML Service..."
docker build -t ${ACR_LOGIN_SERVER}/ml-service:${IMAGE_TAG} -f Dockerfile.api .
echo "📤 Pushing ML Service..."
docker push ${ACR_LOGIN_SERVER}/ml-service:${IMAGE_TAG}

# Build and push Rust API
echo ""
echo "🦀 Building Rust API..."
docker build -t ${ACR_LOGIN_SERVER}/rust-api:${IMAGE_TAG} -f rust-api/Dockerfile ./rust-api
echo "📤 Pushing Rust API..."
docker push ${ACR_LOGIN_SERVER}/rust-api:${IMAGE_TAG}

# Build and push Frontend
echo ""
echo "⚛️  Building Frontend..."
docker build -t ${ACR_LOGIN_SERVER}/frontend:${IMAGE_TAG} \
    --build-arg VITE_API_URL=http://localhost/api \
    -f frontend/Dockerfile ./frontend
echo "📤 Pushing Frontend..."
docker push ${ACR_LOGIN_SERVER}/frontend:${IMAGE_TAG}

echo ""
echo "✅ All images built and pushed successfully!"
echo ""
echo "📋 Images:"
echo "   - ${ACR_LOGIN_SERVER}/ml-service:${IMAGE_TAG}"
echo "   - ${ACR_LOGIN_SERVER}/rust-api:${IMAGE_TAG}"
echo "   - ${ACR_LOGIN_SERVER}/frontend:${IMAGE_TAG}"
