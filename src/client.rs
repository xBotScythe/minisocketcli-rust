use std::io;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use crate::commands::Command;
use crate::user::User;


pub async fn main() -> io::Result<()> { // returns Result<T, io::Error>. the ? operator sends errors to the caller.
    let mut stream = TcpStream::connect("127.0.0.1:6967").await?;
    let (reader, mut writer) = stream.into_split(); // defines reader and writer via into_split return type
    let mut reader = BufReader::new(reader); // read_line needs a buffered reader, OwnedReadHalf alone isn't one
    let mut stdin = BufReader::new(tokio::io::stdin());

    // login handshake happens synchronously before reader is handed to task
    // prevents race for lines
    let mut line = String::new();
    reader.read_line(&mut line).await?; // login prompt, confirms server is there

    // handle username 
    print!("Username:");
    let mut username = String::new();
    stdin.read_line(&mut username).await?;
    let username = username.trim().to_string(); // switches string to immutable

    // handle password, eventually setup key auth!!! 
    print!("Password:");
    let mut password = String::new();
    stdin.read_line(&mut password).await?;
    let password = password.trim().to_string();

    writer.write_all(format!("{}:{}\n", username, password).as_bytes()).await?;
    line.clear();
    reader.read_line(&mut line).await?;
    let response = line.trim();

    // creates local user instance
    let local_user = match response.strip_prefix("Login successful:") {
        Some(level_str) => {
            let level: u8 = level_str.trim().parse().unwrap_or(0);
            println!("Login successful.");
            User::from_permission_level(username, level)
        }
        None => {
            println!("Login failed.");
            return Ok(());
        }
    };
    // listen to server
    // reader is only moved into task now that handshake is done
    tokio::spawn(async move {
        let mut buffer = String::new();
        loop {
            buffer.clear();
            match reader.read_line(&mut buffer).await {
                Ok(0) => break, // connection closed
                Ok(_) => println!("Server: {}", buffer.trim()),
                Err(e) => eprintln!("Error: {}", e),
            }
        }
    });

    // channel hands raw command lines from stdin to task that owns writer half of socket
    let (tx, mut rx) = tokio::sync::mpsc::channel::<String>(100);
    tokio::spawn(async move {
        while let Some(command_line) = rx.recv().await {
            if writer.write_all(format!("{}\n", command_line).as_bytes()).await.is_err() {
                break;
            }
        }
    });

    // foreground: reads stdin, validates, sends raw line to server
    let mut input = String::new();
    loop {
        input.clear();
        if stdin.read_line(&mut input).await? == 0 {
            break; //stdin closed
        }

        let trimmed = input.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed == "quit" {
            break;
        }

        let command = Command::parse(trimmed, &local_user);
        if !command.validate() {
            continue; // validate() already printed why
        }

        if tx.send(trimmed.to_string()).await.is_err() {
            break; // socket must be closed
        }
    }
    return Ok(())
}

