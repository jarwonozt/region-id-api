# Production Installation Guide

This guide explains how to install and run the Region ID API in a production environment.

## Overview

Region ID API is a Rust-based REST service built with Axum and SQLx. It connects to an existing PostgreSQL database that contains these tables:

- provinces
- districts (includes longitude, latitude)
- subdistricts (includes longitude, latitude)
- villages (includes longitude, latitude)

The API is read-only and exposes hierarchical endpoints for region data.
Schema provisioning is managed by SeaORM migrations.

## Prerequisites

Before installing the application in production, make sure the following requirements are available:

- Linux server or compatible production host
- Rust toolchain installed via rustup
- PostgreSQL 13 or later
- A valid region-id-01 database (schema created via migration)
- Network access from the application host to the PostgreSQL server
- A dedicated system user for running the service

## Recommended Production Setup

For production, the recommended setup is:

- Run the API behind Nginx, Caddy, or another reverse proxy
- Bind the application to localhost or a private interface
- Store secrets in environment variables or a secure secret manager
- Use a service manager such as systemd to keep the process running

## Step 1: Install Rust

If Rust is not installed, install it using rustup:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

Verify the installation:

```bash
rustc --version
cargo --version
```

## Step 2: Prepare the Database

Ensure the PostgreSQL database exists. Required tables will be created by migration.

Example environment values:

```env
DB_CONNECTION=pgsql
DB_HOST=127.0.0.1
DB_PORT=5432
DB_DATABASE=region-id-01
DB_USERNAME=postgres
DB_PASSWORD=your_secure_password
```

If the database is remote, update `DB_HOST` accordingly.

## Step 3: Deploy the Application

Clone the repository on the production server:

```bash
git clone https://github.com/jarwonozt/region-id-api.git
cd region-id-api
```

Create the production `.env` file:

```bash
cp .env.example .env
nano .env
```

Update the values with production credentials.

## Step 4: Build the Release Binary

Compile the application in release mode:

```bash
cargo build --release
```

The optimized binary will be available at:

```text
target/release/rust-region-api
```

## Step 5: Run Database Migration

Apply schema migrations before running the API service:

```bash
cargo run --bin migrate -- up
```

Optional migration commands:

```bash
# Check migration status
cargo run --bin migrate -- status

# Rebuild schema from scratch (destructive)
cargo run --bin migrate -- fresh
```

## Step 6: Run the Service

Run the binary manually for a quick smoke test:

```bash
APP_ADDR=127.0.0.1:3000 target/release/rust-region-api
```

If the application starts successfully, it should print the active address in the terminal.

## Step 7: Create a systemd Service

Create a service file, for example:

```bash
sudo nano /etc/systemd/system/region-id-api.service
```

Use the following content:

```ini
[Unit]
Description=Region ID API
After=network.target

[Service]
Type=simple
User=regionapi
WorkingDirectory=/opt/region-id-api
EnvironmentFile=/opt/region-id-api/.env
ExecStart=/opt/region-id-api/target/release/rust-region-api
Restart=always
RestartSec=5

[Install]
WantedBy=multi-user.target
```

Then reload systemd and enable the service:

```bash
sudo systemctl daemon-reload
sudo systemctl enable region-id-api
sudo systemctl start region-id-api
sudo systemctl status region-id-api
```

## Step 8: Configure Reverse Proxy

Use Nginx or a similar reverse proxy to expose the API to the public internet.

Example Nginx configuration:

```nginx
server {
    listen 80;
    server_name api.example.com;

    location / {
        proxy_pass http://127.0.0.1:3000;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
    }
}
```

Reload Nginx after updating the configuration.

## Step 9: Verify the Deployment

Check the health endpoint:

```bash
curl http://127.0.0.1:3000/health
```

Expected response:

```json
{
  "status": "ok"
}
```

## Operational Notes

- Keep the `.env` file out of version control.
- Restrict database access to trusted hosts only.
- Use a firewall to limit public access to the reverse proxy.
- Monitor logs through `journalctl -u region-id-api -f`.

## Troubleshooting

### Missing environment variables

If startup fails with an error such as `Environment variable DB_HOST wajib diisi`, verify that the `.env` file is present and loaded correctly.

### Database connection failures

Check the following:

- PostgreSQL is running
- Credentials are correct
- Database name exists
- Firewall or security groups allow access

### Migration failures

If migration commands fail:

- Verify the `.env` file points to the correct database
- Ensure the database user has CREATE, ALTER, and DROP permissions
- Run `cargo run --bin migrate -- status` to inspect migration state

### Port already in use

If the app cannot bind to the configured address, change `APP_ADDR` or stop the conflicting process.

## Related Files

- [README.md](../README.md)
- [.env.example](../.env.example)
- [src/main.rs](../src/main.rs)
- [migration-workflow.md](./migration-workflow.md)
