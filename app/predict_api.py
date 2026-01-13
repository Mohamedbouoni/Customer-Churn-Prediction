# app/predict_api.py
from fastapi import FastAPI, HTTPException
from pydantic import BaseModel
from typing import Dict, Any
import joblib
from pathlib import Path
import pandas as pd
from app.utils import load_model_columns, align_input_to_model, load_model_metadata
from prometheus_client import Counter, Histogram, generate_latest, CONTENT_TYPE_LATEST
from contextlib import asynccontextmanager
from fastapi.middleware.cors import CORSMiddleware
import shap
import numpy as np
import pandas as pd
from typing import List, Optional


ROOT = Path(__file__).resolve().parent
MODEL_PATH = ROOT / "model" / "rf_model.joblib"
from app.database import save_prediction_to_db, get_predictions_history, get_prediction_stats

# JSON file path removed as we are using MySQL now
# LOG_PATH = ROOT / "model" / "predictions.json"


def calculate_live_drivers(history):
    if not history:
        return []
    
    # Simple correlation-like analysis for live data
    # We look at which features have high values in high-probability cases
    df = pd.DataFrame([h["input"] for h in history])
    probs = [h["probability"] for h in history]
    
    # Standardize numeric columns for comparison
    numeric_cols = df.select_dtypes(include=['number']).columns
    live_drivers = []
    
    for col in numeric_cols:
        if df[col].std() == 0: continue
        # Simple correlation with probability
        corr = pd.Series(probs).corr(df[col])
        if not pd.isna(corr):
            live_drivers.append({"feature": col, "importance": abs(corr)})
            
    # For categorical, we could do more, but let's stick to tenure/charges for now
    # and maybe some basic dummy encoding if needed. 
    # To keep it simple and responsive, let's just use the numeric ones first.
    
    live_drivers = sorted(live_drivers, key=lambda x: x["importance"], reverse=True)
    # Normalize to match importance scale (0-1)
    total = sum(d["importance"] for d in live_drivers) if live_drivers else 1
    for d in live_drivers:
        d["importance"] = d["importance"] / total if total > 0 else 0
        
    return live_drivers[:5]


def calculate_live_metrics(history):
    """
    Calculate DYNAMIC performance metrics from recent predictions
    instead of using static training data
    """
    if not history or len(history) < 5:
        # Not enough data for meaningful metrics
        return {
            "live_auc": None,
            "live_churn_rate": None,
            "live_accuracy": None,
            "live_avg_probability": None
        }
    
    # Extract predictions and probabilities
    predictions = [h["prediction"] for h in history]
    probabilities = [h["probability"] for h in history]
    
    # Calculate live churn rate (percentage of predictions that are 1)
    live_churn_rate = sum(predictions) / len(predictions)
    
    # Calculate average probability
    live_avg_probability = sum(probabilities) / len(probabilities)
    
    # Calculate live AUC using sklearn
    # For AUC we need true labels, but since we don't have ground truth,
    # we'll use a proxy: assume our prediction is correct and calculate
    # AUC based on probability separation
    try:
        from sklearn.metrics import roc_auc_score
        
        # Proxy for AUC: use predictions as "true" labels
        # This shows how well probabilities separate classes
        if len(set(predictions)) > 1:  # Need both classes
            live_auc = roc_auc_score(predictions, probabilities)
        else:
            live_auc = None
    except:
        live_auc = None
    
    # Calculate accuracy (in real scenario, you'd compare with actual outcomes)
    # For now, we assume prediction is correct if:
    # - prob > 0.7 and pred = 1, or
    # - prob < 0.3 and pred = 0
    confident_predictions = [
        (p == 1 and prob > 0.7) or (p == 0 and prob < 0.3)
        for p, prob in zip(predictions, probabilities)
    ]
    live_accuracy = sum(confident_predictions) / len(confident_predictions) if confident_predictions else None
    
    return {
        "live_auc": round(live_auc, 3) if live_auc else None,
        "live_churn_rate": round(live_churn_rate, 3),
        "live_accuracy": round(live_accuracy, 3) if live_accuracy else None,
        "live_avg_probability": round(live_avg_probability, 3),
        "sample_size": len(history)
    }


# Prometheus Metrics
REQUEST_COUNT = Counter("api_requests_total", "Total API requests")
REQUEST_LATENCY = Histogram("api_request_latency_seconds", "API request latency")

# ML-specific metrics
PREDICTIONS_TOTAL = Counter("predictions_total", "Total predictions made", ["prediction_class"])
PREDICTION_PROBABILITY = Histogram("prediction_probability", "Prediction probability distribution", 
                                   buckets=[0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0])
MODEL_INFERENCE_DURATION = Histogram("model_inference_duration_seconds", "Model inference time")

# Loaded model & columns
model = None
model_columns = None


@asynccontextmanager
async def lifespan(app: FastAPI):
    # Startup logic
    global model, model_columns

    if not MODEL_PATH.exists():
        raise RuntimeError(
            "Model file not found. Run training and place model at app/model/rf_model.joblib"
        )

    model = joblib.load(MODEL_PATH)
    model_columns = load_model_columns()

    yield  # App is running



app = FastAPI(title="Churn Prediction API",lifespan=lifespan)

app.add_middleware(
    CORSMiddleware,
    allow_origins=["*"],  # Allow all origins for development
    allow_credentials=False,  # Must be False when using "*"
    allow_methods=["*"],
    allow_headers=["*"],
)

# --- Dynamic Schema Definition ---
# This serves as the "source of truth" for the frontend
SCHEMA = {
    "title": "Customer Churn Prediction",
    "description": "Predict if a customer will leave based on their service details.",
    "fields": [
        {
            "name": "tenure",
            "label": "Tenure (Months)",
            "type": "number",
            "min": 0,
            "max": 100,
            "default": 12,
            "description": "How long the customer has been with us."
        },
        {
            "name": "MonthlyCharges",
            "label": "Monthly Charges ($)",
            "type": "number",
            "min": 0,
            "max": 1000,
            "default": 70.0,
            "description": "Current monthly bill amount."
        },
        {
            "name": "Contract",
            "label": "Contract Type",
            "type": "select",
            "options": ["Month-to-month", "One year", "Two year"],
            "default": "Month-to-month"
        },
        {
            "name": "InternetService",
            "label": "Internet Service",
            "type": "select",
            "options": ["Fiber optic", "DSL", "No"],
            "default": "Fiber optic"
        }
    ]
}

# Initialize SHAP explainer (lazy load)
explainer = None

def get_explainer():
    global explainer
    if explainer is None and model is not None:
        try:
           # Create dummy background (zeros) to satisfy SHAP
           # This allows TreeExplainer to work without full training data
           if model_columns:
               cols = model_columns
               background = pd.DataFrame(np.zeros((1, len(cols))), columns=cols)
               print(f"Initializing SHAP with background data shape: {background.shape}", flush=True)
               explainer = shap.TreeExplainer(model, data=background)
           else:
               print("Model columns not loaded, cannot init SHAP", flush=True)
        except Exception as e:
            print(f"Failed to init SHAP: {e}", flush=True)
            import traceback
            traceback.print_exc()
    return explainer

class CustomerFeatures(BaseModel):
    data: Dict[str, Any]
    company_id: int


@app.post("/predict")
@REQUEST_LATENCY.time()
def predict(features: CustomerFeatures):
    REQUEST_COUNT.inc()
    try:
        # Extract payload
        data = features.data
        company_id = features.company_id

        # Convert to dataframe
        df = pd.DataFrame([data])

        # Align columns
        X = align_input_to_model(df, model_columns)

        # Predict with timing
        with MODEL_INFERENCE_DURATION.time():
            proba = model.predict_proba(X)[:, 1][0]
            pred = int(proba >= 0.5)

        # Track metrics
        PREDICTIONS_TOTAL.labels(prediction_class=str(pred)).inc()
        PREDICTION_PROBABILITY.observe(proba)

        # Log for dashboard (Database)
        save_prediction_to_db(data, pred, float(proba), company_id)

        return {"prediction": pred, "churn_probability": float(proba)}

    except Exception as e:
        raise HTTPException(status_code=400, detail=str(e))


@app.get("/metadata")
def get_metadata():
    """Return the input schema for dynamic frontend rendering."""
    return SCHEMA


@app.post("/explain")
def explain(features: CustomerFeatures):
    """Return SHAP values for the prediction to explain 'WHY'."""
    try:
        print(f"Explain request received: {features.data}")
        
        # Extract and prepare data
        data = features.data
        df = pd.DataFrame([data])
        X = align_input_to_model(df, model_columns)
        print(f"Input aligned. Shape: {X.shape}")
        
        # Get explainer
        exp = get_explainer()
        if not exp:
            print("Explainer is None")
            return {"error": "Explainer not available"}
            
        print("Calculating SHAP values...", flush=True)
        # Calculate SHAP values
        shap_values = exp.shap_values(X)
        print(f"SHAP values calculated. Type: {type(shap_values)}", flush=True)
        
        # Handle different SHAP return formats
        if isinstance(shap_values, list):
            print(f"SHAP returns list of length {len(shap_values)}")
            # Class 1 (Churn) is typically index 1
            if len(shap_values) > 1:
                vals = shap_values[1][0]
            else:
                vals = shap_values[0][0]
        else:
            print(f"SHAP returns array of shape {shap_values.shape}")
            if len(shap_values.shape) > 1:
                vals = shap_values[0]
            else:
                vals = shap_values
                
        print(f"Values extracted: {vals[:5]}...", flush=True)
            
        # Map values to feature names
        contributions = []
        feature_names = model_columns
        
        # Ensure vals is a flat array
        vals = np.ravel(vals)
        
        for i, name in enumerate(feature_names):
            if i < len(vals):
                val = vals[i]
                # Convert numpy scalar to Python float
                if hasattr(val, 'item'):
                    val = val.item()
                else:
                    val = float(val)
                    
                contributions.append({
                    "feature": name,
                    "value": val,
                    "abs_value": abs(val)
                })
        
        # Sort by absolute impact
        contributions.sort(key=lambda x: x["abs_value"], reverse=True)
        
        # Robustly handle exp.expected_value
        base_val = exp.expected_value
        if isinstance(base_val, (list, np.ndarray)):
            # Flatten and pick relevant class (1 for Churn)
            base_val_flat = np.ravel(base_val)
            if len(base_val_flat) > 1:
                base_val = base_val_flat[1]
            else:
                base_val = base_val_flat[0]
        
        if hasattr(base_val, 'item'):
            base_val = base_val.item()
            
        return {
            "base_value": float(base_val),
            "contributions": contributions[:10]
        }
        
    except Exception as e:
        import traceback
        traceback.print_exc()
        raise HTTPException(status_code=500, detail=f"Explain failed: {str(e)}")


@app.get("/metrics")
def metrics():
    """Prometheus scrape endpoint."""
    from fastapi.responses import Response
    return Response(content=generate_latest(), media_type=CONTENT_TYPE_LATEST)


@app.get("/stats")
def stats(company_id: int):    
    try:
        metadata = load_model_metadata()
        
        # Load live history from Database (Filtered by Company)
        history = get_predictions_history(company_id=company_id, limit=100)
        
        # Calculate dynamic metrics from live predictions
        live_metrics = calculate_live_metrics(history)
        
        return {
            # Static training metrics (for reference)
            "training_auc": metadata.get("training_auc"),
            "training_churn_rate": metadata.get("churn_rate"),
            "total_samples": metadata.get("total_samples"),
            "feature_importance": metadata.get("feature_importance", []),
            
            # DYNAMIC live metrics (updates with each prediction!)
            "live_auc": live_metrics["live_auc"],
            "live_churn_rate": live_metrics["live_churn_rate"],
            "live_accuracy": live_metrics["live_accuracy"],
            "live_avg_probability": live_metrics["live_avg_probability"],
            "live_sample_size": live_metrics["sample_size"],
            
            # Use live metrics for display (fallback to training if not enough data)
            "churn_rate": live_metrics["live_churn_rate"] if live_metrics["live_churn_rate"] is not None else metadata.get("churn_rate"),
            
            # Additional live data
            "live_history": history,
            "live_count": len(history), # This is valid for the last 100 loaded
            "live_drivers": calculate_live_drivers(history)
        }
    except Exception as e:
        import traceback
        traceback.print_exc()
        raise HTTPException(status_code=500, detail=f"Error loading stats: {str(e)}")


@app.get("/")
def root():
    return {"service": "churn-prediction", "status": "ok"}
