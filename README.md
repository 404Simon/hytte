# Hytte

Self-hosted calendar for projects, with a web app and native apps for Android and Linux.

- Each project has its own calendars and members. Your personal calendar is a project too.
- Hytte syncs with Google Calendar and subscribes to iCalendar addresses.
- When you share a calendar with a project, you choose between all details and busy times only.
- You can import events from calendar files, and on Android also from other apps.
- You can invite people to events and get reminders on your devices.
- You can read your calendar offline. Changes need a connection.
- The app is available in English and German.

## Install

Follow [docs/deployment.md](docs/deployment.md) to run the server with Docker. Then open your domain in a browser, or get an app:

- **Android 8 or newer:** install the [APK](docs/deployment.md#android-app).
- **Linux:** [packages](docs/deployment.md#linux-desktop-app) for Debian, Ubuntu, Fedora and Nix, and an archive for other distributions.

## Command line

The Linux packages include `hytte`. Log in with `hytte login hytte.example.org`.

- `hytte agenda` lists the next days, `hytte next` shows the next event and `hytte search dentist` finds events. `--json` prints them for scripts.
- `hytte add "Coffee with Mira fri 15:00"` adds an event.
- `hytte import events.ics` opens the events of a calendar file in the desktop app, one after the other.
- `hytte daemon` keeps the copy on this computer up to date and shows reminders. The other commands ask it and start it when it is not running.

## Develop

Install Rust through [rustup](https://rustup.rs), [just](https://just.systems), Node.js 22, [pnpm](https://pnpm.io) and [wasm-pack](https://drager.github.io/wasm-pack/). `just dev` starts Hytte on http://localhost:5173 with the login `dev@example.org` and the password `development`, and reloads the web app on every change. Run `just prepare-queries` after you change a query or the schema, which needs `sqlite3`. Run `just check`, `just check-desktop`, `just check-android`, `just check-web` and `just e2e` before you push. The browser tests need `pnpm --dir apps/web exec playwright install chromium` once.

`just monitoring` starts Prometheus and Grafana on http://localhost:3002, which needs Docker on Linux. The dashboard shows a day of made-up data as `demo` and the server from `just dev` as `local`. Export changes from Grafana to `docker/monitoring/dashboards/hytte.json`, because it does not save them to disk.

`cargo install --path crates/hytte-cli` and `cargo install --path apps/desktop/gui` install the command line and the desktop app from source.

The Android app needs a JDK 21 or newer, the Android SDK with NDK 28.2.13676358, `cargo install cargo-ndk` and `rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android`. `./gradlew :app:installDebug -Pabis=x86_64` in `apps/android` builds it for the emulator only, which is faster.

## License

[AGPL-3.0-only](LICENSE)
