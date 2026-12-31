export SQLX_OFFLINE := "true"

default:
    @just --list

[parallel]
dev: dev-server dev-web

[private]
dev-server $HYTTE_DATA_DIR="dev-data" $HYTTE_ADMIN_EMAIL="dev@example.org" $HYTTE_ADMIN_PASSWORD="development" $HYTTE_METRICS_BIND="127.0.0.1:4801":
    cargo run --package hytte-server

[private]
[working-directory: "apps/web"]
dev-web: prepare-web
    pnpm dev

[private]
[working-directory: "apps/web"]
prepare-web:
    pnpm install --frozen-lockfile
    pnpm generate
    pnpm wasm

monitoring:
    docker compose --file docker/monitoring/compose.yml up --detach --wait
    @echo "Grafana: http://localhost:3002"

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

[working-directory: "apps/desktop"]
check-desktop:
    cargo fmt --all -- --check
    cargo deny check
    cargo clippy --workspace --all-targets --locked -- -D warnings
    cargo test --workspace --locked

check-portable:
    cargo clippy --package hytte-cli --package hytte-client --package hytte-desktop-core --all-targets --locked -- -D warnings
    cargo test --package hytte-cli --package hytte-client --package hytte-desktop-core --locked
    cargo clippy --manifest-path apps/desktop/Cargo.toml --workspace --all-targets --locked -- -D warnings
    cargo test --manifest-path apps/desktop/Cargo.toml --workspace --locked

[working-directory: "apps/android"]
check-android:
    ./gradlew :app:testDebugUnitTest :app:lintDebug :app:assembleRelease

[private]
[working-directory: "apps/web"]
build-web: prepare-web
    pnpm build

[working-directory: "apps/web"]
check-web: build-web
    pnpm typecheck
    pnpm lint

[working-directory: "apps/web"]
e2e *tests="--project instance": build-web
    cargo build --package hytte-server --package fake-google --locked
    pnpm e2e {{ tests }}
