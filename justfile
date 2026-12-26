export SQLX_OFFLINE := "true"

default:
    @just --list

dev:
    HYTTE_DATA_DIR=dev-data HYTTE_WEB_DIR=apps/web/dist HYTTE_ADMIN_EMAIL=dev@example.org HYTTE_ADMIN_PASSWORD=development cargo run

dev-web:
    pnpm --dir apps/web install
    pnpm --dir apps/web generate
    pnpm --dir apps/web wasm
    pnpm --dir apps/web dev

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

check-web:
    pnpm --dir apps/web install --frozen-lockfile
    pnpm --dir apps/web generate
    pnpm --dir apps/web wasm
    pnpm --dir apps/web typecheck
    pnpm --dir apps/web lint
    pnpm --dir apps/web build

e2e: check-web
    cargo build --package hytte-server --locked
    pnpm --dir apps/web e2e --project desktop --project fold --project phone

e2e-webkit:
    pnpm --dir apps/web e2e --project webkit
