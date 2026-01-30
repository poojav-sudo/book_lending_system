/**
 * Library Book Lending System - Core JS
 */

const API_BASE = '/api';

// Helper for API calls
async function fetchApi(endpoint, options = {}) {
    const token = localStorage.getItem('token');
    const headers = {
        'Content-Type': 'application/json',
        ...(token ? { 'Authorization': `Bearer ${token}` } : {}),
        ...(options.headers || {})
    };

    try {
        const response = await fetch(`${API_BASE}${endpoint}`, { ...options, headers });
        const data = await response.json();

        if (!response.ok) {
            if (response.status === 401 && !window.location.pathname.endsWith('index.html') && window.location.pathname !== '/') {
                logout();
            }
            throw new Error(data.message || data.error || 'Request failed');
        }

        return data;
    } catch (err) {
        console.error(`API Error (${endpoint}):`, err);
        throw err;
    }
}

// Authentication
if (document.getElementById('auth-login')) {
    document.getElementById('auth-login').onsubmit = async (e) => {
        e.preventDefault();
        const username = document.getElementById('login-username').value;
        const password = document.getElementById('login-password').value;
        const errorEl = document.getElementById('login-error');

        try {
            const res = await fetchApi('/auth/login', {
                method: 'POST',
                body: JSON.stringify({ username, password })
            });

            if (res.success) {
                localStorage.setItem('token', res.data.token);
                localStorage.setItem('username', res.data.user.username);
                localStorage.setItem('role', res.data.user.role);
                window.location.href = res.data.user.role === 'admin' ? '/static/admin.html' : '/static/lender.html';
            }
        } catch (err) {
            errorEl.textContent = err.message;
            errorEl.classList.remove('hidden');
        }
    };
}

if (document.getElementById('auth-register')) {
    document.getElementById('auth-register').onsubmit = async (e) => {
        e.preventDefault();
        const username = document.getElementById('reg-username').value;
        const email = document.getElementById('reg-email').value;
        const password = document.getElementById('reg-password').value;
        const role = document.getElementById('reg-role').value;
        const errorEl = document.getElementById('register-error');

        try {
            const res = await fetchApi('/auth/register', {
                method: 'POST',
                body: JSON.stringify({ username, email, password, role })
            });

            if (res.success) {
                alert('Registration successful! Please login.');
                document.getElementById('show-login').click();
            }
        } catch (err) {
            errorEl.textContent = err.message;
            errorEl.classList.remove('hidden');
        }
    };
}

function logout() {
    localStorage.clear();
    window.location.href = '/';
}

if (document.getElementById('logout-btn')) {
    document.getElementById('logout-btn').onclick = logout;
}

// ==================== Lender Dashboard Functions ====================

async function loadMyBooks() {
    const container = document.getElementById('my-books-list');
    if (!container) return;

    try {
        const res = await fetchApi('/lending/my-books');
        if (res.success && res.data.length > 0) {
            container.innerHTML = res.data.map(item => `
                <div class="book-card">
                    <div class="book-info">
                        <h3>${item.book_title}</h3>
                        <p class="book-meta">By ${item.book_author} | Due: ${item.due_date}</p>
                        <span class="badge ${item.is_overdue ? 'badge-overdue' : 'badge-active'}">
                            ${item.is_overdue ? 'OVERDUE' : 'Active Borrow'}
                        </span>
                    </div>
                    <div class="action-btns">
                        <button onclick="returnBook(${item.id})" class="secondary">Return Book</button>
                    </div>
                </div>
            `).join('');
        } else {
            container.innerHTML = '<p class="text-light">You have no books currently borrowed.</p>';
        }
    } catch (err) {
        container.innerHTML = `<p class="alert alert-error">Error loading active books: ${err.message}</p>`;
    }
}

async function loadAvailableBooks(query = '') {
    const container = document.getElementById('available-books-list');
    if (!container) return;

    try {
        const endpoint = query ? `/books/search?q=${encodeURIComponent(query)}` : '/books/available';
        const res = await fetchApi(endpoint);

        if (res.success && res.data.length > 0) {
            container.innerHTML = res.data.map(book => `
                <div class="book-card">
                    <div class="book-info">
                        <h3>${book.title}</h3>
                        <p class="book-meta">By ${book.author} | Genre: ${book.genre || 'N/A'}</p>
                        <p class="book-meta">ISBN: ${book.isbn} | Available: ${book.available_copies}/${book.total_copies}</p>
                    </div>
                    <div class="action-btns">
                        <button onclick="borrowBook(${book.id})" ${book.available_copies <= 0 ? 'disabled' : ''}>
                            ${book.available_copies > 0 ? 'Borrow' : 'Unavailable'}
                        </button>
                    </div>
                </div>
            `).join('');
        } else {
            container.innerHTML = '<p class="text-light">No books found matching your criteria.</p>';
        }
    } catch (err) {
        container.innerHTML = `<p class="alert alert-error">Error loading books: ${err.message}</p>`;
    }
}

async function borrowBook(bookId) {
    try {
        const res = await fetchApi('/lending/borrow', {
            method: 'POST',
            body: JSON.stringify({ book_id: bookId })
        });
        if (res.success) {
            alert('Book borrowed successfully!');
            loadMyBooks();
            loadAvailableBooks();
        }
    } catch (err) {
        alert(err.message);
    }
}

async function returnBook(lendingId) {
    try {
        const res = await fetchApi('/lending/return', {
            method: 'POST',
            body: JSON.stringify({ lending_id: lendingId })
        });
        if (res.success) {
            alert('Book returned successfully!');
            loadMyBooks();
            loadAvailableBooks();
        }
    } catch (err) {
        alert(err.message);
    }
}

// ==================== Admin Dashboard Functions ====================

async function loadAdminStats() {
    if (!document.getElementById('stat-total-books')) return;
    try {
        const res = await fetchApi('/admin/stats');
        if (res.success) {
            document.getElementById('stat-total-books').textContent = res.data.total_books;
            document.getElementById('stat-active-lendings').textContent = res.data.active_lendings;
            document.getElementById('stat-overdue').textContent = res.data.overdue_count;
            document.getElementById('stat-total-users').textContent = res.data.total_users;
        }
    } catch (err) { console.error(err); }
}

async function loadAdminBooks() {
    const container = document.getElementById('books-table-container');
    if (!container) return;

    try {
        const res = await fetchApi('/books');
        if (res.success) {
            container.innerHTML = `
                <table>
                    <thead>
                        <tr>
                            <th>Title</th>
                            <th>Author</th>
                            <th>ISBN</th>
                            <th>Copies</th>
                            <th>Status</th>
                            <th>Actions</th>
                        </tr>
                    </thead>
                    <tbody>
                        ${res.data.map(book => `
                            <tr>
                                <td>${book.title}</td>
                                <td>${book.author}</td>
                                <td>${book.isbn}</td>
                                <td>${book.available_copies}/${book.total_copies}</td>
                                <td><span class="badge ${book.status === 'available' ? 'badge-active' : 'badge-overdue'}">${book.status}</span></td>
                                <td>
                                    <button onclick="editBook(${book.id})" class="secondary" style="width: auto; padding: 0.2rem 0.5rem;">Edit</button>
                                    <button onclick="deleteBook(${book.id})" class="secondary" style="width: auto; padding: 0.2rem 0.5rem; background: var(--error);">Delete</button>
                                </td>
                            </tr>
                        `).join('')}
                    </tbody>
                </table>
            `;
        }
    } catch (err) { container.innerHTML = `<p class="alert alert-error">${err.message}</p>`; }
}

async function loadAdminUsers() {
    const container = document.getElementById('users-table-container');
    if (!container) return;

    try {
        const res = await fetchApi('/admin/users');
        if (res.success) {
            container.innerHTML = `
                <table>
                    <thead>
                        <tr>
                            <th>Username</th>
                            <th>Email</th>
                            <th>Role</th>
                            <th>Joined</th>
                        </tr>
                    </thead>
                    <tbody>
                        ${res.data.map(user => `
                            <tr>
                                <td>${user.username}</td>
                                <td>${user.email}</td>
                                <td><span class="badge ${user.role === 'admin' ? 'badge-active' : 'badge-returned'}">${user.role}</span></td>
                                <td>${new Date(user.created_at).toLocaleDateString()}</td>
                            </tr>
                        `).join('')}
                    </tbody>
                </table>
            `;
        }
    } catch (err) { container.innerHTML = `<p class="alert alert-error">${err.message}</p>`; }
}

async function loadAdminLendings() {
    const container = document.getElementById('lendings-table-container');
    if (!container) return;

    try {
        const res = await fetchApi('/admin/lending');
        if (res.success) {
            container.innerHTML = `
                <table>
                    <thead>
                        <tr>
                            <th>User</th>
                            <th>Book</th>
                            <th>Borrowed</th>
                            <th>Due Date</th>
                            <th>Status</th>
                        </tr>
                    </thead>
                    <tbody>
                        ${res.data.map(l => `
                            <tr>
                                <td>${l.username}</td>
                                <td>${l.book_title}</td>
                                <td>${l.borrowed_at}</td>
                                <td>${l.due_date}</td>
                                <td><span class="badge ${l.is_overdue ? 'badge-overdue' : 'badge-active'}">${l.status}</span></td>
                            </tr>
                        `).join('')}
                    </tbody>
                </table>
            `;
        }
    } catch (err) { container.innerHTML = `<p class="alert alert-error">${err.message}</p>`; }
}

// Book Form handling
if (document.getElementById('book-form')) {
    document.getElementById('book-form').onsubmit = async (e) => {
        e.preventDefault();
        const id = document.getElementById('book-id').value;
        const bookData = {
            title: document.getElementById('book-title').value,
            author: document.getElementById('book-author').value,
            isbn: document.getElementById('book-isbn').value,
            publication_year: parseInt(document.getElementById('book-year').value) || null,
            genre: document.getElementById('book-genre').value || null,
            total_copies: parseInt(document.getElementById('book-copies').value) || 1
        };

        try {
            const method = id ? 'PUT' : 'POST';
            const endpoint = id ? `/books/${id}` : '/books';
            await fetchApi(endpoint, {
                method,
                body: JSON.stringify(bookData)
            });
            alert('Book saved successfully!');
            document.getElementById('book-modal').style.display = 'none';
            loadAdminBooks();
            loadAdminStats();
        } catch (err) { alert(err.message); }
    };
}

async function editBook(id) {
    try {
        const res = await fetchApi(`/books/${id}`);
        if (res.success) {
            const book = res.data;
            document.getElementById('modal-title').textContent = 'Edit Book';
            document.getElementById('book-id').value = book.id;
            document.getElementById('book-title').value = book.title;
            document.getElementById('book-author').value = book.author;
            document.getElementById('book-isbn').value = book.isbn;
            document.getElementById('book-year').value = book.publication_year || '';
            document.getElementById('book-genre').value = book.genre || '';
            document.getElementById('book-copies').value = book.total_copies;
            document.getElementById('book-modal').style.display = 'flex';
        }
    } catch (err) { alert(err.message); }
}

async function deleteBook(id) {
    if (!confirm('Are you sure you want to delete this book?')) return;
    try {
        await fetchApi(`/books/${id}`, { method: 'DELETE' });
        loadAdminBooks();
        loadAdminStats();
    } catch (err) { alert(err.message); }
}

if (document.getElementById('notify-all-btn')) {
    document.getElementById('notify-all-btn').onclick = async () => {
        try {
            const res = await fetchApi('/admin/notify-overdue', { method: 'POST' });
            alert(res.message || 'Notifications generated successfully!');
        } catch (err) { alert(err.message); }
    };
}
