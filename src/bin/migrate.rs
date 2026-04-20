use rust_region_api::migration::Migrator;
use sea_orm_migration::prelude::cli;
use std::env;

#[tokio::main]
async fn main() {
    dotenvy::dotenv_override().ok();

    if let Ok(database_url) = build_database_url_from_parts() {
        unsafe {
            env::set_var("DATABASE_URL", database_url);
        }
    }

    cli::run_cli(Migrator).await;
}

fn build_database_url_from_parts() -> Result<String, String> {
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

fn read_required_env(key: &str) -> Result<String, String> {
    match env::var(key) {
        Ok(value) if !value.trim().is_empty() => Ok(value),
        _ => Err(format!("Environment variable {} wajib diisi", key)),
    }
}
