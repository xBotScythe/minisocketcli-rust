use std::net::{TcpListener, TcpStream};
use std::io::{Read, Write};

fn handle_stream(mut stream: TcpStream) {
    let mut buffer = [0; 1024]; // mutable array of 1024 bytes
    
    // reads data from stream and stores it in buffer
    stream.read(&mut.buffer).expect("Failed to read from stream");

    let req = String::from_utf8_lossy(&buffer[..]); // converts buffer to string. [..] is a range that takes the whole buffer
    println!("Request: {}", req);

    // temp response until command handler is implemented
    let response = "Hello, Client!".as_bytes(); // converts string to byte slice (which is a view into a sequence of bytes, meaning it references the data from original string.
    stream.write(response).expect("Failed to write to stream");

}

fn main() -> std::io::Result<()> {
    // question mark is for error handling, if it fails it will return the error to the caller
    // :: is how rust accesses associated functions, methods, and constants of a type
    let listener = TcpListener::bind("127.0.0.1:6967")?; 
    expect("Failed to bind to address");
    // binding to socket address
    // ! is used after println for macros, which are like
    // functions but can take a variable number of arguments
    // and can be defined by the user
    println!("Server listening on port 6967"); 
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                // || is a closure, which is like a function but can capture variables from its environment
                std::thread::spawn(|| handle_stream(stream)); // spawns a new thread to handle the stream. 
            }
            Err(e) => { // e is bound to Error type returned by incoming if it fails, Err is a generic enum.
                eprintln!("Error: {}", e); // prints to stderr, which is a separate output stream from stdout.
            }
        }
    }
    // rust has no return keyword, the last expression is returned implicitly
    Ok(()) // no semi colon because we want to return the value, not just evaluate it
}
