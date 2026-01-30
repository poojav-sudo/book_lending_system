import requests
import time
import sys
import json

BASE_URL = "http://127.0.0.1:8080/api"

def print_result(name, success, data=None):
    if success:
        print(f"✅ {name}: Success")
        if data:
            print(f"   Response: {json.dumps(data, indent=2)}")
    else:
        print(f"❌ {name}: Failed")
        if data:
            print(f"   Error: {data}")
        sys.exit(1)

def main():
    print("🚀 Starting API Verification...")
    
    # Wait for server to be ready
    print("Waiting for server...")
    time.sleep(2)

    # 1. Admin Login (default admin created by migration)
    # Admin: admin / admin123
    print("\n--- Testing Authentication ---")
    
    try:
        resp = requests.post(f"{BASE_URL}/auth/login", json={
            "identifier": "admin",
            "password": "admin123"
        })
        if resp.status_code == 200:
            admin_data = resp.json()['data']
            admin_token = admin_data['token']
            print_result("Admin Login", True, admin_data['user']['username'])
        else:
            print_result("Admin Login", False, resp.text)
    except Exception as e:
        print_result("Connection Error", False, str(e))

    admin_headers = {"Authorization": f"Bearer {admin_token}"}

    # 2. Check Admin Stats
    print("\n--- Testing Admin Features ---")
    resp = requests.get(f"{BASE_URL}/admin/stats", headers=admin_headers)
    if resp.status_code == 200:
        print_result("Get Admin Stats", True, resp.json()['data'])
    else:
        print_result("Get Admin Stats", False, resp.text)

    # 3. Create a New Book
    print("\n--- Testing Book Management ---")
    new_book = {
        "title": "The Rust Verification",
        "author": "Antigravity",
        "isbn": f"978-TEST-{int(time.time())}",
        "publication_year": 2024,
        "genre": "Testing",
        "total_copies": 5
    }
    
    resp = requests.post(f"{BASE_URL}/books", json=new_book, headers=admin_headers)
    if resp.status_code == 200:
        book_data = resp.json()['data']
        book_id = book_data['id']
        print_result("Create Book", True, book_data)
    else:
        print_result("Create Book", False, resp.text)

    # 4. Register a Normal User
    print("\n--- Testing User Flow ---")
    user_cred = {
        "username": f"testuser_{int(time.time())}",
        "email": f"test_{int(time.time())}@example.com",
        "password": "password123"
    }
    
    resp = requests.post(f"{BASE_URL}/auth/register", json=user_cred)
    if resp.status_code == 200:
        user_data = resp.json()['data']
        # Login
        resp = requests.post(f"{BASE_URL}/auth/login", json={
            "identifier": user_cred['username'],
            "password": user_cred['password']
        })
        user_token = resp.json()['data']['token']
        print_result("Register & Login User", True, user_cred['username'])
    else:
        print_result("Register User", False, resp.text)

    user_headers = {"Authorization": f"Bearer {user_token}"}

    # 5. Borrow the Book
    print("\n--- Testing Lending ---")
    resp = requests.post(f"{BASE_URL}/lending/borrow", json={"book_id": book_id}, headers=user_headers)
    if resp.status_code == 200:
        lending_data = resp.json()['data']
        lending_id = lending_data['lending_id']
        print_result("Borrow Book", True, lending_data)
    else:
        print_result("Borrow Book", False, resp.text)

    # 6. Check My Books
    resp = requests.get(f"{BASE_URL}/lending/my-books", headers=user_headers)
    if resp.status_code == 200:
        my_books = resp.json()['data']
        found = any(b['book_id'] == book_id for b in my_books)
        print_result("Check My Books", found, my_books)
    else:
        print_result("Check My Books", False, resp.text)

    # 7. Return the Book
    resp = requests.post(f"{BASE_URL}/lending/return", json={"lending_id": lending_id}, headers=user_headers)
    if resp.status_code == 200:
        print_result("Return Book", True)
    else:
        print_result("Return Book", False, resp.text)

    # 8. Check History
    resp = requests.get(f"{BASE_URL}/lending/history", headers=user_headers)
    if resp.status_code == 200:
        history = resp.json()['data']
        print_result("Check History", True, f"Found {len(history)} records")
    else:
        print_result("Check History", False, resp.text)

    print("\n✨ All verifications passed!")

if __name__ == "__main__":
    main()
