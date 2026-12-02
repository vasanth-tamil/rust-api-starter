# Copilot instructions

## Build and validation

- Run from the repository root.
- Build/check: `cargo check`
- Build a runnable binary: `cargo build`
- Start locally: `cargo run` (binds to `0.0.0.0:$APP_PORT`, default port `5000`)
- Run database migrations only: `cargo run migrate`
- Seed sample Todo data: `cargo run seed`
- Run the full test suite: `cargo test`
- Run one unit test by name: `cargo test <test_name>`
- Run one integration test target: `cargo test --test <target_name>`
- Format code: `cargo fmt`
- Check formatting: `cargo fmt --check`
- Run Clippy: `cargo clippy --all-targets --all-features`

Unit tests cover request-log OS detection and idempotent Todo seeding; there are no integration-test targets.

## Application architecture

This is a small Axum HTTP binary, not a library crate.

- `src/main.rs` loads `.env` with `dotenvy`, creates `AppState`, applies cross-cutting middleware to the router, binds a Tokio `TcpListener`, and starts `axum::serve`.
- `src/app/` contains shared application state. `AppState` holds the startup `Instant` and a shared SQLx SQLite connection pool.
- `src/routes/` composes versioned API groups. Keep each API version's route aggregation in `src/routes/v1/routes.rs` or `src/routes/v2/routes.rs`; the top-level router mounts them under `/api/v1` and `/api/v2`.
- `src/features/` is the feature-module boundary. Health and Todo are the current vertical slices:
  - `route.rs` defines feature-relative paths and attaches handlers.
  - `controller.rs` contains async request handlers.
  - `model.rs` contains response types serialized by Serde.
- `src/error.rs` defines the Axum response mapping for application errors.
- `src/migrations/` runs separate schema changes and initializes the SQLite Todo table at startup. Keep each table migration in its own file under `src/migrations/tables/`; seed modules live under `src/migrations/seeders/`. The database is created as `todos.db` in the working directory.
- `cargo run seed` ensures the schema exists and inserts sample todos without duplicating them.
- `src/middlewares/` contains cross-cutting Axum middleware. The request logger and its `LogEntry` formatter are kept in separate modules; it appends method, path, client IP, inferred OS, status, and elapsed time to `logs/requests.log`. `main.rs` enables socket peer information for client IP logging. The router also uses `tower-http` compression, negotiating gzip when clients send `Accept-Encoding: gzip`.

The shared state has type `Arc<AppState>` and is attached with `with_state` in `main.rs`. Feature routers should follow the established `Router<Arc<AppState>>` pattern.

## Routes and response conventions

- The health endpoint is `GET /api/v1/health`; its feature route remains `/health` relative to the `/api/v1` group.
- Todo CRUD endpoints are `GET/POST /api/v1/todos` and `GET/PUT/DELETE /api/v1/todos/{id}`. Todo JSON uses `id`, `title`, and `completed`.
- It returns JSON with `status: "ok"` and a process uptime in whole seconds:
  `{"status":"ok","uptime_seconds":...}`
- Unknown routes, including paths outside the versioned API groups, should return the centralized `AppError::NotFound` response.
- Success handlers return Axum `IntoResponse`; errors return `AppError`.
- JSON response bodies use Serde `Serialize` structs from the relevant feature model.
- HTTP status and JSON error shape are centralized in `AppError::into_response`. Preserve the existing `status_code`/`message` JSON shape for errors.

## Configuration

- `.env.example` documents `APP_PORT=5001`, but `main.rs` defaults to port `5000` when `APP_PORT` is absent.
- The only environment variable currently read by application code is `APP_PORT`; the other example variables are not consumed in the current implementation.
- Keep dotenv-based startup behavior in `main.rs`; do not add required environment values that prevent the server from starting unless the configuration model is deliberately changed.

## Module conventions

- Public Rust modules are wired explicitly in `mod.rs` files. Adding a module under `src/` requires an appropriate `mod`/`pub mod` declaration.
- Feature code is grouped under `src/features/<feature>/` with `controller.rs`, `model.rs`, and `route.rs` mirroring the health feature.
- Keep shared process-wide state in `src/app/state.rs`; pass it through Axum state rather than introducing globals.
