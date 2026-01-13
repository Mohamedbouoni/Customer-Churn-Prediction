# app/utils.py
import pandas as pd
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent
MODEL_META = ROOT / "model"
COLUMNS_PATH = MODEL_META / "model_columns.json"

def load_model_columns():
    with open(COLUMNS_PATH, "r") as f:
        meta = json.load(f)
    return meta["model_columns"]

def load_model_metadata():
    with open(COLUMNS_PATH, "r") as f:
        meta = json.load(f)
    return meta.get("stats", {})

def align_input_to_model(df_input, model_columns):
    """
    df_input: pandas DataFrame (single row)
    model_columns: list of column names used during training
    Returns DataFrame with columns aligned (missing filled with 0).
    """
    df = pd.get_dummies(df_input, drop_first=False)
    # add missing cols
    for c in model_columns:
        if c not in df.columns:
            df[c] = 0
    # ensure same order
    df = df[model_columns]
    return df
