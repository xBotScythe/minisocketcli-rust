use sha2::{Sha256, Digest};
use serde::{Serialize, Deserialize};

// serialize/deserialize allows serde_json  to convert user struct to json
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct User {
    pub username: String,
    pass_hash: String,
    pub permission_level: u8,  // 0 = none, 1 = read, 2 = write, 3 = execute, 4 = sudo
}

impl User {
    pub fn new(username: String, password: String) -> User {
        let pass_hash = hash_password(password);
        User {
            username,
            pass_hash,
            permission_level: 1,  // default: read only
        }
    }

    pub fn delete(&mut self) {
        self.username.clear();
        self.pass_hash.clear();
        self.permission_level = 0;
    }

    pub fn can(&self, permission: &str) -> bool {
        match permission {
            "read" => self.permission_level >= 1,
            "write" => self.permission_level >= 2,
            "execute" => self.permission_level >= 3,
            "sudo" => self.permission_level >= 4,
            _ => false,
        }
    }

    pub fn verify_password(&self, password: String) -> bool {
        let pass_hash = hash_password(password);
        self.pass_hash == pass_hash
    }

    pub fn set_permission_level(&mut self, level: u8) {
        self.permission_level = level.min(4);  // cap at 4
    }

    pub fn from_permission_level(username: String, permission_level: u8) -> User {
        User {
            username,
            pass_hash: String::new(),
            permission_level,
        }
    }
}

fn hash_password(password: String) -> String {
    let mut hasher = Sha256::new();
    hasher.update(password.as_bytes());
    let result = hasher.finalize();
    return result.iter().map(|b| format!("{:02x}", b)).collect::<String>()
}
