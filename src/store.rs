use std::collections::HashMap;
use crate::user::User;

const USERS_FILE: &str = "users.json";

// Load users from disk. If file doesn't exist, start with empty HashMap.
// Result<HashMap, Box<Error>> means: succeed with HashMap, or fail with any error type.
pub async fn load_users() -> Result<HashMap<String, User>, Box<dyn std::error::Error>> {
    match tokio::fs::read_to_string(USERS_FILE).await {
        Ok(content) => {
            // file exists. Deserialize JSON string → HashMap<username, User>
            let users: HashMap<String, User> = serde_json::from_str(&content)?;
            println!("Loaded {} users from disk", users.len());
            Ok(users)
        }
        Err(_) => {
            // file doesn't exist. starts fresh with empty map.
            println!("No users file found. Starting with empty user database.");
            Ok(HashMap::new())
        }
    }
}

// saves all users to disk as json
// overwrites entire file atomically, might change over time?
pub async fn save_users(users: &HashMap<String, User>) -> Result<(), Box<dyn std::error::Error>> {
    let json = serde_json::to_string_pretty(&users)?;
    tokio::fs::write(USERS_FILE, json).await?;
    println!("Saved {} users to disk", users.len());
    Ok(())
}

// add or update a user. returns Ok if successful.
pub async fn add_user(
    users: &mut HashMap<String, User>,
    user: User,
) -> Result<(), Box<dyn std::error::Error>> {
    if users.contains_key(&user.username) {
        return Err("User already exists".into());
    }
    users.insert(user.username.clone(), user);
    save_users(users).await?;
    Ok(())
}

// remove a user by username
// sudo required
pub async fn remove_user(
    users: &mut HashMap<String, User>,
    username: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    if users.remove(username).is_none() {
        return Err("User not found".into());
    }
    save_users(users).await?;
    Ok(())
}

// get a users permission level for auditing/logging
pub fn get_user<'a>(users: &'a HashMap<String, User>, username: &str) -> Option<&'a User> {
    users.get(username)
}
