# rust-actix-sqlx-sqlite-level-01 
---------

A hands-on Actix Backend project using SQLx with 'SQLite' as the local DB. This was built step by step as part of a structured tutoring session. The SKILL.md file holds the ruleset with which this was guided via Claude chat. 

---------

Install  SQLx, if not already present. 
```bash
cargo install sqlx
```

Clone repo and set DATABASE_URL as environment variable for the CLI session & create teh table initially for teh compile time checks: 
```bash
git clone https://github.com/rohaan-sahu/rust-actix-sqlx-sqlite-level-01
cd rust-actix-sqlx-sqlite-level-01
sqlite3 db.sqlite3 "CREATE TABLE IF NOT EXISTS users (id INTEGER PRIMARY KEY, name TEXT NOT NULL);"
export DATABASE_URL="sqlite://db.sqlite3?mode=rwc"
cargo run
```

Use this after any schema changes: 
```bash
cargo sqlx prepare
```

---------
**Actix routes, handlers & error handling**

| Step | Concept | Key Pattern |
|---|---|---|
| 1 | HttpServer + App + route | `HttpServer::new(|| App::new().route(...))` |
| 2 | Path extractor | `web::Path<T>` — type drives extraction, not name |
| 3 | Query extractor | `Option<T>` fields = optional params |
| 4 | JSON response | `web::Json<T>` in return position = serialize |
| 5 | JSON request body | `web::Json<T>` in param position = deserialize |
| 6 | Shared state | create outside, `move` closure, `clone` the `Arc` |
| 7a | SQLite pool | `web::Data<SqlitePool>` — same pattern as state |
| 7b | Raw queries | `execute` for mutations, `fetch_*` for selects, `.bind()` for `?` |
| 7c | `query_as!` | struct + SQL must match exactly — compile time checked |
| 8a | Error handling | `.map_err(...)? ` converts DB error → HTTP 500, no panic |
| 8b | `fetch_optional` | `None` is not a DB error — you decide what it means in HTTP |
| 8c | `rows_affected()` | only way to detect missing row on DELETE without fetching it |

---------
