# Health API

A small Rust HTTP API built with Axum, SQLite, and SQLx. It provides a
process health endpoint and a Todo CRUD API, with request logging and gzip
response compression.

## Features

- Health check with process uptime
- Todo create, read, update, and delete operations
- SQLite persistence with automatic startup migrations
- Idempotent sample Todo seeding
- Request logging with method, path, client IP, OS, status, and duration
- Gzip response compression when supported by the client
- Centralized JSON error responses

## Requirements

- Rust stable toolchain
- Cargo

Install Rust with [rustup](https://rustup.rs/) if it is not already available.

## Quick start

From the repository root:

```bash
cargo run
```

The server binds to `127.0.0.1:5000` by default. Override the host and port
with environment variables:

```bash
APP_HOST=127.0.0.1 APP_PORT=5001 cargo run
```

On Windows PowerShell:

```powershell
$env:APP_HOST = "127.0.0.1"
$env:APP_PORT = "5001"
cargo run
```

You can copy `.env.example` to `.env` and customize `APP_HOST` and `APP_PORT`.
The example file is optional; startup works without it.

## Database

The application stores data in `todos.db` in the current working directory.
SQLite is created automatically if it does not exist.

Run migrations without starting the server:

```bash
cargo run migrate
```

Seed sample Todos:

```bash
cargo run seed
```

The seeder is idempotent; running it multiple times does not duplicate its
sample rows.

## API

### Health

**GET** `/api/v1/health`

```json
{
  "status": "ok",
  "uptime_seconds": 12
}
```

### Todos

| Method | Endpoint | Description |
| --- | --- | --- |
| `GET` | `/api/v1/todos` | List all Todos |
| `POST` | `/api/v1/todos` | Create a Todo |
| `GET` | `/api/v1/todos/{id}` | Get a Todo |
| `PUT` | `/api/v1/todos/{id}` | Replace a Todo |
| `DELETE` | `/api/v1/todos/{id}` | Delete a Todo |

Todo JSON:

```json
{
  "id": 1,
  "title": "Buy groceries",
  "completed": false
}
```

Create a Todo:

```bash
curl -X POST http://127.0.0.1:5000/api/v1/todos \
  -H "Content-Type: application/json" \
  -d "{\"title\":\"Buy groceries\",\"completed\":false}"
```

List Todos:

```bash
curl http://127.0.0.1:5000/api/v1/todos
```

Update a Todo:

```bash
curl -X PUT http://127.0.0.1:5000/api/v1/todos/1 \
  -H "Content-Type: application/json" \
  -d "{\"title\":\"Buy groceries\",\"completed\":true}"
```

Delete a Todo:

```bash
curl -i -X DELETE http://127.0.0.1:5000/api/v1/todos/1
```

Title values are trimmed and must not be empty. `completed` defaults to
`false` when omitted.

### Errors

The API uses centralized JSON errors:

```json
{
  "status_code": 404,
  "message": "not found"
}
```

Unknown routes, including routes outside the mounted API versions, return
`404 Not Found`.

## Logging

Each handled request appends a line to `logs/requests.log`. The log includes
the Unix timestamp, HTTP method, path, client IP, inferred operating system,
response status, and elapsed milliseconds.

Example:

```text
timestamp_ms=1760000000000 method=GET path=/api/v1/health ip_address=127.0.0.1 os=Windows status=200 duration_ms=1
```

## Development

Check for compilation errors:

```bash
cargo check
```

Build a binary:

```bash
cargo build
```

Run the test suite:

```bash
cargo test
```

Format Rust source:

```bash
cargo fmt
```

Check formatting:

```bash
cargo fmt --check
```

Run Clippy:

```bash
cargo clippy --all-targets --all-features
```

## Project structure

```text
src/
├── app/          Shared application state
├── features/     Health and Todo vertical slices
├── migrations/   SQLite schema migrations and seeders
├── middlewares/  Request logging middleware
└── routes/       Versioned API route aggregation
```
