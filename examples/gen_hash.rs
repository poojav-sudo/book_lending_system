fn main() {
    print!("{}", bcrypt::hash("admin123", 12).unwrap());
}
