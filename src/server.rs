use std::sync::Arc;
use std::collections::HashMap;
use tokio::sync::Mutex;
use tokio::net::{TcpListener, TcpStream};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use crate::user::User;
use crate::commands::Command;

async fn handle_stream(mut stream: TcpStream, users: Arc<Mutex<HashMap<String, User>>>) {
    let mut stream = BufReader::new(stream);
    
    if stream.write_all(b"Login\n").await.is_err() {
        return;
    }
    let mut line = String::new();
    if stream.read_line(&mut line).await.is_err() {
        return;
    }
    // handle login through handle_login
    let username = match handle_login(&mut stream, &line, &users).await {
        Some(username) => username,
        None => return, // handle_login already replied
    };

    // connection stays open after login
    // every further line is a command
    loop { // loop blocks allow for better async compatibility and granular control... i think? either way it works better
        line.clear();
        match stream.read_line(&mut line).await {
            Ok(0) => break, // client disconnected
            Ok(_) => handle_command(&mut stream, &line, &username, &users).await,
            Err(e) => {
                eprintln!("Error reading from client: {}", e);
                break;
            }
        }
    }
}

async fn handle_login(stream: &mut BufReader<TcpStream>, credentials: &str,
    users: &Arc<Mutex<HashMap<String, User>>>,) -> Option<String> { // holy layered data my head hurts
    let parts: Vec<&str> = credentials.trim().split(":").collect();
    if parts.len() != 2 {
        stream.write_all(b"Invalid format\n").await.ok();
        return None;
    }

    let (username, password) = (parts[0], parts[1]);
    let user_store = users.lock().await;

    if let Some(user) = user_store.get(username) {
        if user.verify_password(password.to_string()) {
            // permission level passed along so the client can build local User stand-in
            let reply = format!("Login successful:{}\n", user.permission_level);
            stream.write_all(reply.as_bytes()).await.ok();
            return Some(username.to_string());
        }
    }

    stream.write_all(b"Login failed\n").await.ok();
    return None;
}

async fn handle_command(stream: &mut BufReader<TcpStream>, raw: &str, username: &str, users: &Arc<Mutex<HashMap<String, User>>>) {
    let user_store = users.lock().await;
    let user = match user_store.get(username) {
        Some(u) => u,
        None => {
            stream.write_all(b"Session invalid, user no longer exists\n").await.ok();
            return;
        }
    };

    let command = Command::parse(raw, user);

    if !command.validate() {
        stream.write_all(b"Permission denied\n").await.ok();
        return;
    }

    let reply = format!("OK: {}\n", command.action);
    stream.write_all(reply.as_bytes()).await.ok();
}

pub async fn main(users: Arc<Mutex<HashMap<String, User>>>) -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:6967").await?;
    println!("Server listening on port 6967");
    loop { // explicit loop block for more control and async compatibility
        match listener.accept().await {
            Ok((stream, _)) => {
                // clone arc so each task gets its own reference
                let users = users.clone();
                tokio::spawn(async move {
                    handle_stream(stream, users).await;
                });
            }
            Err(e) => eprintln!("Error: {}", e),
        }    
    }
}