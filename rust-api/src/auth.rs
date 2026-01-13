use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};
use sqlx::{MySql, Pool, Row};
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use jsonwebtoken::{encode, DecodingKey, EncodingKey, Header, Validation};
use std::time::{SystemTime, UNIX_EPOCH};

// Share database pool via State
#[derive(Clone)]
pub struct AppState {
    pub db: Pool<MySql>,
}

// --- Models ---

#[derive(Deserialize)]
pub struct LoginPayload {
    pub email: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct RegisterPayload {
    pub company_name: String,
    pub full_name: String,
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct AuthResponse {
    pub token: String,
    pub company_id: i32,
    pub user_name: String,
    pub role: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String, // email
    pub user_id: i32,
    pub company_id: i32,
    pub role: String,
    pub exp: usize,
}

// --- Helpers ---

const JWT_SECRET: &[u8] = b"secret_key_change_this_in_production"; // TOOD: Move to env

fn create_token(user_id: i32, company_id: i32, email: &str, role: &str) -> Result<String, StatusCode> {
    let expiration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .as_secs() as usize
        + 3600 * 24; // 24 hours

    let claims = Claims {
        sub: email.to_owned(),
        user_id,
        company_id,
        role: role.to_owned(),
        exp: expiration,
    };

    encode(&Header::default(), &claims, &EncodingKey::from_secret(JWT_SECRET))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

// --- Handlers ---

pub async fn login_handler(
    State(state): State<AppState>,
    Json(payload): Json<LoginPayload>,
) -> Result<impl IntoResponse, StatusCode> {
    // Fetch user
    let user = sqlx::query("SELECT id, company_id, password_hash, role, full_name FROM users WHERE email = ?")
        .bind(&payload.email)
        .fetch_optional(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if let Some(user) = user {
        let password_hash: String = user.try_get("password_hash").unwrap();
        
        // Verify password
        let parsed_hash = PasswordHash::new(&password_hash).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        if Argon2::default().verify_password(payload.password.as_bytes(), &parsed_hash).is_ok() {
            let user_id: i32 = user.try_get("id").unwrap();
            let company_id: i32 = user.try_get("company_id").unwrap();
            let role: String = user.try_get("role").unwrap();
            let full_name: String = user.try_get("full_name").unwrap();

            let token = create_token(user_id, company_id, &payload.email, &role)?;

            return Ok(Json(AuthResponse {
                token,
                company_id,
                user_name: full_name,
                role,
            }));
        }
    }

    Err(StatusCode::UNAUTHORIZED)
}

pub async fn register_handler(
    State(state): State<AppState>,
    Json(payload): Json<RegisterPayload>,
) -> Result<impl IntoResponse, StatusCode> {
    // 1. Check if user exists
    let exists: Option<i32> = sqlx::query_scalar("SELECT 1 FROM users WHERE email = ?")
        .bind(&payload.email)
        .fetch_optional(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if exists.is_some() {
        return Err(StatusCode::CONFLICT);
    }

    // 2. Hash password
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let password_hash = argon2.hash_password(payload.password.as_bytes(), &salt)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .to_string();

    // 3. Transaction: Create Company -> Create User
    let mut tx = state.db.begin().await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Create Company
    let company_id: i64 = sqlx::query("INSERT INTO companies (name, plan) VALUES (?, 'free')")
        .bind(&payload.company_name)
        .execute(&mut *tx)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .last_insert_id() as i64; // returns u64

    // Create User
    let user_id: i64 = sqlx::query(
        "INSERT INTO users (company_id, email, password_hash, role, full_name) VALUES (?, ?, ?, 'admin', ?)"
    )
    .bind(company_id)
    .bind(&payload.email)
    .bind(&password_hash)
    .bind(&payload.full_name)
    .execute(&mut *tx)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .last_insert_id() as i64;

    tx.commit().await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // 4. Generate Token
    let token = create_token(user_id as i32, company_id as i32, &payload.email, "admin")?;

    Ok(Json(AuthResponse {
        token,
        company_id: company_id as i32,
        user_name: payload.full_name,
        role: "admin".to_string(),
    }))
}
