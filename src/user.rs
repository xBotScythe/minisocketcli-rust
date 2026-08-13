use std::io::{self, Write};
use sha2::{Sha256, Digest};

struct User {
    username: String,
    pass_hash: String,
}

fn create_user(username: String, password: String) -> User {
    let pass_hash = hash_password(password);
    User { username, pass_hash }
}

fn hash_password(password: String) -> String {
    let mut hasher = Sha256::new();
    hasher.update(password.as_bytes());
    let result = hasher.finalize();
    format!("{:x}", result) // convert the hash to a hexadecimal string
}

fn delete_user(user: &mut User) {
    user.username.clear();
    user.pass_hash.clear();
}

fn check_permissions(user: &User, required_permission: &str) -> bool {
    // placeholder to implement!
}