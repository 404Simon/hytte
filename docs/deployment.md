# Deployment

You need an x86_64 server with Docker and Compose, and a reverse proxy that serves HTTPS and shares a Docker network with Hytte.

## Install

1. Create a folder with a private `data` subfolder. The container runs as user 1000, who must own `data`:

   ```sh
   mkdir hytte && cd hytte
   sudo install -d -m 700 -o 1000 -g 1000 data
   ```

2. Download [compose.yml](../docker/compose.yml):

   ```sh
   curl -fLO https://raw.githubusercontent.com/404Simon/hytte/main/docker/compose.yml
   ```

3. Write the settings to `.env`, with your own email address and the name of your proxy's Docker network:

   ```sh
   cat > .env <<END
   HYTTE_PROXY_NETWORK=pangolin
   HYTTE_ADMIN_EMAIL=you@example.org
   HYTTE_ADMIN_PASSWORD=$(openssl rand -hex 16)
   END
   chmod 600 .env
   ```

4. Start Hytte:

   ```sh
   docker compose up -d
   ```

5. Point your proxy at `http://hytte:4800`, open your domain and log in with the email address and password from `.env`. Login needs HTTPS.

The server reads the admin login only while the database has no users. Changing `.env` later does not change the password.

Hytte limits logins per client address, which it reads from the `X-Forwarded-For` header of your proxy. It trusts proxies in `172.16.0.0/12`, where Docker creates its first networks. If `docker compose logs hytte` warns that your proxy is not trusted, add its network to `.env` and run `docker compose up -d`:

```sh
HYTTE_TRUSTED_PROXIES=192.168.16.0/20
```

## Pangolin

Create a public resource for your domain with the target `http://hytte:4800`, and turn off its platform SSO. Hytte has its own login, and people you invite have no Pangolin account.

If you keep Pangolin's login on, the apps can still get through with custom HTTP headers. Create an access token for the resource and add its `P-Access-Token-Id` and `P-Access-Token` headers on the login screen, or on the command line:

```sh
hytte login hytte.example.org -H 'P-Access-Token-Id: id' -H 'P-Access-Token: token'
```

The headers go only to the host you log in to. To change them, log out and log in again.

## Email

Hytte can send invites and password reset links by email. Without email, you copy invite links by hand. To turn it on, add your SMTP server to `.env` and run `docker compose up -d`:

```sh
HYTTE_PUBLIC_URL=https://calendar.example.org
HYTTE_MAIL_FROM='Hytte <hytte@example.org>'
HYTTE_SMTP_URL='smtps://user:password@smtp.example.org'
```

For a server with STARTTLS, use `smtp://user:password@smtp.example.org:587?tls=required`. Percent-encode special characters in the user and password, such as `%40` for `@`.

## Monitoring

Hytte can export Prometheus metrics on a separate port. It is off by default and has no login, so don't publish the port or point your proxy at it. To turn it on, run:

```sh
echo HYTTE_METRICS_BIND=0.0.0.0:4801 >> .env
docker compose up -d
```

Put Prometheus in the same Docker network as Hytte and add:

```yaml
scrape_configs:
  - job_name: hytte
    static_configs:
      - targets: [hytte:4801]
```

Then import [hytte.json](../docker/monitoring/dashboards/hytte.json) into Grafana.

## Google Calendar

The admin page in Hytte lists the steps to create a Google client. After that, members connect their Google accounts in the settings.

## Android app

Install the APK from the [latest release](https://github.com/404Simon/hytte/releases/latest) on Android 8 or newer. Current phones need `arm64-v8a`, old 32-bit phones `armeabi-v7a`. The app does not update itself.

## Linux desktop app

`hytte-desktop` is the window. `hytte` syncs in the background, shows reminders and is the command line. The packages are for x86_64 and update together with your system.

### Debian 12, Ubuntu 24.04 or newer

```sh
sudo curl -fsSLo /usr/share/keyrings/hytte-archive-keyring.gpg https://404simon.github.io/hytte/hytte-archive-keyring.gpg
sudo curl -fsSLo /etc/apt/sources.list.d/hytte.sources https://404simon.github.io/hytte/hytte.sources
sudo apt update && sudo apt install hytte
```

### Fedora 44 or newer

```sh
sudo dnf config-manager addrepo --from-repofile=https://404simon.github.io/hytte/hytte.repo
sudo dnf install hytte
```

### Nix

Add the flake to your inputs:

```nix
inputs.hytte.url = "github:404Simon/hytte";
```

Then import `hytte.nixosModules.default` in NixOS or `hytte.homeModules.default` in Home Manager. The module installs both programs and starts the background service when you log in. `nix flake update hytte` gets the newest release.

Without either:

```sh
nix profile install github:404Simon/hytte
```

### Other distributions

Download the archive from the [latest release](https://github.com/404Simon/hytte/releases/latest). It needs Vulkan and Fontconfig. In the unpacked folder, run:

```sh
sudo install -Dt /usr/local/bin hytte hytte-desktop
sudo install -Dm644 -t /usr/local/share/applications hytte.desktop
sudo install -Dm644 -t /usr/local/share/icons/hicolor/scalable/apps hytte.svg
sudo install -Dm644 -t /usr/local/lib/systemd/user hytte.service
```

### Start with your session

Both programs start the background service when it isn't running. To get reminders before you open Hytte, start it when you log in:

```sh
systemctl --user enable --now hytte
```

## Update

```sh
docker compose pull && docker compose up -d
```

The `latest` tag is the newest release and `edge` is the newest commit on `main`. Tags such as `1.0` and `1.0.0` pin a version.

## Back up

Every night at 01:00 UTC, Hytte copies its database and keys to `data/backup` and replaces the copy from the night before. Include this folder in your own backups and keep it private.

To restore the latest copy, run:

```sh
docker compose down
sudo mv data data.old
sudo cp -r data.old/backup data
sudo chown -R 1000:1000 data
sudo chmod 700 data
docker compose up -d
```

To restore an older copy, replace `data.old/backup` with its path.
