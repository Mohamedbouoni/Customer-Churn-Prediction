# app/data_preprocessing.py
import pandas as pd
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DATA_IN = ROOT / "data" / "WA_Fn-UseC_-Telco-Customer-Churn.csv"
DATA_OUT = ROOT / "data" / "cleaned.csv"

def preprocess(infile=DATA_IN, outfile=DATA_OUT):
    df = pd.read_csv(infile)

    # Drop duplicate or useless columns
    if 'customerID' in df.columns:
        df = df.drop(columns=['customerID'])

    # Convert TotalCharges to numeric (it has spaces)
    if 'TotalCharges' in df.columns:
        df['TotalCharges'] = pd.to_numeric(df['TotalCharges'], errors='coerce')

    # Fill missing numeric with median
    for col in df.select_dtypes(include=['float64', 'int64']).columns:
        df[col] = df[col].fillna(df[col].median())

    # Replace whitespace-only strings with NaN then fill categorical NAs with 'No'
    df = df.replace(r'^\s*$', pd.NA, regex=True)
    for col in df.select_dtypes(include=['object']).columns:
        df[col] = df[col].fillna('Unknown')

    # Convert target to 0/1
    if 'Churn' in df.columns:
        df['Churn'] = df['Churn'].map({'Yes': 1, 'No': 0})

    # Save cleaned CSV
    outfile.parent.mkdir(parents=True, exist_ok=True)
    df.to_csv(outfile, index=False)
    print(f"Saved cleaned data to {outfile}")

if __name__ == "__main__":
    preprocess()
