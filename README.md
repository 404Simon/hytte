# Hytte

Self-hosted calendar and task app for projects, with a web app, an Android app and a Linux desktop app.

Hytte is in early development and not usable yet.

## Develop

Install Rust through [rustup](https://rustup.rs) and [just](https://just.systems). `just dev` starts the server on http://localhost:4800 with the login `dev@example.org` and the password `development`. Run `just prepare-queries` after you change a query or a migration, which needs `sqlite3`. Run `just check` before you push.

## License

[AGPL-3.0-only](LICENSE)
