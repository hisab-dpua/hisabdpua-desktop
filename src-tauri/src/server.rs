use axum::{
    extract::Json,
    http::{Method, StatusCode},
    response::IntoResponse,
    routing::{get, post},
    Router,
};
use serde::Deserialize;
use std::net::SocketAddr;
use tower_http::cors::{Any, CorsLayer};

use crate::commands::calendar_cmd::{gregorian_to_hijri_command, hijri_to_gregorian_command};
use crate::commands::validation::validate_location_command;
use crate::commands::hilal::{
    calculate_hilal_visibility_command, calculate_hilal_visibility_hijri_command,
};
use crate::get_prayer_times; // From lib.rs
use crate::GeoLocation;
use crate::astronomy::astro_provider::EngineType;

// Input wrapper structs since Axum needs to deserialize JSON body
#[derive(Deserialize)]
pub struct CalculateHilalPayload {
    pub location: GeoLocation,
    pub year: i32,
    pub month: u8,
    pub day: u8,
    #[serde(alias = "engineType")]
    pub engine_type: EngineType,
}

#[derive(Deserialize)]
pub struct CalculateHilalHijriPayload {
    pub location: GeoLocation,
    #[serde(alias = "hijriYear")]
    pub hijri_year: i32,
    #[serde(alias = "hijriMonth")]
    pub hijri_month: u8,
    #[serde(alias = "hijriDay")]
    pub hijri_day: u8,
    #[serde(alias = "engineType")]
    pub engine_type: EngineType,
}

#[derive(Deserialize)]
pub struct ValidateLocationPayload {
    pub location: GeoLocation,
}

#[derive(Deserialize)]
pub struct DateConversionPayload {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

#[derive(Deserialize)]
pub struct PrayerTimesPayload {
    pub location: GeoLocation,
    pub date: String,
}

// Handler functions
async fn health_check() -> impl IntoResponse {
    (StatusCode::OK, "Server is running")
}

async fn handle_calculate_hilal(
    Json(payload): Json<CalculateHilalPayload>,
) -> impl IntoResponse {
    println!("📡 HTTP Request: calculate_hilal");
    match calculate_hilal_visibility_command(
        payload.location,
        payload.year,
        payload.month,
        payload.day,
        payload.engine_type,
    ) {
        Ok(result) => (StatusCode::OK, Json(result)).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e).into_response(),
    }
}

async fn handle_calculate_hilal_hijri(
    Json(payload): Json<CalculateHilalHijriPayload>,
) -> impl IntoResponse {
    println!("📡 HTTP Request: calculate_hilal_hijri");
    match calculate_hilal_visibility_hijri_command(
        payload.location,
        payload.hijri_year,
        payload.hijri_month,
        payload.hijri_day,
        payload.engine_type,
    ) {
        Ok(result) => (StatusCode::OK, Json(result)).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e).into_response(),
    }
}

async fn handle_validate_location(
    Json(payload): Json<ValidateLocationPayload>,
) -> impl IntoResponse {
    println!("📡 HTTP Request: validate_location");
    match validate_location_command(payload.location) {
        Ok(result) => (StatusCode::OK, Json(result)).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e).into_response(),
    }
}

async fn handle_gregorian_to_hijri(
    Json(payload): Json<DateConversionPayload>,
) -> impl IntoResponse {
    println!("📡 HTTP Request: gregorian_to_hijri");
    match gregorian_to_hijri_command(payload.year, payload.month, payload.day) {
        Ok(result) => (StatusCode::OK, Json(result)).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e).into_response(),
    }
}

async fn handle_hijri_to_gregorian(
    Json(payload): Json<DateConversionPayload>,
) -> impl IntoResponse {
    println!("📡 HTTP Request: hijri_to_gregorian");
    match hijri_to_gregorian_command(payload.year, payload.month, payload.day) {
        Ok(result) => (StatusCode::OK, Json(result)).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e).into_response(),
    }
}

async fn handle_get_prayer_times(
    Json(payload): Json<PrayerTimesPayload>,
) -> impl IntoResponse {
    println!("📡 HTTP Request: get_prayer_times");
    match get_prayer_times(payload.location, payload.date) {
        Ok(result) => (StatusCode::OK, Json(result)).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e).into_response(),
    }
}

// Start server function
pub async fn start_server() {
    // Determine port - try environment variable or default to 3000
    let port = std::env::var("PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(3000);

    // Setup CORS
    let cors = CorsLayer::new()
        .allow_origin(Any) // Allow any origin (safe for local network tool)
        .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
        .allow_headers(Any);

    // Build router
    let app = Router::new()
        .route("/api/health", get(health_check))
        .route("/api/calculate_hilal", post(handle_calculate_hilal))
        .route(
            "/api/calculate_hilal_hijri",
            post(handle_calculate_hilal_hijri),
        )
        .route("/api/validate_location", post(handle_validate_location))
        .route("/api/gregorian_to_hijri", post(handle_gregorian_to_hijri))
        .route("/api/hijri_to_gregorian", post(handle_hijri_to_gregorian))
        .route("/api/get_prayer_times", post(handle_get_prayer_times))
        .layer(cors);

    // Bind address
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    println!("🚀 Sidecar HTTP Server listening on http://{}", addr);

    // Run server
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
