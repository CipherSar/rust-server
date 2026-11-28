# rust-server

A lightweight HTTP server written in Rust using standard library TCP sockets.

## Features

- Zero external dependencies (relies only on Rust `std`).
- Minimal memory and CPU footprint.
- Straightforward request handling.

## Getting Started

### Prerequisites

- Rust toolchain (`cargo` and `rustc`).

### Running the Server

Run the server with Cargo:

```bash
cargo run
```

By default, the server binds to `127.0.0.1:7787`.

### Testing

In a separate terminal, test the endpoint using `curl`:

```bash
curl -i http://127.0.0.1:7787
```

Expected output:
```http
HTTP/1.1 200 OK
Content-Type: text/plain; charset=utf-8
Content-Length: 19
Connection: close

Hello Rust-Server!
```

## License

This project is licensed under the MIT License.
