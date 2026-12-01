# Acme Billing Service

Rust workspace with a Postgres database and a small React admin app. Read this before editing.

## Build and test

- Run `cargo test --workspace` before every commit; CI runs the same command.
- Use `cargo clippy --all-targets -- -D warnings` and fix every warning, never silence one with `allow`.
- The admin app lives in `web/`; run `npm test` there after any change to `web/src`.
- Do not run `cargo update`. Dependency bumps go in their own pull request.

```sh
cargo test --workspace
npm --prefix web test
```

## Code style

- Keep functions under 60 lines; split anything longer.
- Prefer `Result` with a typed error over `unwrap` or `expect` outside tests.
  - Library crates use `thiserror`; the binary uses `anyhow`.
  - Never log a full request body, it may hold card data.
- Name tests after the behaviour, for example `refund_rejects_closed_invoice`.
- No new dependencies without asking first; the supply chain list is short on purpose.

## Database

1. Every schema change is a new file in `migrations/`, never edit an applied one.
2. Migrations must be reversible, write the `down` step too.
3. Money is stored as integer cents, never floats.
4. Add an index in the same migration that adds a foreign key.

## Git and reviews

- Branch names look like `feat/short-name` or `fix/short-name`.
- Commit messages: imperative mood, subject under 72 characters, no trailing period.
- Squash fixup commits before asking for review.
- Never force-push to `main` or to a branch someone else has reviewed.

## Security

- Secrets come from the environment, never from files in the repo.
- Do not paste production data into issues, tests or fixtures; anonymise it first.
- Webhook handlers must verify the signature before parsing the body.

## When something breaks

- Reproduce with a failing test first, then fix.
- If a migration fails locally, reset with `make db-reset` instead of editing the database by hand.
- Ask before touching `deploy/` or anything under `infra/`.

## API conventions

- Every endpoint returns JSON with a stable `error.code` string; never change an existing code.
- Version breaking changes under a new `/v2` path instead of editing `/v1`.
- Idempotency keys are required on all POST routes that move money.
- Paginate list endpoints with a cursor, not an offset.

## Writing docs

- Update `docs/api.md` in the same pull request as the endpoint change.
- Write for a new teammate: say what the thing is before how to use it.
- Use plain words, no marketing language, and keep examples runnable.

## Local setup

- Copy `.env.example` to `.env` and fill only the values you need.
- Start Postgres with `make db-up`; it listens on port 5433 so it does not clash with a system install.
- Seed data lives in `seeds/dev.sql` and contains no real customers.
