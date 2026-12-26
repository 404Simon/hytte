export SQLX_OFFLINE := "true"

default:
    @just --list

dev:
    HYTTE_DATA_DIR=dev-data HYTTE_ADMIN_EMAIL=dev@example.org HYTTE_ADMIN_PASSWORD=development cargo run

prepare-queries:
    mkdir -p target
    rm -rf target/queries.db .sqlx && mkdir .sqlx
    cat crates/hytte-server/migrations/*.sql | sqlite3 target/queries.db
    touch crates/hytte-server/src/main.rs
    SQLX_OFFLINE=false DATABASE_URL=sqlite:target/queries.db SQLX_OFFLINE_DIR="$PWD/.sqlx" cargo check

check-queries: prepare-queries
    test -z "$(git status --porcelain .sqlx)"

openapi:
    cargo run --quiet --package hytte-server -- openapi > openapi.json

check:
    cargo fmt --all -- --check
    cargo deny check
    cargo clippy --workspace --all-targets --locked -- -D warnings
    cargo test --workspace --locked
