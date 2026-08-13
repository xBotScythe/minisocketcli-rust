use std::env;
use std::sync::Arc;
use tokio::sync::Mutex;

mod user;
mod commands;
mod server;
mod client;
mod store;

#[tokio::main]
pub async fn main() {
    // vector of command line arguments
    let args: Vec<String> = env::args().collect();

    // Load users from disk before starting server
    let users = match store::load_users().await {
        Ok(u) => u,
        Err(e) => {
            eprintln!("Failed to load users: {}", e);
            std::process::exit(1);
        }
    };

    // Arc<Mutex<...>> allows multiple async tasks to share HashMap safely
    // Arc = atomic reference count (multiple owners)
    // Mutex = mutual exclusion (only one task accesses at a time)
    let users = Arc::new(Mutex::new(users));

    match args.get(1).map(|s| s.as_str()) {
        Some("server") => {
            if let Err(e) = server::main(users).await {
                eprintln!("Server error: {}", e);
            }
        }
        Some("client") => {
            if let Err(e) = client::main().await {
                eprintln!("Client error: {}", e);
            }
        }
        _ => {
            eprintln!("Usage: {} [server|client]", args[0]);
            std::process::exit(1);
        }
    }
}