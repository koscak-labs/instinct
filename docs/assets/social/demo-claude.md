# Project rules for the billing service

This file is read at the start of every session. Keep changes small, keep them reviewed, and say what you ran.

## Workflow

- Use pnpm, not npm or yarn. The lockfile is pnpm-lock.yaml and CI fails if package-lock.json appears in a pull request.
- Run the unit tests before every commit with pnpm test. If a test is slow, run only the affected package first, then the full suite before you push.
- Keep pull requests under 400 changed lines. Split a larger change into a refactor that moves code and a second pull request that changes behaviour.
- Write commit messages in the imperative mood, with a subject under 72 characters and a body that explains why the change is needed.
- Never push to main. Open a pull request from a branch named type/short-description, such as fix/invoice-rounding.
- Do not bump a dependency and change behaviour in the same commit, so a revert stays safe.
- When a task is unclear, ask one specific question before writing code. Do not guess at a requirement and build on it.
- After a refactor, run the type checker and the linter, then paste the exact commands and their results in the pull request description.

## Code style

- Prefer small pure functions over classes. A function that needs more than four arguments should take one options object.
- Use named exports. Avoid default exports because they make renames and search harder.
- Never swallow an error silently. Log it with context or return it to the caller, and never write an empty catch block.
- Use early returns instead of nested conditionals deeper than two levels.
- Money is stored as integer cents. Never use floating point for amounts, and never round inside a loop.
- Dates are stored in UTC and shown in the user's timezone only at the edge. Never store a local time without its offset.
- Keep comments for the reason behind a decision. Do not restate what the code already says.
- Do not add a new dependency for something the standard library already does. Ask first, and name the package size in the request.
- Name booleans as questions, such as isPaid or hasRefund, so a call site reads like a sentence.

## Testing

- Every bug fix starts with a failing test that reproduces the bug. Commit the test with the fix so the history shows both.
- Tests must not depend on the order they run in, on the wall clock, or on a network connection. Inject a clock and use fixtures.
- Do not mock the database for repository tests. Use the local Postgres container so migrations and queries are really exercised.
- A snapshot test needs a reviewer who reads the snapshot. Do not update snapshots to make a failing run pass.
- When a test is flaky, find the shared state before adding a retry. A retry hides the cause and makes the next failure harder to read.
- Keep test names as sentences that describe the behaviour, such as refunds the full amount when the invoice is unpaid.
- Cover the edge cases for money: zero, one cent, the largest invoice we allow, and a negative adjustment.

## Databases and migrations

- Add a column as nullable first, backfill it in batches of a few thousand rows, then add the constraint in a later release.
- Never run a migration that takes a long lock on a large table during working hours. Check the lock level before you run it.
- Create indexes with CONCURRENTLY, and never inside a transaction block.
- Every migration needs a down migration, or a note in the pull request that explains why it cannot be reversed.
- Do not read from the primary when a replica is fresh enough. Mark the few queries that must see their own writes.
- Never delete rows to fix a bug. Add a status column, mark the rows, and keep the history for the audit.
- Wrap multi-step writes in one transaction and keep the transaction short. Do not call an external service inside it.

## Security and secrets

- Never put an API key, a token or a password in a commit, a log line, a test fixture or a screenshot.
- If a secret leaks, rotate it first and clean the history second. Tell the security channel the same day.
- Escape user input before it reaches a template or a shell command. Use parameterised queries for every database call.
- Do not log full request bodies. Log the request id, the route and the status, and redact anything that looks personal.
- Check permissions on the server for every action. A hidden button in the interface is not access control.
- Pin third-party GitHub Actions to a commit hash, and review the diff when the hash changes.
- Treat file names, headers and query strings from outside as untrusted text, even from our own mobile app.

## APIs and errors

- Return errors in the shape { code, message, requestId }. The code is stable, and the message is for humans and may change.
- Make every write endpoint idempotent with an idempotency key, because clients retry after a timeout.
- Use exponential backoff with jitter for retries, and cap the number of attempts. Retries without backoff multiply load during an outage.
- Set a timeout on every outbound call. The default is five seconds, and anything longer needs a comment that says why.
- Version the API in the path. Never change the meaning of an existing field. Add a new field and deprecate the old one.
- Paginate every list endpoint with a cursor, and set a maximum page size of one hundred.

## Performance and caching

- Measure before you optimise. Put the before and after numbers in the pull request, with the command that produced them.
- A cache needs an owner and an invalidation path. Find every code path that writes the record before you add an expiry time.
- Do not run a query inside a loop. Load the rows in one query and group them in memory.
- Keep payloads small. Return only the fields the client uses, and compress responses larger than one kilobyte.
- Watch the p95 latency for the checkout route. A change that raises it by more than ten percent needs a second review.

## Reviews and releases

- Every pull request needs one reviewer who did not write the code. Do not merge your own change, even when it is small.
- Reviewers check behaviour first, then tests, then style. Style comments that a formatter could fix are not worth a round trip.
- Deploy on weekdays before three in the afternoon. Do not deploy on a Friday unless it is a fix for an incident.
- Every release gets a changelog line that a customer could read. Write what changed for them, not which files moved.
- Roll out risky changes behind a feature flag, turn it on for internal users first, and remove the flag within two releases.
- After a deploy, watch the error rate for fifteen minutes, and roll back first if it rises. Debug after the rollback.

## Documentation

- Update the README when a command, an environment variable or a port changes, in the same pull request as the change.
- Write runbooks for anything that pages someone at night. A runbook starts with the symptom, then the first check to run.
- Record a decision in a short note when it is hard to reverse. Include the options you rejected and the reason.

## Frontend

- Build screens from the shared components in packages/ui. Do not copy a component into a feature folder to change one prop.
- Every interactive element must work with the keyboard and show a visible focus ring. Test the tab order before you open the pull request.
- Keep state as close to where it is used as possible. Lift it up only when two siblings need the same value.
- Do not fetch data inside a component body. Use the query hooks so loading, error and empty states are handled the same way everywhere.
- Images need explicit width and height so the page does not shift while it loads. Use the image component, not a bare img tag.
- Never trust a value from the URL. Parse it, validate it, and fall back to a safe default when it is wrong.
- Write user-facing copy in plain short sentences. Put every string in the translation files, never inline in a component.
- Check the layout at 390 pixels wide and at 1280 pixels wide before you say a screen is done.

## Observability

- Log in JSON with the fields level, message, requestId and userId. Do not log objects with circular references.
- Every new endpoint gets a latency metric and an error counter before it ships, plus an alert when the error rate stays high for five minutes.
- A log line at error level must be worth waking someone for. Use warn for things that recover on their own.
- Add the request id to every outbound call so a single failure can be followed across services.
- When you add a dashboard, link it from the runbook for the service, and say which question it answers.
- Sample noisy debug logs. Do not turn on full debug logging in production without a time limit.

## Background jobs and queues

- Jobs must be safe to run twice. Use a unique key per unit of work and check it before you change anything.
- Set a visibility timeout longer than the slowest job, and send failed jobs to a dead-letter queue after five attempts.
- Do not put large payloads in a message. Put the id in the message and load the record in the worker.
- A job that calls a payment provider must record the provider's reference before it does anything else with the result.
- Keep workers stateless. Anything a job needs to remember goes in the database, not in memory.
- Alert on queue age, not queue length. A long queue that drains quickly is fine, and a short queue that is stuck is not.

## Payments and invoices

- Never compute tax in the interface. The tax service is the only source of tax amounts, and the interface only displays them.
- An invoice is immutable once it is issued. Corrections are credit notes, and a credit note always points at the original invoice.
- Round half up to the cent at the line level, never at the total. Keep the rounding rule in one function with tests.
- Currency is always stored next to the amount. Do not add or compare amounts without checking that the currencies match.
- Webhooks from the payment provider can arrive twice or out of order. Store the event id and ignore duplicates.
- Refunds go through the refund service. Do not issue a refund by calling the provider directly from a script.
- When a payment fails, show the customer one clear next step. Do not show the raw error from the provider.

## Working with the repository

- Run the formatter before you commit. Do not mix formatting changes with logic changes in the same commit.
- Do not edit generated files by hand. Change the schema or the template and run the generator, then commit both.
- Keep scripts in the scripts folder, make them idempotent, and add a one-line usage comment at the top.
- Do not leave commented-out code in a pull request. The history keeps it, and a reader should not have to guess if it matters.
- Delete a dead feature flag and its code in the same pull request that removes the last use of it.
- Large binary files do not belong in the repository. Link to the storage bucket and describe how to fetch them.
- When you find a problem outside the task, write it down in the pull request description or an issue. Do not fix it silently in the same change.
- Before you declare a task done, re-read the original request and check each part against what you changed.

## Incidents

- During an incident, restore service first and find the cause second. Roll back, turn off the flag, or scale up before you debug.
- Post short updates in the incident channel every fifteen minutes, even when the update is that nothing has changed.
- After an incident, write a blameless review within three days. Focus on what the system allowed, not on who made the change.
- Every review ends with action items that have an owner and a due date, or it is not finished.
- When the same alert fires twice in a week, fix the cause or change the alert. Do not mute it.

## Data and analytics

- Event names are snake_case verbs in the past tense, such as invoice_paid. Do not rename an event that a dashboard already uses.
- Never send personal data to the analytics tool. Send the account id and the plan, and leave names and email addresses out.
- A new metric needs a definition in the metrics doc, with the exact query, before anyone puts it on a slide.
- Backfills run in batches with a pause between them, and they report progress, so they can be stopped and resumed.
- Do not join on a free-text column. If the data has no stable key, add one before you build on it.
- When two numbers disagree, find the difference in definitions before you decide which one is wrong.
- Export files are written to the private bucket with an expiring link. Never attach an export to a ticket or a chat message.

## Mobile app

- Support the two most recent major versions of each operating system, and test on one older device with a small screen.
- Never block the main thread with network or disk work. Show cached content first, then refresh in the background.
- Handle the offline case on every screen that loads data, with a message that tells the person what still works.
- Ask for a permission at the moment it is needed, and explain why in one sentence before the system dialog appears.
- Keep the app size in check. Do not add a library for one function, and compress images before they are bundled.
- Store tokens in the secure keychain, never in plain preferences, and clear them on sign out.

## Accessibility

- Every image that carries meaning needs alt text that says what it shows. Decorative images get an empty alt attribute.
- Do not rely on colour alone to show a state. Pair it with text or an icon, and check the contrast ratio is at least 4.5 to 1.
- Forms need visible labels tied to their inputs. A placeholder is not a label, and it disappears when the person starts to type.
- Support zoom to two hundred percent without sideways scrolling, and try every new screen with the platform screen reader once before it ships.
- Return focus to the button that opened a dialog when it closes, so keyboard users keep their place.
