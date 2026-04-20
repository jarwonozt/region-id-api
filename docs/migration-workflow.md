# Migration Workflow Guide

This document defines the standard migration workflow for development, staging, and production environments.

## Purpose

Use this guide to keep database schema changes safe, predictable, and traceable across all environments.

## Scope

This workflow applies to all schema changes managed by SeaORM migration, including:

- New tables
- New columns
- Index changes
- Constraint changes
- Data backfill related to schema evolution

## Core Principles

- Treat migrations as immutable history.
- Prefer additive changes first, then cleanup in later releases.
- Never edit a migration that has already been applied outside local-only experiments.
- Test migration and application compatibility together before release.
- Prefer forward-fix migrations over emergency rollback in production.

## Environment Policy

Use a separate database per environment:

- local: region-id-01 (or local equivalent)
- staging: dedicated staging database
- production: dedicated production database

Do not share one database across multiple environments.

## Migration Naming Convention

Create migration files with timestamp-based names and clear intent:

- mYYYYMMDD_HHMMSS_create_region_schema
- mYYYYMMDD_HHMMSS_add_coordinates_columns

Naming rules:

- Use lowercase snake_case
- Start with action verbs: create, add, alter, rename, drop, ensure
- Keep names concise and descriptive

## Local Development Workflow

1. Pull latest code and update dependencies.
2. Create a new migration file.
3. Implement up and down methods.
4. Apply migrations locally.
5. Run the API and test affected endpoints.
6. Verify migration status.

Recommended commands:

```bash
cargo run --bin migrate -- up
cargo run --bin migrate -- status
cargo run
```

Optional local reset for clean testing:

```bash
cargo run --bin migrate -- fresh
```

## Staging Workflow

1. Deploy the branch or release candidate to staging.
2. Back up the staging database.
3. Apply migrations in staging.
4. Validate migration status.
5. Run smoke tests and API regression checks.
6. Validate logs for SQL and runtime errors.

Recommended commands:

```bash
cargo run --bin migrate -- up
cargo run --bin migrate -- status
```

## Production Workflow

1. Announce deployment window and expected impact.
2. Back up production database and verify backup restoration procedure.
3. Put monitoring and alerting in active watch mode.
4. Deploy application artifacts.
5. Apply migrations once.
6. Verify migration status.
7. Run post-deploy smoke tests.
8. Monitor logs and metrics for at least one full observation window.

Recommended commands:

```bash
cargo run --bin migrate -- up
cargo run --bin migrate -- status
```

## Rollback Policy

Production rollback should follow this order:

1. Application rollback first, if schema remains backward compatible.
2. Database rollback only when a migration is explicitly reversible and tested.
3. Otherwise, create a forward-fix migration.

Why forward-fix is preferred:

- Destructive down migrations can cause data loss.
- Hot rollback under pressure is high risk.
- Forward-fix preserves migration history integrity.

## Forward-Compatibility Pattern

For high-risk schema changes, use a phased strategy:

1. Add new columns or tables (non-breaking).
2. Deploy app version compatible with both old and new schema.
3. Migrate or backfill data.
4. Switch reads and writes to new schema.
5. Remove legacy structure in a later migration.

## Operational Checklist

Before merge:

- Migration compiles
- Migration tested on local database
- Down behavior reviewed
- API behavior validated

Before staging:

- Backup available
- Migration status clean
- Smoke tests prepared

Before production:

- Backup verified
- Deployment owner assigned
- Rollback or forward-fix plan approved
- Monitoring dashboard ready

## Troubleshooting

### Migration appears applied but tables are missing

Likely causes:

- The migration ran against a different database
- Environment variables pointed to another database

Actions:

1. Confirm resolved database connection details.
2. Check migration status in the intended database.
3. Re-run migration with the correct environment.

### Migration command uses wrong database

Use environment values from the correct file and verify database name before execution.

## Related Documents

- [README.md](../README.md)
- [production-installation.md](./production-installation.md)
