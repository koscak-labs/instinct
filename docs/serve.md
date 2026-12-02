# instinct serve: MCP over HTTP, local only (prototype)

`instinct serve` exposes the same MCP tools as `instinct mcp`, over MCP Streamable HTTP (spec 2025-06-18), on the loopback interface only. It exists to let a local client that speaks HTTP reach your bank. It is a prototype.

**Local use only.** In this version the server binds the IPv4 loopback address and refuses every other one (`--host` accepts only the loopback address itself). Do not put it behind a tunnel, a reverse proxy or a port forward. Reaching Instinct from a phone app needs a public endpoint, and that needs the design in [docs/remote-helix.md](remote-helix.md) to be reviewed first. This prototype does not implement that design: there is no TLS, no per-client credentials, no rate limit and no audit log.

## Start

```sh
instinct serve --init-key          # creates <data dir>/serve.key (mode 0600) and prints the key once
instinct serve                     # read-only, default port 8787
instinct serve --port 9000 --allow-write
```

On start the server prints one line, `instinct serve: listening on <URL> (read-only)` or `(writes allowed)`. `<URL>` ends in `/mcp`, the only path.

`<data dir>` is the folder of the bank (`~/.local/share/instinct` by default, or the folder of `--store` / `INSTINCT_STORE`). `--init-key` never overwrites: delete `serve.key` to rotate. Without a key file the server refuses to start, and it refuses a key file that other users can read. `--port 0` picks a free port.

## Request

```sh
curl -s "$URL" \
  -H "x-api-key: $(cat ~/.local/share/instinct/serve.key)" \
  -H 'content-type: application/json' \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"instinct_recall","arguments":{"q":"pytest hangs on teardown"}}}'
```

| Request | Answer |
|---|---|
| `POST /mcp`, a JSON-RPC request | 200, `application/json`, the same reply line `instinct mcp` prints |
| `POST /mcp`, a notification or a response | 202, no body |
| `GET /mcp`, `DELETE /mcp` | 405 (no server-initiated stream, no sessions) |
| other path | 404 |
| missing or wrong `x-api-key` | 401 |
| `Origin` present and not on the allowlist | 403 |
| `MCP-Protocol-Version` present and not `2025-06-18`, `2025-03-26` or `2024-11-05` | 400 (absent is accepted) |
| body over 1 MiB | 413, answered from the headers without reading the body |
| head over 16 KiB | 431 |
| body that is not JSON, or a JSON array (batching was removed from the transport) | 400 |
| slow client (15 s for the whole request) | 408 |
| more than 8 connections at once | 503 |

The key is compared in constant time. The server is stateless: it issues no `Mcp-Session-Id`, and each connection carries one request.

**Origin.** A request with no `Origin` header (a script, a server-to-server client) is allowed. A request with one must name an https origin listed in `<data dir>/serve.origins`, one bare origin per line (`https://host[:port]`, no path, `#` comments). With no file, every request that carries an `Origin` gets 403.

## Read-only by default

`instinct_bank` and `instinct_feedback` change the bank. Without `--allow-write`, `tools/list` leaves them out and `tools/call` on them returns a tool error (`isError: true`) naming the flag. `instinct_recall`, `instinct_list`, `instinct_guide` and `instinct_check` stay. Recall still writes its local usage telemetry (the same receipts the stdio server writes), not the bank.

## How it is built

The tools are not reimplemented. `src/main.rs` has one function, `mcp_message`, that takes one JSON-RPC line and returns the reply line; the stdio loop and the HTTP server both call it, and a test checks that `initialize`, `tools/list` and a recall return byte-identical replies on both transports for the same bank.

The HTTP framing (request-head parsing, the admit decision, the constant-time compare, the origin rule, response framing) is a Helix module, [src/serve_http.hlx](../src/serve_http.hlx), exported to `src/serve_http.rs` with the pinned compiler and `rustfmt` and checked in `docs/helix-exports.sha256`. [src/serve.rs](../src/serve.rs) is Rust: the listener, the threads, the socket deadlines and the key file. Helix has no sockets, threads or timeouts to express those.

## Limits of the prototype

- One request per connection, `Connection: close`; no keep-alive, no streaming (SSE), no resumability.
- Requests are handled one at a time against the bank (a shared index behind a lock); connections are read in parallel.
- A client that sends a body larger than the cap may see the connection reset before it reads the 413.
- On Windows the key file has no 0600 mode; protect the data folder with its ACL.
- The `Host` header is not checked. The loopback bind plus the key plus the Origin rule are the protections.

## Test

```sh
cargo test --locked --offline --test serve
cargo test --release --test serve -- --ignored --nocapture   # recall latency at 2,000 lessons
```
