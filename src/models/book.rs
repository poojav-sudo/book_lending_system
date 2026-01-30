//! Book Model
//! Handles book data and database operations

use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use crate::db::DbPool;

/// Book model representing a row in the books table
#[derive(Debug, Clone, FromRow, Serialize)]
pub struct Book {
    pub id: i64,
    pub title: String,
    pub author: String,
    pub isbn: String,
    pub publication_year: Option<i64>,
    pub genre: Option<String>,
    pub total_copies: i64,
    pub available_copies: i64,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

/// Request to create a new book
#[derive(Debug, Deserialize)]
pub struct CreateBookRequest {
    pub title: String,
    pub author: String,
    pub isbn: String,
    pub publication_year: Option<i64>,
    pub genre: Option<String>,
    pub total_copies: Option<i64>,
}

/// Request to update a book
#[derive(Debug, Deserialize)]
pub struct UpdateBookRequest {
    pub title: Option<String>,
    pub author: Option<String>,
    pub isbn: Option<String>,
    pub publication_year: Option<i64>,
    pub genre: Option<String>,
    pub total_copies: Option<i64>,
    pub available_copies: Option<i64>,
}

impl Book {
    /// Create a new book in the database
    pub async fn create(pool: &DbPool, req: &CreateBookRequest) -> Result<Self, sqlx::Error> {
        let total_copies = req.total_copies.unwrap_or(1);
        
        let result = sqlx::query(
            r#"
            INSERT INTO books (title, author, isbn, publication_year, genre, total_copies, available_copies)
            VALUES (?, ?, ?, ?, ?, ?, ?)
            "#
        )
        .bind(&req.title)
        .bind(&req.author)
        .bind(&req.isbn)
        .bind(req.publication_year)
        .bind(&req.genre)
        .bind(total_copies)
        .bind(total_copies) // available = total for new books
        .execute(pool)
        .await?;

        let id = result.last_insert_rowid();
        Self::find_by_id(pool, id).await?.ok_or(sqlx::Error::RowNotFound)
    }

    /// Find a book by ID
    pub async fn find_by_id(pool: &DbPool, id: i64) -> Result<Option<Self>, sqlx::Error> {
        sqlx::query_as::<_, Book>("SELECT * FROM books WHERE id = ?")
            .bind(id)
            .fetch_optional(pool)
            .await
    }

    /// Find a book by ISBN
    pub async fn find_by_isbn(pool: &DbPool, isbn: &str) -> Result<Option<Self>, sqlx::Error> {
        sqlx::query_as::<_, Book>("SELECT * FROM books WHERE isbn = ?")
            .bind(isbn)
            .fetch_optional(pool)
            .await
    }

    /// Get all books
    pub async fn find_all(pool: &DbPool) -> Result<Vec<Self>, sqlx::Error> {
        sqlx::query_as::<_, Book>("SELECT * FROM books ORDER BY title ASC")
            .fetch_all(pool)
            .await
    }

    /// Get available books only
    pub async fn find_available(pool: &DbPool) -> Result<Vec<Self>, sqlx::Error> {
        sqlx::query_as::<_, Book>("SELECT * FROM books WHERE available_copies > 0 ORDER BY title ASC")
            .fetch_all(pool)
            .await
    }

    /// Search books by title or author
    pub async fn search(pool: &DbPool, query: &str) -> Result<Vec<Self>, sqlx::Error> {
        let search_pattern = format!("%{}%", query);
        sqlx::query_as::<_, Book>(
            "SELECT * FROM books WHERE title LIKE ? OR author LIKE ? OR genre LIKE ? ORDER BY title ASC"
        )
        .bind(&search_pattern)
        .bind(&search_pattern)
        .bind(&search_pattern)
        .fetch_all(pool)
        .await
    }

    /// Filter books by genre
    pub async fn find_by_genre(pool: &DbPool, genre: &str) -> Result<Vec<Self>, sqlx::Error> {
        sqlx::query_as::<_, Book>("SELECT * FROM books WHERE genre = ? ORDER BY title ASC")
            .bind(genre)
            .fetch_all(pool)
            .await
    }

    /// Update a book
    pub async fn update(pool: &DbPool, id: i64, req: &UpdateBookRequest) -> Result<Option<Self>, sqlx::Error> {
        // Get current book
        let current = match Self::find_by_id(pool, id).await? {
            Some(book) => book,
            None => return Ok(None),
        };

        let title = req.title.as_ref().unwrap_or(&current.title);
        let author = req.author.as_ref().unwrap_or(&current.author);
        let isbn = req.isbn.as_ref().unwrap_or(&current.isbn);
        let publication_year = req.publication_year.or(current.publication_year);
        let genre = req.genre.clone().or(current.genre);
        let total_copies = req.total_copies.unwrap_or(current.total_copies);
        let available_copies = req.available_copies.unwrap_or(current.available_copies);

        // Update status based on availability
        let status = if available_copies > 0 { "available" } else { "unavailable" };

        sqlx::query(
            r#"
            UPDATE books 
            SET title = ?, author = ?, isbn = ?, publication_year = ?, genre = ?,
                total_copies = ?, available_copies = ?, status = ?, updated_at = CURRENT_TIMESTAMP
            WHERE id = ?
            "#
        )
        .bind(title)
        .bind(author)
        .bind(isbn)
        .bind(publication_year)
        .bind(genre)
        .bind(total_copies)
        .bind(available_copies)
        .bind(status)
        .bind(id)
        .execute(pool)
        .await?;

        Self::find_by_id(pool, id).await
    }

    /// Delete a book
    pub async fn delete(pool: &DbPool, id: i64) -> Result<bool, sqlx::Error> {
        let result = sqlx::query("DELETE FROM books WHERE id = ?")
            .bind(id)
            .execute(pool)
            .await?;
        
        Ok(result.rows_affected() > 0)
    }

    /// Decrement available copies when borrowed
    pub async fn decrement_available(pool: &DbPool, id: i64) -> Result<bool, sqlx::Error> {
        let result = sqlx::query(
            r#"
            UPDATE books 
            SET available_copies = available_copies - 1,
                status = CASE WHEN available_copies - 1 <= 0 THEN 'unavailable' ELSE status END,
                updated_at = CURRENT_TIMESTAMP
            WHERE id = ? AND available_copies > 0
            "#
        )
        .bind(id)
        .execute(pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    /// Increment available copies when returned
    pub async fn increment_available(pool: &DbPool, id: i64) -> Result<bool, sqlx::Error> {
        let result = sqlx::query(
            r#"
            UPDATE books 
            SET available_copies = available_copies + 1,
                status = 'available',
                updated_at = CURRENT_TIMESTAMP
            WHERE id = ?
            "#
        )
        .bind(id)
        .execute(pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    /// Check if book is available for borrowing
    pub fn is_available(&self) -> bool {
        self.available_copies > 0
    }
}
