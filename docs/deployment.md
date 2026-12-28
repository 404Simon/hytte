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

## Pangolin

Create a public resource for your domain with the target `http://hytte:4800`, and turn off its platform SSO. Hytte has its own login, and people you invite have no Pangolin account.

## Email

Hytte can send invites and password reset links by email. Without email, you copy invite links by hand. To turn it on, add your SMTP server to `.env` and run `docker compose up -d`:

```sh
HYTTE_PUBLIC_URL=https://calendar.example.org
HYTTE_MAIL_FROM='Hytte <hytte@example.org>'
HYTTE_SMTP_URL='smtps://user:password@smtp.example.org'
```

For a server with STARTTLS, use `smtp://user:password@smtp.example.org:587?tls=required`. Percent-encode special characters in the user and password, such as `%40` for `@`.

## Google Calendar

The admin page in Hytte lists the steps to create a Google client. After that, members connect their Google accounts in the settings.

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
