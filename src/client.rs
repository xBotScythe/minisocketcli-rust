use std::net::{TcpStream};
use std::io::{self, Write};

fn main() -> io::Result<()> { // returns Result<T, io::Error>. the ? operator sends errors to the caller.
    let mut stream = TcpStream::connect("127.0.0.1:6967")?;
    let mut quit = false;
    // take input into stdin 
    while let Ok(_) = io::stdin().read_line(&mut String::new()) && !quit {
        // check if input is "quit" and set quit to true if it is
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        if input.trim() == "quit" { // trim removes whitespace
            quit = true;
            println!("Quitting...");
        } 
        else {
            // send input to server
            stream.write(input.as_bytes())?;
        }
    }
    Ok(())
}

