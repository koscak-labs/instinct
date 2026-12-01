# Project lessons

## Pin the lockfile on release builds
- When: A release build or CI compile resolves dependencies
- Found: Cargo quietly picked a newer transitive crate and the binary changed between two runs of the same commit
- How: Pass --locked to every cargo build and test command and commit Cargo.lock
- Evidence: Two builds a day apart gave different checksums until --locked was added
- Reconsider: A library that deliberately ships no lockfile can skip this

## Warm the registry before going offline
- When: The build host has no network access
- Found: Cargo tried to refresh the index and hung for minutes before failing
- How: Fetch once on a connected machine, then build with --offline or from a vendored directory
- Evidence: The air-gapped runner compiled in 40 seconds after vendoring

## Thin LTO on small runners
- When: The linker is killed with signal 9 on a small CI runner
- Found: Full LTO needed more than 6 GB of memory and the kernel killed the linker
- How: Use lto = "thin" and codegen-units = 16 in the CI profile and keep full LTO for release tags
- Evidence: Peak memory dropped from 6.4 GB to 2.1 GB in the job summary
- Reconsider: If runners get more memory, retest full LTO

## Clear incremental state after branch hops
- When: A rebuild reports a symbol that no longer exists in the source
- Found: The incremental cache was left stale after switching branches
- How: Delete target/debug/incremental and rebuild before debugging the code
- Evidence: Error vanished after one clean of the incremental folder

## Pin the Node version in the repo
- When: The JavaScript package step fails with unsupported engine errors on the runner
- Found: The runner image shipped an older Node than package.json engines asks for
- How: Commit an .nvmrc and run a setup step that reads it
- Evidence: Step passed on every runner after the pin

## Copy manifests before sources in Dockerfiles
- When: A container image build reinstalls every dependency on each commit
- Found: COPY . . ran before the dependency manifest, so the cache layer was invalidated by any file change
- How: Copy the manifest and lockfile first, install, then copy the rest of the sources
- Evidence: Image build time fell from nine minutes to ninety seconds on source-only changes

## Build each crate alone as well
- When: A crate compiles inside the workspace but fails when built by itself
- Found: Feature unification in the workspace enabled a feature the crate did not declare
- How: Add a CI job that builds every member with --no-default-features and with defaults
- Evidence: Two members were missing a feature declaration

## Name the linker for cross targets
- When: A build for aarch64 from an x86 host fails at link time with missing libc symbols
- Found: Cargo used the host linker for the foreign target
- How: Set the target linker in .cargo/config.toml and install the matching cross toolchain
- Evidence: Link step passed after setting aarch64-linux-gnu-gcc

## Fix archive timestamps
- When: Two builds of the same commit produce archives with different hashes
- Found: File modification times were embedded in the archive
- How: Export SOURCE_DATE_EPOCH from the commit time before packaging
- Evidence: Hashes matched across three machines after the change

## Build wheels in a manylinux image
- When: A Python wheel imports locally but fails on the server with a GLIBC version error
- Found: The wheel was built on a newer distribution than the server runs
- How: Build inside a manylinux container and run auditwheel before upload
- Evidence: Server import worked with the manylinux wheel

## Keep vendor and go.mod in sync
- When: go build uses a different module version than go.mod lists
- Found: The vendor directory was older than the module file
- How: Run go mod vendor after every dependency change and build with -mod=vendor in CI
- Evidence: Diff of vendor showed the stale module

## Cap the Gradle daemon on shared agents
- When: Android compile jobs eat all memory and slow down other jobs on one agent
- Found: Every job started its own long-lived Gradle daemon
- How: Use --no-daemon in CI and set org.gradle.jvmargs to a fixed heap
- Evidence: Agent memory stayed under 70 percent with four parallel jobs

## Upload source maps before the bundle
- When: Production stack traces show minified names
- Found: Source maps were generated but never uploaded to the error tracker
- How: Upload maps in the release step and only then publish the bundle
- Evidence: First trace after the change pointed at the original file and line

## Benchmark only in release mode
- When: A benchmark is ten times slower than last week
- Found: The run used the debug profile with assertions on
- How: Always run benchmarks with --release and record the profile in the output header
- Evidence: Same code ran 11 times faster in release

## Deny warnings only in CI
- When: New warnings after a toolchain upgrade block every merge
- Found: The code carried deny(warnings), so every compiler release became a breaking change
- How: Remove it from source and set RUSTFLAGS=-D warnings in the CI job only
- Evidence: Local builds stayed green after upgrade, CI still caught new warnings

## Run date tests in UTC
- When: A date test passes locally but fails on CI in the evening
- Found: The laptop used local time while CI runs UTC, so the day boundary differed
- How: Set TZ=UTC in the test runner and construct dates explicitly
- Evidence: Failure reproduced locally with TZ=Pacific/Auckland

## Bind test servers to port zero
- When: Integration tests fail with address already in use
- Found: Parallel tests all tried to open fixed port 8080
- How: Bind to port 0 and read the assigned port from the listener
- Evidence: Zero collisions over 200 parallel runs

## Poll instead of sleeping
- When: A test fails once in fifty runs on a loaded machine
- Found: A fixed sleep was shorter than the worker needed under load
- How: Poll for the expected condition with a timeout of several seconds
- Evidence: Failure rate dropped to zero in 500 runs

## Isolate database state per test
- When: Tests pass alone but fail when run together
- Found: Rows left behind by one test were visible to another
- How: Wrap each test in a transaction that rolls back, or give it a unique schema
- Evidence: Order of tests no longer mattered

## Normalize snapshots
- When: Snapshot tests fail on every dependency bump
- Found: Snapshots contained version strings and timestamps
- How: Strip versions and times before comparing, keep the rest of the snapshot
- Evidence: Bumps stopped touching snapshot files

## Shuffle test order in CI
- When: A test only fails if it runs after another specific test
- Found: A global singleton kept state between tests
- How: Reset the singleton in setup and run the suite with a random order flag nightly
- Evidence: Shuffled run found the leaking test in one pass

## Inject a clock into retry code
- When: Tests for retry and backoff logic take minutes to finish
- Found: The code used real sleeps between attempts
- How: Pass a clock or sleeper object and use a fake one in tests
- Evidence: Suite went from four minutes to under a second

## Compare floats with a tolerance
- When: A numeric test differs in the last digit only on arm machines
- Found: Fused multiply-add changed rounding
- How: Compare within a relative tolerance of 1e-9
- Evidence: Test passed on both architectures

## Join paths with the library
- When: Tests fail only on the Windows runner
- Found: Paths were built with hard-coded forward slashes
- How: Use the path join helper and compare normalized paths
- Evidence: Windows job turned green

## Exclude generated code from coverage
- When: Coverage drops after a refactor although tests did not change
- Found: Generated bindings counted as uncovered lines
- How: Exclude the generated directory in the coverage config
- Evidence: Percentage returned to the earlier value

## Give each test a timeout
- When: The test job hits the global timeout with no output
- Found: One test waited on a channel that was never closed
- How: Set a per-test timeout of 60 seconds so the hung test is named
- Evidence: The hung test was named in the log within a minute

## Print the seed of randomized tests
- When: A property test fails once and nobody can replay it
- Found: The random seed was not logged
- How: Log the seed at start and accept it from an environment variable
- Evidence: Failing case replayed from the logged seed on the first try

## Record network fixtures
- When: Unit tests fail on an offline machine
- Found: The tests called a live third-party API
- How: Replay recorded responses from fixture files and keep one opt-in live test
- Evidence: Suite passed on a plane

## Guard temporary directories
- When: The build agent disk fills over several weeks
- Found: Tests created temp directories and never removed them
- How: Use a scoped temp directory type that deletes on drop
- Evidence: Agent disk usage became flat

## Give headless browsers shared memory
- When: A UI test crashes at browser launch inside a container
- Found: The default shared memory mount was 64 MB and the sandbox needs extra privileges
- How: Mount a larger /dev/shm and pass --no-sandbox only inside the container
- Evidence: Launch crash disappeared

## Key caches on the lockfile hash
- When: The CI dependency cache never hits
- Found: The cache key contained the run id, so every run made a new key
- How: Use a key made from the lockfile hash with a restore prefix
- Evidence: Hit rate went from 0 to 94 percent

## Keep fork pull requests secret free
- When: A pull request from a fork fails because a token is missing
- Found: Repository secrets are not exposed to forks
- How: Run only unit tests on forks and run secret-dependent jobs after a maintainer approves
- Evidence: Fork contributors saw green unit checks

## Update branch protection after renaming jobs
- When: A pull request cannot merge and waits for a status that never arrives
- Found: A job was renamed but branch protection still required the old name
- How: Edit the required check list in the same change that renames the job
- Evidence: Merge unblocked after the list was updated

## Trim the pull request matrix
- When: CI queue time keeps growing
- Found: The matrix ran three operating systems against five language versions on every push
- How: Run one combination on pull requests and the full matrix nightly
- Evidence: Median queue time fell from 18 to 4 minutes

## Pin workflow steps by commit
- When: A CI workflow changes behavior although nobody edited the repository
- Found: A third-party step was referenced by a moving tag
- How: Reference the step by full commit hash and let the bot propose updates
- Evidence: Behavior became repeatable week to week

## Shorten artifact retention
- When: The storage bill jumps after a month
- Found: Build artifacts were kept for ninety days
- How: Set retention to seven days except for release assets
- Evidence: Storage use dropped by 80 percent

## Cancel superseded runs
- When: Two pushes in a row both run the full pipeline
- Found: No concurrency group was configured
- How: Add a concurrency group per branch with cancel-in-progress, but never on the main branch
- Evidence: Runner minutes fell by a third

## Fetch tags in CI
- When: A version script prints 0.0.0 on CI
- Found: The shallow checkout had no tags or history
- How: Set fetch depth to zero or fetch tags explicitly before the version step
- Evidence: Version matched the tag after the change

## Lint before tests
- When: Developers wait twenty minutes to hear about a formatting error
- Found: The lint job ran after the long test job
- How: Run format and lint first and let tests depend on them
- Evidence: Formatting failures reported in 40 seconds

## Prune container leftovers on self-hosted runners
- When: Jobs fail with no space left on device on a self-hosted runner
- Found: Old images and stopped containers piled up
- How: Run a nightly prune job and alert at 80 percent disk
- Evidence: No disk failures in the next month

## Set job timeouts
- When: A stuck job blocks a runner for hours
- Found: The platform default timeout is six hours
- How: Set timeout-minutes to 30 on every job
- Evidence: Hung jobs were killed and reported in half an hour
- Reconsider: Raise it for the nightly soak job

## Group dependency bot updates
- When: The dependency bot opens a dozen pull requests every week
- Found: Each package got its own pull request
- How: Group minor and patch updates into one weekly pull request
- Evidence: Review load fell from twelve pull requests to one

## Aggregate job for required checks
- When: A documentation-only change merged without any tests running
- Found: A path filter skipped the required job, so it never reported
- How: Add a final job that always runs, depends on the rest, and is the only required check
- Evidence: Skipped runs now report success explicitly

## Quarantine flaky tests
- When: The team reruns red builds until they turn green
- Found: Blanket retries hid real failures
- How: Move known flaky tests to a quarantine list with a ticket and no automatic retry
- Evidence: Real failures stopped being rerun away

## List tool needs in a bootstrap script
- When: A script works in CI but fails on a new laptop
- Found: The CI image had jq preinstalled and nobody wrote that down
- How: Keep a bootstrap script that checks for every required tool and prints what is missing
- Evidence: New hire ran the script and fixed setup in ten minutes

## Keep pull requests under 400 lines
- When: A pull request exceeds 400 changed lines
- Found: Reviewers skim large diffs and miss defects
- How: Split by behavior: a pure refactor first, the behavior change second
- Evidence: Review comments per line rose after splitting
- Reconsider: Mechanical renames may be exempt

## Say why in commit messages
- When: A commit message only says fix bug
- Found: Later bisecting could not tell what the change was for
- How: Write the symptom, the cause and the chosen fix in the body
- Evidence: Bisect landed on a commit that explained itself

## Avoid bare boolean arguments
- When: A call site passes true or false with no hint of meaning
- Found: Readers guessed the flag and one reviewer guessed wrong
- How: Use an enum or a named options object
- Evidence: Call sites read without opening the definition

## Do not swallow errors
- When: A catch block logs a message and carries on
- Found: The failure surfaced hours later far from its cause
- How: Return or rethrow the error with context, handle it only where a decision exists
- Evidence: Incident trace pointed straight at the failing call

## Require an issue for each TODO
- When: A TODO comment appears in a diff
- Found: Such comments were never picked up
- How: Ask for a tracker link in the comment or remove it
- Evidence: Open TODO count fell by half in a quarter

## Review migrations for rollback
- When: A diff includes a database schema migration
- Found: Nobody had checked how to undo it or how long it locks the table
- How: Ask for a down migration, the expected lock time and the order against the code deploy
- Evidence: One migration was rewritten to avoid a long lock

## Run a semver check on public API changes
- When: A function signature changes in a published library
- Found: Downstream crates stopped compiling after a minor release
- How: Run the semver checking tool and record the change in the changelog
- Evidence: Tool flagged a removed method before release

## Search by string before deleting
- When: A reviewer asks to delete a helper nothing seems to call
- Found: It was loaded by name through a plugin table
- How: Grep for the name as a string and check config files before removal
- Evidence: Plugin table entry found for the helper

## Failing test first for fixes
- When: A bug-fix pull request has no test
- Found: The same bug returned two releases later
- How: Write a test that fails without the fix and include it in the same change
- Evidence: Regression caught by the test within a week

## Respond to reviews quickly
- When: Pull requests wait more than a day for a first look
- Found: Authors lose context and switch tasks
- How: First response within four hours, ping a pair when busy
- Evidence: Median merge time fell from three days to one

## Vet new dependencies
- When: A pull request adds a new third-party dependency
- Found: License, size and upkeep were never checked
- How: Record the license, maintainer activity and transitive count in the description
- Evidence: One candidate was dropped for an incompatible license

## Log selected fields only
- When: A diff adds a log line that prints a whole request object
- Found: Tokens and personal data ended up in log storage
- How: Log chosen fields by name and redact the rest
- Evidence: Log scan found no tokens after the change

## Fail on missing required config
- When: A new configuration option is added
- Found: Production silently ran with the default
- How: Document the default, and make required options stop startup when absent
- Evidence: Staging caught a missing value at boot

## Rename in its own commit
- When: A file is renamed and edited in the same commit
- Found: Blame and history lost track of the file
- How: Commit the rename alone, then the edit
- Evidence: Blame followed the file through the rename

## Read your own diff first
- When: Opening a pull request
- Found: Debug prints and stray files were left in about one in five
- How: Read the diff in the review tool before requesting reviewers
- Evidence: Fewer nit comments in following weeks

## Mark generated files
- When: A diff contains generated code
- Found: Reviewers spent time reading machine output
- How: Mark generated paths in gitattributes and review the generator input instead
- Evidence: Review time per pull request dropped

## Ask for numbers on speed claims
- When: A pull request claims a performance improvement
- Found: There were no measurements and the change was neutral
- How: Request before and after benchmark output in the description
- Evidence: One claimed gain turned out to be noise

## Canary new versions
- When: Rolling out a new service version to everyone at once
- Found: A bad build reached all users before anyone noticed
- How: Send five percent of traffic first and watch error rate for fifteen minutes
- Evidence: Canary stopped a bad release at five percent

## Additive migration before code
- When: A release adds a column that the new code reads
- Found: Code shipped before the migration and queries failed
- How: Run the additive migration first, deploy code after, drop old columns in a later release
- Evidence: No errors across the next three schema releases

## Ship features dark
- When: A large feature is ready to merge
- Found: Merging it exposed users immediately
- How: Hide it behind a flag that defaults to off and enable it gradually
- Evidence: Feature enabled for staff first and caught two defects

## Write the rollback command down
- When: A deploy has no recorded way back
- Found: The on-call engineer improvised under pressure
- How: Put the exact rollback command in the release note before starting
- Evidence: Rollback took two minutes on the next bad release

## Probe readiness with real dependencies
- When: The load balancer sends traffic to a pod that is still warming up
- Found: The probe only checked that the process was alive
- How: Probe a path that touches the database and caches
- Evidence: First requests stopped failing after rollouts

## Diff environment manifests
- When: Staging works and production fails with a missing variable
- Found: A variable was added to staging only
- How: Diff the environment manifests of both before each release
- Evidence: The diff showed the missing variable

## Lower DNS TTL ahead of cutover
- When: Moving a hostname to new servers
- Found: Clients kept the old address for hours
- How: Lower the TTL a day before the switch and raise it afterward
- Evidence: Traffic moved within minutes

## Alert on certificate expiry
- When: HTTPS errors start suddenly at a round hour
- Found: A certificate expired unnoticed
- How: Alert thirty days before expiry and renew automatically
- Evidence: Expiry alert fired weeks ahead on the next certificate

## Deploy by image digest
- When: A deploy pulls an unexpected container image
- Found: The latest tag moved
- How: Reference images by digest and record it in the release note
- Evidence: Same digest ran in staging and production

## Overlap secret rotation
- When: Replacing an API credential that running instances use
- Found: Old instances failed the moment the key changed
- How: Make both keys valid for an overlap window, roll instances, then revoke the old one
- Evidence: Rotation finished with no failed requests

## Drain queues on shutdown
- When: Workers are stopped in the middle of a deploy
- Found: In-flight jobs were lost
- How: Stop consuming, wait for running jobs to finish, then terminate
- Evidence: No lost jobs in the next ten deploys

## Handle SIGTERM gracefully
- When: A service restart drops open connections
- Found: The process exited immediately on the signal
- How: Catch SIGTERM, stop accepting, finish active requests, then exit
- Evidence: Restarts showed zero dropped requests

## Smoke test the public URL
- When: A deploy finishes green but the landing page is broken
- Found: The pipeline only checked that the process started
- How: Run a smoke test against the public address after deploy
- Evidence: Smoke test caught a broken template at once

## Bump the version with the change
- When: A release tag is created
- Found: The manifest still carried the old version
- How: Bump the version in the same commit that is tagged
- Evidence: Tag and manifest agreed on the next release

## Hash asset names and purge the index
- When: Users still see the old JavaScript after a deploy
- Found: The CDN served a cached bundle and cached index page
- How: Use content-hashed file names and purge the index page on release
- Evidence: Fresh bundle visible within a minute

## Snapshot before backfills
- When: A data backfill is about to run on production
- Found: A previous run damaged rows and nothing could restore them
- How: Take a snapshot first and run the job in small batches that can be stopped
- Evidence: Batched run was halted at batch 3 and repaired

## Reset log level after incidents
- When: A server disk fills after a deploy
- Found: Debug logging was left on and rotation was missing
- How: Restore the normal log level and set size-based rotation
- Evidence: Disk use became flat

## Set memory requests and limits
- When: Pods get killed for memory after a release
- Found: No limits were set and a leak went unnoticed
- How: Set requests and limits and watch resident memory during the canary
- Evidence: Leak found during canary before full rollout

