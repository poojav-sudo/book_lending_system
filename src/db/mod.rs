//! Database module for handling SQLite connections and queries

use sqlx::{sqlite::SqlitePoolOptions, Pool, Sqlite};
use std::fs;
use std::path::Path;

pub type DbPool = Pool<Sqlite>;

/// Initialize the database connection pool
pub async fn init_pool(database_url: &str) -> Result<DbPool, sqlx::Error> {
    // Extract the file path from the URL (remove sqlite: prefix if present)
    let db_path = database_url.strip_prefix("sqlite:").unwrap_or(database_url);
    
    // Create the database file if it doesn't exist
    if !Path::new(db_path).exists() {
        log::info!("Creating new database file: {}", db_path);
        fs::File::create(db_path).expect("Failed to create database file");
    }

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await?;

    log::info!("Database connection pool established");
    Ok(pool)
}

/// Run database migrations
pub async fn run_migrations(pool: &DbPool) -> Result<(), sqlx::Error> {
    log::info!("Running database migrations...");
    
    // Read and execute the migration file
    let migration_sql = fs::read_to_string("migrations/001_initial.sql")
        .expect("Failed to read migration file");

    // Execute the SQL as multiple statements
    // We split by ';' but avoid skipping the whole block if it has a comment
    for statement in migration_sql.split(';') {
        let mut lines = Vec::new();
        for line in statement.lines() {
            let trimmed_line = line.trim();
            if !trimmed_line.is_empty() && !trimmed_line.starts_with("--") {
                lines.push(line);
            }
        }
        
        let cleaned_statement = lines.join("\n").trim().to_string();
        if !cleaned_statement.is_empty() {
            sqlx::query(&cleaned_statement)
                .execute(pool)
                .await
                .map_err(|e| {
                    log::error!("Migration statement error: {}", e);
                    log::error!("Statement was: {}", cleaned_statement);
                    e
                })?; // Stop on error during initial setup
        }
    }

    log::info!("Database migrations completed");
    
    // Seed the default admin user
    seed_admin(pool).await?;
    
    Ok(())
}

/// Seed the default admin user if it doesn't exist
async fn seed_admin(pool: &DbPool) -> Result<(), sqlx::Error> {
    use crate::models::{User, UserRole};
    
    match User::find_by_username(pool, "admin").await? {
        Some(_) => {
            // Admin already exists, update password to ensure it's admin123
            let password_hash = bcrypt::hash("admin123", 12).map_err(|e| {
                sqlx::Error::Protocol(e.to_string())
            })?;
            
            sqlx::query("UPDATE users SET password_hash = ?, role = 'admin' WHERE username = 'admin'")
                .bind(password_hash)
                .execute(pool)
                .await?;
            
            log::debug!("Admin user password reset to default");
        }
        None => {
            let password_hash = bcrypt::hash("admin123", 12).map_err(|e| {
                sqlx::Error::Protocol(e.to_string())
            })?;
            
            User::create(pool, "admin", "admin@library.com", &password_hash, &UserRole::Admin).await?;
            log::info!("Default admin user created: admin / admin123");
        }
    }
    
    Ok(())
}
