# Hytte

Self-hosted calendar for projects. The web app runs on phones and computers.

- Each project has its own calendars and members. Your personal calendar is a project too.
- Hytte syncs with Google Calendar and subscribes to iCalendar addresses.
- When you share a calendar with a project, you choose between all details and busy times only.
- You can invite people to events and get reminders as push messages.
- You can read your calendar offline. Changes need a connection.
- The app is available in English and German.

## Install

Follow [docs/deployment.md](docs/deployment.md) to run the server with Docker. Then open your domain in a browser, where you can also install the web app.

## Develop

Install Rust through [rustup](https://rustup.rs), [just](https://just.systems), Node.js 22, [pnpm](https://pnpm.io) and [wasm-pack](https://drager.github.io/wasm-pack/). `just dev` starts Hytte on http://localhost:5173 with the login `dev@example.org` and the password `development`, and reloads the web app on every change. Run `just prepare-queries` after you change a query or the schema, which needs `sqlite3`. Run `just check` and `just e2e` before you push. The browser tests need `pnpm --dir apps/web exec playwright install chromium` once.

## License

[AGPL-3.0-only](LICENSE)
