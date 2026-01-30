//! Lending Record Model
//! Handles book borrowing and returning operations

use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use chrono::{Utc, Duration};
use crate::db::DbPool;

/// Lending record status
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LendingStatus {
    Active,
    Returned,
    Overdue,
}

impl From<String> for LendingStatus {
    fn from(s: String) -> Self {
        match s.to_lowercase().as_str() {
            "active" => LendingStatus::Active,
            "returned" => LendingStatus::Returned,
            "overdue" => LendingStatus::Overdue,
            _ => LendingStatus::Active,
        }
    }
}

/// Lending record model
#[derive(Debug, Clone, FromRow, Serialize)]
pub struct LendingRecord {
    pub id: i64,
    pub user_id: i64,
    pub book_id: i64,
    pub borrowed_at: String,
    pub due_date: String,
    pub returned_at: Option<String>,
    pub status: String,
}

/// Extended lending record with book and user info
#[derive(Debug, Serialize)]
pub struct LendingRecordWithDetails {
    pub id: i64,
    pub user_id: i64,
    pub username: String,
    pub book_id: i64,
    pub book_title: String,
    pub book_author: String,
    pub borrowed_at: String,
    pub due_date: String,
    pub returned_at: Option<String>,
    pub status: String,
    pub is_overdue: bool,
    pub days_overdue: i64,
}

/// Request to borrow a book
#[derive(Debug, Deserialize)]
pub struct BorrowRequest {
    pub book_id: i64,
}

/// Request to return a book
#[derive(Debug, Deserialize)]
pub struct ReturnRequest {
    pub lending_id: i64,
}

/// Row for the joined query
#[derive(Debug, FromRow)]
struct LendingWithDetailsRow {
    pub id: i64,
    pub user_id: i64,
    pub username: String,
    pub book_id: i64,
    pub book_title: String,
    pub book_author: String,
    pub borrowed_at: String,
    pub due_date: String,
    pub returned_at: Option<String>,
    pub status: String,
}

impl LendingRecord {
    /// Create a new lending record (borrow a book)
    /// Default loan period is 14 days
    pub async fn create(pool: &DbPool, user_id: i64, book_id: i64) -> Result<Self, sqlx::Error> {
        let borrowed_at = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let due_date = (Utc::now() + Duration::days(14)).format("%Y-%m-%d %H:%M:%S").to_string();

        let result = sqlx::query(
            "INSERT INTO lending_records (user_id, book_id, borrowed_at, due_date, status) VALUES (?, ?, ?, ?, 'active')"
        )
        .bind(user_id)
        .bind(book_id)
        .bind(&borrowed_at)
        .bind(&due_date)
        .execute(pool)
        .await?;

        let id = result.last_insert_rowid();
        
        Ok(LendingRecord {
            id,
            user_id,
            book_id,
            borrowed_at,
            due_date,
            returned_at: None,
            status: "active".to_string(),
        })
    }

    /// Find a lending record by ID
    pub async fn find_by_id(pool: &DbPool, id: i64) -> Result<Option<Self>, sqlx::Error> {
        sqlx::query_as::<_, LendingRecord>("SELECT * FROM lending_records WHERE id = ?")
            .bind(id)
            .fetch_optional(pool)
            .await
    }

    /// Find active lending record for a user and book
    pub async fn find_active_by_user_and_book(
        pool: &DbPool,
        user_id: i64,
        book_id: i64,
    ) -> Result<Option<Self>, sqlx::Error> {
        sqlx::query_as::<_, LendingRecord>(
            "SELECT * FROM lending_records WHERE user_id = ? AND book_id = ? AND status = 'active'"
        )
        .bind(user_id)
        .bind(book_id)
        .fetch_optional(pool)
        .await
    }

    /// Get all active lending records for a user
    pub async fn find_active_by_user(pool: &DbPool, user_id: i64) -> Result<Vec<LendingRecordWithDetails>, sqlx::Error> {
        let rows = sqlx::query_as::<_, LendingWithDetailsRow>(
            r#"
            SELECT 
                lr.id, lr.user_id, u.username, lr.book_id, 
                b.title as book_title, b.author as book_author,
                lr.borrowed_at, lr.due_date, lr.returned_at, lr.status
            FROM lending_records lr
            JOIN users u ON lr.user_id = u.id
            JOIN books b ON lr.book_id = b.id
            WHERE lr.user_id = ? AND lr.status = 'active'
            ORDER BY lr.due_date ASC
            "#
        )
        .bind(user_id)
        .fetch_all(pool)
        .await?;

        Ok(rows.into_iter().map(Self::add_overdue_info).collect())
    }

    /// Get lending history for a user
    pub async fn find_history_by_user(pool: &DbPool, user_id: i64) -> Result<Vec<LendingRecordWithDetails>, sqlx::Error> {
        let rows = sqlx::query_as::<_, LendingWithDetailsRow>(
            r#"
            SELECT 
                lr.id, lr.user_id, u.username, lr.book_id, 
                b.title as book_title, b.author as book_author,
                lr.borrowed_at, lr.due_date, lr.returned_at, lr.status
            FROM lending_records lr
            JOIN users u ON lr.user_id = u.id
            JOIN books b ON lr.book_id = b.id
            WHERE lr.user_id = ?
            ORDER BY lr.borrowed_at DESC
            "#
        )
        .bind(user_id)
        .fetch_all(pool)
        .await?;

        Ok(rows.into_iter().map(Self::add_overdue_info).collect())
    }

    /// Get all active lending records (admin)
    pub async fn find_all_active(pool: &DbPool) -> Result<Vec<LendingRecordWithDetails>, sqlx::Error> {
        let rows = sqlx::query_as::<_, LendingWithDetailsRow>(
            r#"
            SELECT 
                lr.id, lr.user_id, u.username, lr.book_id, 
                b.title as book_title, b.author as book_author,
                lr.borrowed_at, lr.due_date, lr.returned_at, lr.status
            FROM lending_records lr
            JOIN users u ON lr.user_id = u.id
            JOIN books b ON lr.book_id = b.id
            WHERE lr.status = 'active'
            ORDER BY lr.due_date ASC
            "#
        )
        .fetch_all(pool)
        .await?;

        Ok(rows.into_iter().map(Self::add_overdue_info).collect())
    }

    /// Get all overdue lending records (admin)
    pub async fn find_all_overdue(pool: &DbPool) -> Result<Vec<LendingRecordWithDetails>, sqlx::Error> {
        let now = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
        
        let rows = sqlx::query_as::<_, LendingWithDetailsRow>(
            r#"
            SELECT 
                lr.id, lr.user_id, u.username, lr.book_id, 
                b.title as book_title, b.author as book_author,
                lr.borrowed_at, lr.due_date, lr.returned_at, lr.status
            FROM lending_records lr
            JOIN users u ON lr.user_id = u.id
            JOIN books b ON lr.book_id = b.id
            WHERE lr.status = 'active' AND lr.due_date < ?
            ORDER BY lr.due_date ASC
            "#
        )
        .bind(now)
        .fetch_all(pool)
        .await?;

        Ok(rows.into_iter().map(Self::add_overdue_info).collect())
    }

    /// Return a book
    pub async fn return_book(pool: &DbPool, id: i64) -> Result<bool, sqlx::Error> {
        let returned_at = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
        
        let result = sqlx::query(
            "UPDATE lending_records SET returned_at = ?, status = 'returned' WHERE id = ? AND status = 'active'"
        )
        .bind(&returned_at)
        .bind(id)
        .execute(pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    /// Mark overdue records
    pub async fn update_overdue_status(pool: &DbPool) -> Result<u64, sqlx::Error> {
        let now = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
        
        let result = sqlx::query(
            "UPDATE lending_records SET status = 'overdue' WHERE status = 'active' AND due_date < ?"
        )
        .bind(now)
        .execute(pool)
        .await?;

        Ok(result.rows_affected())
    }

    /// Helper to add overdue information
    fn add_overdue_info(row: LendingWithDetailsRow) -> LendingRecordWithDetails {
        let now = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let is_overdue = row.status == "active" && row.due_date < now;
        
        // Calculate days overdue (simplified)
        let days_overdue = if is_overdue {
            // Parse dates and calculate difference (simplified - just indicates overdue)
            1
        } else {
            0
        };

        LendingRecordWithDetails {
            id: row.id,
            user_id: row.user_id,
            username: row.username,
            book_id: row.book_id,
            book_title: row.book_title,
            book_author: row.book_author,
            borrowed_at: row.borrowed_at,
            due_date: row.due_date,
            returned_at: row.returned_at,
            status: if is_overdue { "overdue".to_string() } else { row.status },
            is_overdue,
            days_overdue,
        }
    }
}
