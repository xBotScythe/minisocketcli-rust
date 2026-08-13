use std::io::{self, Write};
use sha2::{Sha256, Digest};
use src::permissions::UserPermissions;

struct User {
    username: String,
    pass_hash: String,
    sudo_capable: bool,
}

fn create_user(username: String, password: String) -> User {
    let pass_hash = hash_password(password);
    User {
        username,
        pass_hash,
        sudo_capable: false,
    }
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

fn check_sudo_permission(user: &User, required_permission: &str) -> bool {
    // placeholder code: sudo will elevate user privileges, so sudo privileges can be checked
    // sudo users will have a special boolean field in their User struct, which can be checked against 
    // the required permission.
    match required_permission {
        "sudo_capable" => user.sudo_capable, // if user has sudo privileges, return true
        _ => false, // otherwise return false
    }
}

fn check_if_command_run_with_sudo(user: &User, command: &str) -> bool {
    // placeholder: 
    // check if the command is being run with sudo privileges
    // this can be done by checking if the user has sudo privileges and if the command is being run with sudo
}