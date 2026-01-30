fn main() {
    let hash = "$2b$12$LQv3c1yqBWVHxkd0LHAkCOYz6TtxMQJqhN8/X4.SUP0Vy6VqJAMNe";
    let password = "admin123";
    let ok = bcrypt::verify(password, hash).unwrap_or(false);
    println!("Hash valid for 'admin123': {}", ok);
}
