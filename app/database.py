# app/database.py
import mysql.connector
from mysql.connector import Error
import os
from contextlib import contextmanager

# Database configuration from environment
DB_CONFIG = {
    'host': os.getenv('MYSQL_HOST', 'mysql'),
    'port': int(os.getenv('MYSQL_PORT', 3306)),
    'database': os.getenv('MYSQL_DATABASE', 'ml_platform'),
    'user': os.getenv('MYSQL_USER', 'mluser'),
    'password': os.getenv('MYSQL_PASSWORD', 'mlpass_2024'),
}


@contextmanager
def get_db_connection():
    """Context manager for database connections"""
    connection = None
    try:
        connection = mysql.connector.connect(**DB_CONFIG)
        yield connection
    except Error as e:
        print(f"Database error: {e}")
        raise
    finally:
        if connection and connection.is_connected():
            connection.close()


def save_prediction_to_db(input_data: dict, prediction: int, probability: float, company_id: int):
    """Save prediction to MySQL database"""
    try:
        with get_db_connection() as conn:
            cursor = conn.cursor()
            
            query = """
            INSERT INTO predictions 
            (company_id, timestamp, tenure, monthly_charges, contract, internet_service, prediction, probability)
            VALUES (%s, NOW(), %s, %s, %s, %s, %s, %s)
            """
            
            values = (
                company_id,
                input_data.get('tenure'),
                input_data.get('MonthlyCharges'),
                input_data.get('Contract'),
                input_data.get('InternetService'),
                prediction,
                probability
            )
            
            cursor.execute(query, values)
            conn.commit()
            cursor.close()
            
    except Error as e:
        print(f"Failed to save prediction: {e}")
        # Don't raise - prediction succeeded, just logging failed


def get_predictions_history(company_id: int, limit=100):
    """Get recent predictions from database for a specific company"""
    try:
        with get_db_connection() as conn:
            cursor = conn.cursor(dictionary=True)
            
            query = """
            SELECT 
                timestamp,
                tenure,
                monthly_charges AS MonthlyCharges,
                contract AS Contract,
                internet_service AS InternetService,
                prediction,
                probability
            FROM predictions
            WHERE company_id = %s
            ORDER BY timestamp DESC
            LIMIT %s
            """
            
            cursor.execute(query, (company_id, limit))
            results = cursor.fetchall()
            cursor.close()
            
            # Convert to the format expected by the frontend
            history = []
            for row in results:
                history.append({
                    'timestamp': row['timestamp'].isoformat(),
                    'input': {
                        'tenure': row['tenure'],
                        'MonthlyCharges': float(row['MonthlyCharges']) if row['MonthlyCharges'] is not None else 0.0,
                        'Contract': row['contract'],
                        'InternetService': row['internet_service']
                    },
                    'prediction': row['prediction'],
                    'probability': float(row['probability'])
                })
            
            return history
            
    except Error as e:
        print(f"Failed to fetch predictions: {e}")
        return []


def get_prediction_stats(company_id: int):
    """Get aggregated stats from database for a specific company"""
    try:
        with get_db_connection() as conn:
            cursor = conn.cursor(dictionary=True)
            
            query = """
            SELECT 
                COUNT(*) as total_count,
                SUM(CASE WHEN prediction = 1 THEN 1 ELSE 0 END) as churn_count,
                AVG(probability) as avg_probability
            FROM predictions
            WHERE company_id = %s
            """
            
            cursor.execute(query, (company_id,))
            result = cursor.fetchone()
            cursor.close()
            
            if result and result['total_count'] > 0:
                return {
                    'total_count': result['total_count'],
                    'churn_count': result['churn_count'],
                    'churn_rate': result['churn_count'] / result['total_count'],
                    'avg_probability': float(result['avg_probability'])
                }
            
            return None
            
    except Error as e:
        print(f"Failed to fetch stats: {e}")
        return None
