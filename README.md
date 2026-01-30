# 📚 Library Book Lending System

A full-stack Library Management System built with **Rust** for the backend (raw HTTP handling, no frameworks) and **Vanilla JS/CSS** for the frontend.

## 🚀 Features

- **User Management**: Authentication (Register/Login) with Role-Based Access Control (Admin and Lender).
- **Book Management (Admin)**: Full CRUD operations for library books including ISBN, genre, and quantity tracking.
- **Lending System**:
    - Browse and search for available books.
    - Check out books (automatic availability tracking).
    - Return books.
    - Automatic due date calculation (14 days).
    - Overdue status tracking.
- **Admin Dashboard**: System-wide statistics, user list, and overdue book management.
- **Security**: Password hashing (bcrypt) and session-based authentication.

## 🛠️ Technology Stack

- **Backend**: Rust
    - `sqlx`: Database access
    - `tokio`: Async runtime
    - `chrono`: Date and time handling
    - `serde`: Serialization/Deserialization
    - `bcrypt`: Password security
- **Database**: SQLite
- **Frontend**: Plain HTML, Vanilla JavaScript, and Custom CSS.

## 📋 Setup Instructions

### Prerequisites
- [Rust](https://www.rust-lang.org/tools/install) (latest stable version)
- SQLite (optional, for viewing the DB directly)

### Installation & Running

1. **Clone the repository**:
   ```bash
   git clone <repository-url>
   cd book_lending_system
   ```

2. **Database Setup**:
   The application automatically initializes the SQLite database (`library.db`) and runs migrations on first start.
   A default admin account is created:
   - **Username**: `admin`
   - **Password**: `admin123`

3. **Run the application**:
   ```bash
   cargo run
   ```

4. **Access the interface**:
   Open your browser and navigate to:
   [http://127.0.0.1:8080](http://127.0.0.1:8080)

## 📖 API Documentation
For detailed API endpoint information, please refer to [API.md](./API.md).

## 📝 License
This project was developed for the Book Lending System Internship Screening.
