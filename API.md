# 📄 API Documentation - Library System

The system provides a RESTful API for all library operations. All request and response bodies are in JSON format.

## 🔐 Authentication

### Register User
`POST /api/auth/register`
- **Body**:
  ```json
  {
    "username": "johndoe",
    "email": "john@example.com",
    "password": "strongpassword",
    "role": "lender"
  }
  ```

### Login
`POST /api/auth/login`
- **Body**:
  ```json
  {
    "username": "johndoe",
    "password": "strongpassword"
  }
  ```
- **Response**: Returns a Bearer token in the `data.token` field.

### Logout
`POST /api/auth/logout`

---

## 📚 Book Management

### List All Books
`GET /api/books`

### Get Book Details
`GET /api/books/:id`

### Search Books
`GET /api/books/search?q=keyword`

### Create Book (Admin Only)
`POST /api/books`
- **Body**:
  ```json
  {
    "title": "Rust in Action",
    "author": "Tim McNamara",
    "isbn": "9781617294556",
    "publication_year": 2021,
    "genre": "Programming",
    "total_copies": 5
  }
  ```

### Update Book (Admin Only)
`PUT /api/books/:id`

### Delete Book (Admin Only)
`DELETE /api/books/:id`

---

## 📖 Lending Operations

### Borrow Book
`POST /api/lending/borrow`
- **Body**: `{"book_id": 123}`

### Return Book
`POST /api/lending/return`
- **Body**: `{"lending_id": 456}`

### My Borrowed Books
`GET /api/lending/my-books`

---

## 🛡️ Admin Operations

### Dashboard Stats
`GET /api/admin/stats`

### List All Users
`GET /api/admin/users`

### List All Lendings
`GET /api/admin/lending`

### List Overdue Books
`GET /api/admin/overdue`

### Notify Overdue (Mock)
`POST /api/admin/notify-overdue`
