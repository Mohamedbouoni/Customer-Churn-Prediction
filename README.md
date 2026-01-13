# Rust API Gateway with Prometheus Monitoring

## Architecture

### Local Development
```
Frontend (React) → Rust API Gateway (Port 3000) → Python ML Service (Port 8001) → ML Model
                         ↓
                   Prometheus (Port 9090)
```

### Cloud Production (Azure)
```
Internet
    ↓
Azure Load Balancer
    ↓
NGINX Ingress Controller
    ├─→ Frontend (React) - 2 replicas
    ├─→ Rust API Gateway - 2-10 replicas (auto-scales)
    │       ↓
    ├─→ Python ML Service - 2 replicas → Azure Blob (ML Models)
    │       ↓
    └─→ Monitoring Stack
        ├─→ Prometheus (metrics)
        └─→ Grafana (dashboards)

All running on Azure Kubernetes Service (AKS)
Managed by Terraform | Monitored 24/7 | Auto-scaling enabled
```

## Features

### 🦀 Rust API Gateway
- **High Performance**: Built with Axum and Tokio for async I/O
- **Input Validation**: Strict validation of all customer data
- **Rate Limiting**: 100 requests/minute per IP
- **Security**: Ready for JWT authentication
- **Metrics**: Comprehensive Prometheus metrics

### 🐍 Python ML Service
- **FastAPI**: High-performance ML inference API
- **Prometheus Integration**: Detailed ML-specific metrics
- **Prediction Logging**: Store last 100 predictions
- **Live Analytics**: Dynamic churn driver calculation

### 📊 Monitoring & Observability
- **Prometheus**: Detailed metrics collection
- **Grafana**: Beautiful pre-configured dashboards for ML insights
- **Auto-scaling**: HorizontalPodAutoscaler based on CPU/memory
- **Health Checks**: Liveness and readiness probes

### ☁️ Cloud-Ready Architecture
- **Azure Kubernetes Service (AKS)**: Production-grade container orchestration
- **Terraform**: Infrastructure-as-Code for reproducible deployments
- **Azure Container Registry**: Private image storage
- **Auto-scaling**: Intelligent scaling from 2 to 10 replicas based on load

## Deployment Options

### 🚀 **Option 1: Azure Cloud (Production)**

Deploy to Azure with Terraform + Kubernetes:

```bash
# One-command deployment!
bash scripts/deploy.sh
```

**What you get:**
- ✅ Production-grade AKS cluster
- ✅ Auto-scaling (2-10 replicas)
- ✅ Grafana dashboards
- ✅ Load balancing + public IP
- ✅ Persistent storage for ML models
- ✅ ~$120/month (with cost optimization tips)

📖 **[Full Azure Deployment Guide →](docs/DEPLOYMENT.md)**

### 💻 **Option 2: Local Development (Docker Compose)**

For a detailed step-by-step guide, see **[Local Running Guide →](docs/RUNNING_LOCALLY.md)**.

### Build and Run All Services

```bash
docker-compose up --build
```

### Access Services

- **Frontend**: http://localhost:8080
- **Rust API Gateway**: http://localhost:3000
- **Prometheus Dashboard**: http://localhost:9090

### API Endpoints

#### Rust API Gateway (Port 3000)

- `GET /health` - Health check
- `POST /api/predict` - Make prediction (with validation)
- `GET /api/stats` - Get model statistics
- `GET /metrics` - Prometheus metrics

#### Python ML Service (Port 8001 - Internal)

- `POST /predict` - Raw prediction endpoint
- `GET /stats` - Model statistics with live history
- `GET /metrics` - Prometheus metrics

### Example Request

```bash
# Predict churn through Rust API
curl -X POST http://localhost:3000/api/predict \
  -H "Content-Type: application/json" \
  -d '{
    "data": {
      "tenure": 12,
      "MonthlyCharges": 70.0,
      "Contract": "Month-to-month",
      "InternetService": "Fiber optic"
    }
  }'
```

### Test Rate Limiting

```bash
# Send 150 requests (should get 429 after 100)
for i in {1..150}; do 
  curl http://localhost:3000/api/stats & 
done
```

## Prometheus Metrics

### Available Metrics

**Rust API:**
- `http_requests_total` - Total HTTP requests by endpoint and status
- `http_request_duration_seconds` - Request latency histogram
- `active_connections` - Current active connections
- `ml_service_calls_total` - Calls to Python ML service
- `ml_service_duration_seconds` - ML service call duration
- `validation_errors_total` - Input validation failures
- `rate_limit_exceeded_total` - Rate limit violations

**Python ML Service:**
- `api_requests_total` - Total API requests
- `api_request_latency_seconds` - Request latency
- `predictions_total` - Total predictions by class (0/1)
- `prediction_probability` - Probability distribution histogram
- `model_inference_duration_seconds` - Model inference time

### Example Queries

Open Prometheus at http://localhost:9090 and try:

```promql
# Request rate per second
rate(http_requests_total[1m])

# Average response time
rate(http_request_duration_seconds_sum[5m]) / rate(http_request_duration_seconds_count[5m])

# Prediction distribution
sum by (prediction_class) (predictions_total)

# Model inference time (p95)
histogram_quantile(0.95, rate(model_inference_duration_seconds_bucket[5m]))
```

## Development

### Run Individual Services

```bash
# Run Rust API locally (requires ML service running)
cd rust-api
cargo run

# Run Python ML service
cd app
uvicorn predict_api:app --port 8001

# Run Prometheus
docker run -p 9090:9090 -v $(pwd)/prometheus.yml:/etc/prometheus/prometheus.yml prom/prometheus
```

### Run Tests

```bash
# Rust tests
cd rust-api
cargo test

# Python tests
pytest
```

## Project Structure

```
machine-learning/
├── rust-api/              # Rust API Gateway
│   ├── src/
│   │   ├── main.rs       # Server setup
│   │   ├── handlers.rs   # API endpoints
│   │   ├── validation.rs # Input validation
│   │   ├── middleware.rs # Rate limiting, logging
│   │   ├── metrics.rs    # Prometheus metrics
│   │   └── ml_client.rs  # ML service client
│   ├── Cargo.toml        # Dependencies
│   └── Dockerfile        # Multi-stage build
├── app/                  # Python ML Service
│   ├── predict_api.py    # FastAPI server
│   ├── train_model.py    # Model training
│   └── model/            # Trained models
├── frontend/             # React UI
├── prometheus.yml        # Prometheus config
└── docker-compose.yml    # Service orchestration
```

## Security Features

### Rate Limiting
- Token bucket algorithm
- 100 requests per minute per IP
- Returns 429 Too Many Requests when exceeded

### Input Validation
- Tenure: 0-100 months
- Monthly Charges: $0-$10,000
- Contract: Must be valid type
- Internet Service: Must be valid type

### JWT Authentication (Optional)
To enable JWT auth, uncomment the middleware in `main.rs` and set `JWT_SECRET` environment variable.

## Monitoring

### View Metrics in Prometheus
1. Open http://localhost:9090
2. Go to "Status" → "Targets" to verify both services are up
3. Use the query interface to explore metrics

### Grafana Integration (Optional)
Add Grafana to visualize metrics:

```yaml
grafana:
  image: grafana/grafana:latest
  ports:
    - "3001:3000"
  volumes:
    - grafana-data:/var/lib/grafana
  environment:
    - GF_SECURITY_ADMIN_PASSWORD=admin
```

## Troubleshooting

### Rust service can't connect to ML service
- Ensure ML service is healthy: `docker-compose ps`
- Check logs: `docker-compose logs ml-service`
- Verify network: `docker network inspect machine-learning_ml-network`

### Rate limiting too strict
- Adjust `RATE_LIMIT_RPM` in `rust-api/.env`
- Restart: `docker-compose restart rust-api`

### Metrics not appearing
- Check Prometheus targets: http://localhost:9090/targets
- Verify service health checks
- Check firewall rules

## License

MIT
