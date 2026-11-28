use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

fn process_request(mut client: TcpStream) -> std::io::Result<()> {
    let mut buffer = [0u8; 1024];
    let count = client.read(&mut buffer)?;
    if count == 0 {
        return Ok(());
    }

    let payload = "Hello Rust-Server!\n";
    let reply = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        payload.len(),
        payload
    );

    client.write_all(reply.as_bytes())?;
    client.flush()?;
    Ok(())
}

fn main() -> std::io::Result<()> {
    let host_port = "127.0.0.1:7787";
    let socket = TcpListener::bind(host_port)?;
    println!("rust-server listening at http://{}", host_port);

    for incoming in socket.incoming() {
        match incoming {
            Ok(stream) => {
                if let Err(err) = process_request(stream) {
                    eprintln!("Failed handling client request: {err}");
                }
            }
            Err(err) => {
                eprintln!("Socket accept error: {err}");
            }
        }
    }

    Ok(())
}
