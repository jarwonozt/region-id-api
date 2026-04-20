use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use sqlx::{postgres::PgPoolOptions, PgPool};
use std::{
    env,
    io::{self, ErrorKind},
    net::SocketAddr,
};
use tokio::net::TcpListener;

#[derive(Clone)]
struct AppState {
    pool: PgPool,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
struct Province {
    id: i64,
    name: String,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
struct District {
    id: i64,
    name: String,
    province_id: i64,
    longitude: Option<f64>,
    latitude: Option<f64>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
struct Subdistrict {
    id: i64,
    name: String,
    district_id: i64,
    longitude: Option<f64>,
    latitude: Option<f64>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
struct Village {
    id: i64,
    name: String,
    subdistrict_id: i64,
    longitude: Option<f64>,
    latitude: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct DistrictQuery {
    province_id: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct SubdistrictQuery {
    district_id: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct VillageQuery {
    subdistrict_id: Option<i64>,
}

#[derive(Debug, Serialize)]
struct ErrorResponse {
    error: String,
}

#[derive(Debug)]
struct ApiError {
    status: StatusCode,
    message: String,
}

impl ApiError {
    fn bad_request(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            message: message.into(),
        }
    }

    fn not_found(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::NOT_FOUND,
            message: message.into(),
        }
    }

    fn internal(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            message: message.into(),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let payload = Json(ErrorResponse {
            error: self.message,
        });
        (self.status, payload).into_response()
    }
}

#[derive(Debug, Serialize)]
struct HealthResponse {
    status: &'static str,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv_override().ok();

    let database_url = build_database_url()?;
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await?;

    let state = AppState { pool };
    let app = Router::new()
        .route("/health", get(health_check))
        .route("/provinces", get(list_provinces))
        .route("/provinces/{id}", get(get_province))
        .route("/provinces/{id}/districts", get(list_districts_by_province))
        .route("/districts", get(list_districts))
        .route("/districts/{id}", get(get_district))
        .route("/districts/{id}/subdistricts", get(list_subdistricts_by_district))
        .route("/subdistricts", get(list_subdistricts))
        .route("/subdistricts/{id}", get(get_subdistrict))
        .route("/subdistricts/{id}/villages", get(list_villages_by_subdistrict))
        .route("/villages", get(list_villages))
        .route("/villages/{id}", get(get_village))
        .with_state(state);

    let app_addr = env::var("APP_ADDR").unwrap_or_else(|_| "0.0.0.0:3000".to_string());
    let socket_addr: SocketAddr = app_addr.parse()?;
    let listener = TcpListener::bind(socket_addr).await?;

    println!("REST API berjalan di http://{}", listener.local_addr()?);
    axum::serve(listener, app).await?;

    Ok(())
}

async fn health_check() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

async fn list_provinces(State(state): State<AppState>) -> Result<Json<Vec<Province>>, ApiError> {
    let provinces = sqlx::query_as::<_, Province>("SELECT id, name FROM provinces ORDER BY id ASC")
        .fetch_all(&state.pool)
        .await
        .map_err(map_sqlx_error)?;

    Ok(Json(provinces))
}

async fn get_province(
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> Result<Json<Province>, ApiError> {
    validate_positive_id(id, "province id")?;

    let province = sqlx::query_as::<_, Province>("SELECT id, name FROM provinces WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.pool)
        .await
        .map_err(map_sqlx_error)?;

    match province {
        Some(data) => Ok(Json(data)),
        None => Err(ApiError::not_found("Data province tidak ditemukan")),
    }
}

async fn list_districts(
    State(state): State<AppState>,
    Query(params): Query<DistrictQuery>,
) -> Result<Json<Vec<District>>, ApiError> {
    if let Some(province_id) = params.province_id {
        validate_positive_id(province_id, "province_id")?;

        let districts = sqlx::query_as::<_, District>(
            "SELECT id, name, province_id, longitude, latitude FROM districts WHERE province_id = $1 ORDER BY id ASC",
        )
        .bind(province_id)
        .fetch_all(&state.pool)
        .await
        .map_err(map_sqlx_error)?;

        return Ok(Json(districts));
    }

    let districts =
        sqlx::query_as::<_, District>(
            "SELECT id, name, province_id, longitude, latitude FROM districts ORDER BY id ASC",
        )
            .fetch_all(&state.pool)
            .await
            .map_err(map_sqlx_error)?;

    Ok(Json(districts))
}

async fn get_district(
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> Result<Json<District>, ApiError> {
    validate_positive_id(id, "district id")?;

    let district =
        sqlx::query_as::<_, District>(
            "SELECT id, name, province_id, longitude, latitude FROM districts WHERE id = $1",
        )
            .bind(id)
            .fetch_optional(&state.pool)
            .await
            .map_err(map_sqlx_error)?;

    match district {
        Some(data) => Ok(Json(data)),
        None => Err(ApiError::not_found("Data district tidak ditemukan")),
    }
}

async fn list_subdistricts(
    State(state): State<AppState>,
    Query(params): Query<SubdistrictQuery>,
) -> Result<Json<Vec<Subdistrict>>, ApiError> {
    if let Some(district_id) = params.district_id {
        validate_positive_id(district_id, "district_id")?;

        let subdistricts = sqlx::query_as::<_, Subdistrict>(
            "SELECT id, name, district_id, longitude, latitude FROM subdistricts WHERE district_id = $1 ORDER BY id ASC",
        )
        .bind(district_id)
        .fetch_all(&state.pool)
        .await
        .map_err(map_sqlx_error)?;

        return Ok(Json(subdistricts));
    }

    let subdistricts = sqlx::query_as::<_, Subdistrict>(
        "SELECT id, name, district_id, longitude, latitude FROM subdistricts ORDER BY id ASC",
    )
    .fetch_all(&state.pool)
    .await
    .map_err(map_sqlx_error)?;

    Ok(Json(subdistricts))
}

async fn get_subdistrict(
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> Result<Json<Subdistrict>, ApiError> {
    validate_positive_id(id, "subdistrict id")?;

    let subdistrict =
        sqlx::query_as::<_, Subdistrict>(
            "SELECT id, name, district_id, longitude, latitude FROM subdistricts WHERE id = $1",
        )
            .bind(id)
            .fetch_optional(&state.pool)
            .await
            .map_err(map_sqlx_error)?;

    match subdistrict {
        Some(data) => Ok(Json(data)),
        None => Err(ApiError::not_found("Data subdistrict tidak ditemukan")),
    }
}

async fn list_villages(
    State(state): State<AppState>,
    Query(params): Query<VillageQuery>,
) -> Result<Json<Vec<Village>>, ApiError> {
    if let Some(subdistrict_id) = params.subdistrict_id {
        validate_positive_id(subdistrict_id, "subdistrict_id")?;

        let villages = sqlx::query_as::<_, Village>(
            "SELECT id, name, subdistrict_id, longitude, latitude FROM villages WHERE subdistrict_id = $1 ORDER BY id ASC",
        )
        .bind(subdistrict_id)
        .fetch_all(&state.pool)
        .await
        .map_err(map_sqlx_error)?;

        return Ok(Json(villages));
    }

    let villages =
        sqlx::query_as::<_, Village>(
            "SELECT id, name, subdistrict_id, longitude, latitude FROM villages ORDER BY id ASC",
        )
            .fetch_all(&state.pool)
            .await
            .map_err(map_sqlx_error)?;

    Ok(Json(villages))
}

async fn get_village(
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> Result<Json<Village>, ApiError> {
    validate_positive_id(id, "village id")?;

    let village =
        sqlx::query_as::<_, Village>(
            "SELECT id, name, subdistrict_id, longitude, latitude FROM villages WHERE id = $1",
        )
            .bind(id)
            .fetch_optional(&state.pool)
            .await
            .map_err(map_sqlx_error)?;

    match village {
        Some(data) => Ok(Json(data)),
        None => Err(ApiError::not_found("Data village tidak ditemukan")),
    }
}

async fn list_districts_by_province(
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> Result<Json<Vec<District>>, ApiError> {
    validate_positive_id(id, "province id")?;

    let districts = sqlx::query_as::<_, District>(
        "SELECT id, name, province_id, longitude, latitude FROM districts WHERE province_id = $1 ORDER BY id ASC",
    )
    .bind(id)
    .fetch_all(&state.pool)
    .await
    .map_err(map_sqlx_error)?;

    Ok(Json(districts))
}

async fn list_subdistricts_by_district(
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> Result<Json<Vec<Subdistrict>>, ApiError> {
    validate_positive_id(id, "district id")?;

    let subdistricts = sqlx::query_as::<_, Subdistrict>(
        "SELECT id, name, district_id, longitude, latitude FROM subdistricts WHERE district_id = $1 ORDER BY id ASC",
    )
    .bind(id)
    .fetch_all(&state.pool)
    .await
    .map_err(map_sqlx_error)?;

    Ok(Json(subdistricts))
}

async fn list_villages_by_subdistrict(
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> Result<Json<Vec<Village>>, ApiError> {
    validate_positive_id(id, "subdistrict id")?;

    let villages = sqlx::query_as::<_, Village>(
        "SELECT id, name, subdistrict_id, longitude, latitude FROM villages WHERE subdistrict_id = $1 ORDER BY id ASC",
    )
    .bind(id)
    .fetch_all(&state.pool)
    .await
    .map_err(map_sqlx_error)?;

    Ok(Json(villages))
}

fn validate_positive_id(id: i64, field_name: &str) -> Result<(), ApiError> {
    if id <= 0 {
        return Err(ApiError::bad_request(format!(
            "{} harus lebih dari 0",
            field_name
        )));
    }

    Ok(())
}

fn map_sqlx_error(error: sqlx::Error) -> ApiError {
    ApiError::internal(error.to_string())
}

fn build_database_url() -> Result<String, io::Error> {
    let db_connection = env::var("DB_CONNECTION").unwrap_or_else(|_| "pgsql".to_string());
    if db_connection != "pgsql" && db_connection != "postgres" {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            "DB_CONNECTION harus pgsql atau postgres",
        ));
    }

    let host = read_required_env("DB_HOST")?;
    let port = read_required_env("DB_PORT")?;
    let database = read_required_env("DB_DATABASE")?;
    let username = read_required_env("DB_USERNAME")?;
    let password = env::var("DB_PASSWORD").unwrap_or_default();

    Ok(format!(
        "postgres://{}:{}@{}:{}/{}",
        username, password, host, port, database
    ))
}

fn read_required_env(key: &str) -> Result<String, io::Error> {
    match env::var(key) {
        Ok(value) if !value.trim().is_empty() => Ok(value),
        _ => Err(io::Error::new(
            ErrorKind::InvalidInput,
            format!("Environment variable {} wajib diisi", key),
        )),
    }
}
