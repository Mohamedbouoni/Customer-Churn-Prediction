# Running the Project Locally

This guide provides detailed steps to set up and run the Smart Agriculture Big Data project locally using Docker Compose.

## Prerequisites

Before starting, ensure you have the following installed on your machine:

1.  **Docker Desktop**: Required for containerization. [Download Docker Desktop](https://www.docker.com/products/docker-desktop/)
2.  **Git**: To clone the repository. [Download Git](https://git-scm.com/downloads)

## Quick Start (3-Step Guide)

1.  **Open a terminal** in the project root directory (where `docker-compose.yml` is located).

2.  **Build and Start Services**:
    Run the following command to build the Docker images and start the containers. This process may take a few minutes the first time as it downloads base images and installs dependencies.

    ```bash
    docker-compose up --build
    ```

    *Tip: Add `-d` to run in detached mode (background): `docker-compose up --build -d`*

3.  **Access the Application**:
    Once the logs show that services are running, open your browser to:
    *   **Frontend Dashboard**: [http://localhost:8080](http://localhost:8080)
    *   **API Gateway**: [http://localhost:3000/health](http://localhost:3000/health) (Should return `OK`)
    *   **Prometheus Metrics**: [http://localhost:9090](http://localhost:9090)

## Detailed Startup Process

When you run `docker-compose up`, the following sequence happens automatically:

1.  **MySQL Database**: Starts up and initializes the database using `db/init.sql`.
2.  **Data Preprocessing (`preprocess`)**:
    *   Container: `churn_preprocess`
    *   Action: Runs `app/data_preprocessing.py`.
    *   Reads raw data from `./data`.
    *   Saves processed data for training.
3.  **Model Training (`trainer`)**:
    *   Container: `churn_trainer`
    *   Depends on: `preprocess` completing.
    *   Action: Runs `app/train_model.py`.
    *   Trains the model and saves it to `./app/model/`.
    *   *Note: The ML Service waits for this step to complete successfully.*
4.  **ML Service (`ml-service`)**:
    *   Container: `churn_ml_service`
    *   Starts the Python FastAPI backend on port 8001 (internal).
    *   Loads the trained model.
5.  **Rust API Gateway (`rust-api`)**:
    *   Container: `churn_rust_api`
    *   Starts the Rust API on port 3000 (public).
    *   Acts as the entry point for the frontend, forwarding valid requests to the ML service.
6.  **Frontend (`frontend`)**:
    *   Container: `churn_frontend`
    *   Starts the React/Vite server on port 8080.

## Stopping the Project

To stop the services:
*   If running in the foreground: Press `Ctrl+C`.
*   If running in the background (detached):
    ```bash
    docker-compose down
    ```

To stop and **remove volumes** (reset database and prometheus data):
```bash
docker-compose down -v
```

## Troubleshooting

### 1. Port Conflicts
If you see an error like `Bind for 0.0.0.0:8080 failed: port is already allocated`, it means another service is using that port.
*   **Solution**: Edit `docker-compose.yml` and change the exposed port.
    *   Example (change frontend to 8081):
        ```yaml
        frontend:
          ports:
            - "8081:80"
        ```

### 2. "Table does not exist" or Database Errors
If the database container starts but the application fails to query it immediately, give it a moment.
*   The system is designed to wait for health checks, but if issues persist, reset the volume:
    ```bash
    docker-compose down -v
    docker-compose up --build
    ```

### 3. ML Service failing
Check the logs to see if training failed:
```bash
docker-compose logs trainer
```
If the trainer failed, the ML service will not start.

## Development

To run commands inside a container (e.g., to check files):
```bash
docker-compose exec ml-service ls -l /app
```
