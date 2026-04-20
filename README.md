# Region ID API

High-performance REST API for Indonesian administrative regions built with Rust, Axum, and PostgreSQL.

This service is read-only and uses existing relational tables in the region-id database:
- provinces
- districts
- subdistricts
- villages

## Features

- Fast HTTP API powered by Axum + Tokio
- PostgreSQL access via SQLx
- Hierarchical region endpoints
- Query-based filtering support
- Consistent JSON error format

## Tech Stack

- Rust
- Axum
- SQLx (PostgreSQL)
- Tokio
- dotenvy

## Data Model

The API expects these existing tables in PostgreSQL:

1. provinces
   - id (bigint)
   - name (varchar)
2. districts
   - id (bigint)
   - name (varchar)
   - province_id (bigint)
3. subdistricts
   - id (bigint)
   - name (varchar)
   - district_id (bigint)
4. villages
   - id (bigint)
   - name (varchar)
   - subdistrict_id (bigint)

## Prerequisites

- Rust toolchain installed
- PostgreSQL running
- Database region-id available with the tables above

## Environment Configuration

Create a file named .env in the project root:

```env
DB_CONNECTION=pgsql
DB_HOST=127.0.0.1
DB_PORT=5432
DB_DATABASE=region-id
DB_USERNAME=postgres
DB_PASSWORD=
APP_ADDR=0.0.0.0:3000
```

Notes:
- DB_CONNECTION must be pgsql or postgres.
- APP_ADDR defaults to 0.0.0.0:3000 when not set.

## Run Locally

```bash
cargo run
```

Default base URL:

```text
http://0.0.0.0:3000
```

## API Conventions

- Response format: JSON
- ID parameters must be positive integers
- Invalid input returns HTTP 400
- Missing records return HTTP 404
- Database/internal errors return HTTP 500

## Endpoints

| Resource | Method | Path | Query Params |
|---|---|---|---|
| Health | GET | /health | - |
| Provinces | GET | /provinces | - |
| Province Detail | GET | /provinces/:id | - |
| Districts by Province | GET | /provinces/:id/districts | - |
| Districts | GET | /districts | province_id (optional) |
| District Detail | GET | /districts/:id | - |
| Subdistricts by District | GET | /districts/:id/subdistricts | - |
| Subdistricts | GET | /subdistricts | district_id (optional) |
| Subdistrict Detail | GET | /subdistricts/:id | - |
| Villages by Subdistrict | GET | /subdistricts/:id/villages | - |
| Villages | GET | /villages | subdistrict_id (optional) |
| Village Detail | GET | /villages/:id | - |

## Example Requests

```bash
# Health check
curl http://127.0.0.1:3000/health

# List provinces
curl http://127.0.0.1:3000/provinces

# List districts in a province
curl "http://127.0.0.1:3000/districts?province_id=31"

# List subdistricts in a district
curl "http://127.0.0.1:3000/subdistricts?district_id=3171"

# List villages in a subdistrict
curl "http://127.0.0.1:3000/villages?subdistrict_id=3171010"
```

## Example Responses

Health:

```json
{
  "status": "ok"
}
```

Province:

```json
{
  "id": 31,
  "name": "DKI JAKARTA"
}
```

District:

```json
{
  "id": 3171,
  "name": "JAKARTA SELATAN",
  "province_id": 31
}
```

Subdistrict:

```json
{
  "id": 3171010,
  "name": "TEBET",
  "district_id": 3171
}
```

Village:

```json
{
  "id": 3171010001,
  "name": "MENTENG DALAM",
  "subdistrict_id": 3171010
}
```

Error:

```json
{
  "error": "province id harus lebih dari 0"
}
```

## Project Structure

- src/main.rs: API server, routing, handlers, and PostgreSQL connection setup
- .env.example: sample environment variables
- docs/production-installation.md: production installation guide
- Cargo.toml: project dependencies and metadata

## License

This project is licensed under the MIT License. See [LICENSE](LICENSE) for details.
