# Hytte

Self-hosted calendar and task app for projects, with a web app, an Android app and a Linux desktop app.

Hytte is in early development and not usable yet.

## Develop

Install Rust through [rustup](https://rustup.rs), [just](https://just.systems), Node.js 22, [pnpm](https://pnpm.io) and [wasm-pack](https://drager.github.io/wasm-pack/). `just dev` starts the server on http://localhost:4800 with the login `dev@example.org` and the password `development`, and `just dev-web` serves the web app on http://localhost:5173 and reloads it on every change. Run `just prepare-queries` after you change a query or the schema, which needs `sqlite3`. Run `just check` and `just e2e` before you push. The browser tests need `pnpm --dir apps/web exec playwright install chromium` once.

## License

[AGPL-3.0-only](LICENSE)
