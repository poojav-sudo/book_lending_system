//! Session Model
//! Handles user session tokens for authentication

use sqlx::FromRow;
use uuid::Uuid;
use chrono::{Utc, Duration};
use crate::db::DbPool;
use crate::models::User;

/// Session model representing a row in the sessions table
#[derive(Debug, Clone, FromRow)]
pub struct Session {
    pub id: i64,
    pub user_id: i64,
    pub token: String,
    pub expires_at: String,
    pub created_at: String,
}

impl Session {
    /// Create a new session for a user (24-hour expiry)
    pub async fn create(pool: &DbPool, user_id: i64) -> Result<Self, sqlx::Error> {
        let token = Uuid::new_v4().to_string();
        let expires_at = (Utc::now() + Duration::hours(24)).format("%Y-%m-%d %H:%M:%S").to_string();

        let result = sqlx::query(
            "INSERT INTO sessions (user_id, token, expires_at) VALUES (?, ?, ?)"
        )
        .bind(user_id)
        .bind(&token)
        .bind(&expires_at)
        .execute(pool)
        .await?;

        let id = result.last_insert_rowid();
        
        Ok(Session {
            id,
            user_id,
            token,
            expires_at,
            created_at: Utc::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        })
    }

    /// Find a session by token
    pub async fn find_by_token(pool: &DbPool, token: &str) -> Result<Option<Self>, sqlx::Error> {
        sqlx::query_as::<_, Session>("SELECT * FROM sessions WHERE token = ?")
            .bind(token)
            .fetch_optional(pool)
            .await
    }

    /// Validate a session token and return the associated user
    pub async fn validate_token(pool: &DbPool, token: &str) -> Result<Option<User>, sqlx::Error> {
        // Find session
        let session = match Self::find_by_token(pool, token).await? {
            Some(s) => s,
            None => return Ok(None),
        };

        // Check if expired
        let now = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
        if session.expires_at < now {
            // Delete expired session
            Self::delete_by_token(pool, token).await?;
            return Ok(None);
        }

        // Get user
        User::find_by_id(pool, session.user_id).await
    }

    /// Delete a session by token (logout)
    pub async fn delete_by_token(pool: &DbPool, token: &str) -> Result<bool, sqlx::Error> {
        let result = sqlx::query("DELETE FROM sessions WHERE token = ?")
            .bind(token)
            .execute(pool)
            .await?;
        
        Ok(result.rows_affected() > 0)
    }

    /// Delete all sessions for a user
    pub async fn delete_by_user_id(pool: &DbPool, user_id: i64) -> Result<(), sqlx::Error> {
        sqlx::query("DELETE FROM sessions WHERE user_id = ?")
            .bind(user_id)
            .execute(pool)
            .await?;
        
        Ok(())
    }

    /// Clean up expired sessions
    pub async fn cleanup_expired(pool: &DbPool) -> Result<u64, sqlx::Error> {
        let now = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
        
        let result = sqlx::query("DELETE FROM sessions WHERE expires_at < ?")
            .bind(now)
            .execute(pool)
            .await?;
        
        Ok(result.rows_affected())
    }
}
