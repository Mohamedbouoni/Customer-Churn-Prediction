# app/train_model.py
import pandas as pd
from sklearn.model_selection import train_test_split, GridSearchCV
from sklearn.ensemble import RandomForestClassifier
from sklearn.metrics import classification_report, roc_auc_score
import joblib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CLEANED = ROOT / "data" / "cleaned.csv"
MODEL_DIR = ROOT / "app" / "model"
MODEL_DIR.mkdir(parents=True, exist_ok=True)
MODEL_PATH = MODEL_DIR / "rf_model.joblib"
COLUMNS_PATH = MODEL_DIR / "model_columns.json"

def load_data():
    df = pd.read_csv(CLEANED)
    return df

def preprocess_for_model(df):
    # simple get_dummies approach (keeps same columns for serving)
    X = df.drop(columns=['Churn'])
    y = df['Churn']
    X = pd.get_dummies(X, drop_first=False)
    return X, y

def train_and_save():
    df = load_data()
    X, y = preprocess_for_model(df)

    X_train, X_test, y_train, y_test = train_test_split(X, y, test_size=0.2, random_state=42, stratify=y)

    # Quick grid search for n_estimators / max_depth (fast)
    param_grid = {'n_estimators': [100], 'max_depth': [10, 20, None]}
    rf = RandomForestClassifier(random_state=42, n_jobs=-1)
    gs = GridSearchCV(rf, param_grid, cv=3, scoring='roc_auc', n_jobs=-1)
    gs.fit(X_train, y_train)

    best = gs.best_estimator_
    y_pred = best.predict(X_test)
    y_proba = best.predict_proba(X_test)[:, 1]
    print("Best params:", gs.best_params_)
    print(classification_report(y_test, y_pred))
    print("ROC AUC:", roc_auc_score(y_test, y_proba))

    # Save model and feature columns
    joblib.dump(best, MODEL_PATH)
    
    # Calculate more metadata for dashboard
    importances = best.feature_importances_.tolist()
    feature_names = X.columns.tolist()
    importance_map = sorted(
        [{"feature": f, "importance": round(i, 4)} for f, i in zip(feature_names, importances)],
        key=lambda x: x["importance"],
        reverse=True
    )

    stats = {
        "total_samples": len(df),
        "churn_rate": float(y.mean()),
        "class_distribution": y.value_counts().to_dict(),
        "training_auc": float(roc_auc_score(y_test, y_proba)),
        "feature_importance": importance_map[:10]  # Top 10
    }

    # Save feature columns and stats
    with open(COLUMNS_PATH, "w") as f:
        json.dump({"model_columns": feature_names, "stats": stats}, f)

    print(f"Saved model to {MODEL_PATH}")
    print(f"Saved model metadata to {COLUMNS_PATH}")

if __name__ == "__main__":
    train_and_save()
