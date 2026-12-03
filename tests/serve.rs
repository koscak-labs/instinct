//! `instinct serve`: MCP over HTTP on 127.0.0.1. Every test starts the real binary on an ephemeral loopback port.
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};

const INIT: &str = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}"#;
const LIST: &str = r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#;
const RECALL: &str = r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"instinct_recall","arguments":{"q":"pytest hangs on teardown"}}}"#;
const BANK: &str = r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"instinct_bank","arguments":{"title":"Over HTTP","when":"the nightly export stalls at 90 percent","found":"a lock file survives a crash","how":"remove the stale lock","evidence":"export finishes in 12s"}}}"#;
const ORIGIN: &str = "https://claude.example";

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_instinct")
}

fn uniq() -> u32 {
    static N: AtomicU32 = AtomicU32::new(0);
    N.fetch_add(1, Ordering::SeqCst)
}

/// A fresh data dir holding a bank with one lesson, plus the key and the origin allowlist.
fn home(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("instinct-serve-{}-{}-{name}", std::process::id(), uniq()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let ok = cmd(&d, &["bank", "--title", "Teardown hang", "--when", "pytest hangs on teardown", "--found", "a fixture holds a socket", "--how", "close the socket in the fixture finalizer", "--evidence", "suite passes in 4s"]).status().unwrap();
    assert!(ok.success());
    std::fs::write(d.join("serve.origins"), format!("# allowed browser origins\n{ORIGIN}\n")).unwrap();
    d
}

fn cmd(home: &Path, args: &[&str]) -> Command {
    let mut c = Command::new(bin());
    c.args(args)
        .arg("--store")
        .arg(home.join("bank.hxdb"))
        .env_remove("INSTINCT_STORE")
        .env("INSTINCT_TELEMETRY_DIR", home.join("telemetry"))
        .env("HOME", home)
        .current_dir(home);
    c
}

fn init_key(home: &Path) -> String {
    let o = cmd(home, &["serve", "--init-key"]).output().unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8(o.stdout).unwrap().trim().to_string()
}

struct Server {
    child: Child,
    port: u16,
    key: String,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn start(home: &Path, extra: &[&str]) -> Server {
    let key = if home.join("serve.key").exists() { std::fs::read_to_string(home.join("serve.key")).unwrap().trim().to_string() } else { init_key(home) };
    let mut args = vec!["serve", "--port", "0"];
    args.extend_from_slice(extra);
    let mut child = cmd(home, &args).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
    let mut line = String::new();
    BufReader::new(child.stdout.take().unwrap()).read_line(&mut line).unwrap();
    // "instinct serve: listening on http://127.0.0.1:PORT/mcp (read-only)"
    let addr = line.split("http://").nth(1).unwrap_or_else(|| panic!("no listening line: {line:?}"));
    assert!(addr.starts_with("127.0.0.1:"), "{line}");
    let port = addr["127.0.0.1:".len()..].split('/').next().unwrap().parse().unwrap();
    Server { child, port, key }
}

/// One raw HTTP request; returns (status, body).
fn raw(port: u16, request: &[u8]) -> (u16, String) {
    let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
    s.set_read_timeout(Some(std::time::Duration::from_secs(20))).unwrap();
    s.write_all(request).unwrap();
    let mut reply = Vec::new();
    let _ = s.read_to_end(&mut reply);
    let text = String::from_utf8_lossy(&reply).into_owned();
    let status = text.split(' ').nth(1).and_then(|c| c.parse().ok()).unwrap_or_else(|| panic!("no status in {text:?}"));
    (status, text.split("\r\n\r\n").nth(1).unwrap_or("").to_string())
}

fn request(method: &str, headers: &[(&str, &str)], body: &str) -> Vec<u8> {
    let mut r = format!("{method} /mcp HTTP/1.1\r\nHost: 127.0.0.1\r\n");
    for (k, v) in headers {
        r.push_str(&format!("{k}: {v}\r\n"));
    }
    if method == "POST" && !headers.iter().any(|(k, _)| k.eq_ignore_ascii_case("content-length")) {
        r.push_str(&format!("Content-Length: {}\r\n", body.len()));
    }
    r.push_str("\r\n");
    r.push_str(body);
    r.into_bytes()
}

fn post(srv: &Server, body: &str) -> (u16, String) {
    raw(srv.port, &request("POST", &[("x-api-key", &srv.key), ("content-type", "application/json")], body))
}

/// The same requests through `instinct mcp` on stdio; one reply line per request that has an id.
fn stdio(home: &Path, requests: &[&str]) -> Vec<String> {
    let mut child = cmd(home, &["mcp"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut reader = BufReader::new(child.stdout.take().unwrap());
    let mut replies = Vec::new();
    for r in requests {
        writeln!(stdin, "{r}").unwrap();
        stdin.flush().unwrap();
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        replies.push(line.trim_end().to_string());
    }
    drop(stdin);
    child.wait().unwrap();
    replies
}

#[test]
fn initialize_tools_list_and_recall_match_stdio() {
    let h = home("parity");
    let srv = start(&h, &["--allow-write"]);
    let want = stdio(&h, &[INIT, LIST, RECALL]);
    for (req, expect) in [INIT, LIST, RECALL].into_iter().zip(&want) {
        let (status, body) = post(&srv, req);
        assert_eq!(status, 200, "{body}");
        assert_eq!(&body, expect);
    }
    assert!(want[2].contains("Teardown hang"), "{}", want[2]);
}

#[test]
fn read_only_server_lists_only_read_tools() {
    let h = home("readonly-list");
    let srv = start(&h, &[]);
    let (status, body) = post(&srv, LIST);
    assert_eq!(status, 200);
    for gone in ["instinct_bank", "instinct_feedback", "instinct_default"] {
        assert!(!body.contains(gone), "{body}");
    }
    for kept in ["instinct_recall", "instinct_list", "instinct_guide", "instinct_check"] {
        assert!(body.contains(kept), "{body}");
    }
}

#[test]
fn missing_or_wrong_key_is_401() {
    let h = home("auth");
    let srv = start(&h, &[]);
    assert_eq!(raw(srv.port, &request("POST", &[], INIT)).0, 401);
    assert_eq!(raw(srv.port, &request("POST", &[("x-api-key", "wrong")], INIT)).0, 401);
    let flipped = if srv.key.ends_with('0') { '1' } else { '0' };
    let almost = format!("{}{flipped}", &srv.key[..srv.key.len() - 1]);
    assert_eq!(raw(srv.port, &request("POST", &[("x-api-key", &almost)], INIT)).0, 401);
    assert_eq!(post(&srv, INIT).0, 200);
}

#[test]
fn bad_origin_is_403_and_allowed_or_absent_is_fine() {
    let h = home("origin");
    let srv = start(&h, &[]);
    let with = |origin: &str| raw(srv.port, &request("POST", &[("x-api-key", &srv.key), ("origin", origin)], INIT)).0;
    assert_eq!(with("http://claude.example"), 403, "plain http is never allowed");
    assert_eq!(with("https://evil.example"), 403);
    assert_eq!(with("null"), 403);
    assert_eq!(with("https://claude.example/"), 403, "an origin has no path");
    assert_eq!(with(ORIGIN), 200);
    assert_eq!(post(&srv, INIT).0, 200, "no Origin header (server-to-server) is allowed");
}

#[test]
fn oversize_body_is_413_and_oversize_head_is_431() {
    let h = home("caps");
    let srv = start(&h, &[]);
    let big = request("POST", &[("x-api-key", &srv.key), ("content-length", &(1024 * 1024 + 1).to_string())], "");
    assert_eq!(raw(srv.port, &big).0, 413);
    let exact = format!("{{\"jsonrpc\":\"2.0\",\"method\":\"notifications/x\",\"params\":{{\"pad\":\"{}\"}}}}", "a".repeat(1024 * 1024 - 64));
    assert!(exact.len() <= 1024 * 1024);
    assert_eq!(post(&srv, &exact).0, 202, "a body at the cap is accepted");
    let fat = request("POST", &[("x-api-key", &srv.key), ("x-pad", &"p".repeat(17 * 1024))], INIT);
    assert_eq!(raw(srv.port, &fat).0, 431);
}

#[test]
fn get_and_delete_are_405() {
    let h = home("methods");
    let srv = start(&h, &[]);
    for method in ["GET", "DELETE"] {
        let (status, _) = raw(srv.port, &request(method, &[("x-api-key", &srv.key)], ""));
        assert_eq!(status, 405, "{method}");
    }
    let (status, _) = raw(srv.port, b"GET /other HTTP/1.1\r\nHost: x\r\n\r\n");
    assert_eq!(status, 404);
}

#[test]
fn notifications_and_responses_are_202_with_no_body() {
    let h = home("notify");
    let srv = start(&h, &[]);
    let (status, body) = post(&srv, r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#);
    assert_eq!((status, body.as_str()), (202, ""));
    let (status, body) = post(&srv, r#"{"jsonrpc":"2.0","id":9,"result":{}}"#);
    assert_eq!((status, body.as_str()), (202, ""));
}

#[test]
fn protocol_version_header_is_checked_and_may_be_absent() {
    let h = home("version");
    let srv = start(&h, &[]);
    let with = |v: &str| raw(srv.port, &request("POST", &[("x-api-key", &srv.key), ("mcp-protocol-version", v)], LIST)).0;
    assert_eq!(with("2025-06-18"), 200);
    assert_eq!(with("1999-01-01"), 400);
    assert_eq!(with(""), 400);
    assert_eq!(post(&srv, INIT).0, 200);
}

#[test]
fn bad_json_and_batches_are_400() {
    let h = home("json");
    let srv = start(&h, &[]);
    assert_eq!(post(&srv, "{nope").0, 400);
    assert_eq!(post(&srv, &format!("[{INIT}]")).0, 400);
}

#[test]
fn write_tools_are_refused_without_allow_write_and_work_with_it() {
    let h = home("write");
    {
        let srv = start(&h, &[]);
        let (status, body) = post(&srv, BANK);
        assert_eq!(status, 200);
        assert!(body.contains("\"isError\":true") && body.contains("--allow-write"), "{body}");
        let fb = r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"instinct_feedback","arguments":{"id":"x","paid_off":true}}}"#;
        assert!(post(&srv, fb).1.contains("\"isError\":true"));
        let default = r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"instinct_default","arguments":{"id":"x","project":"desk","clear":true}}}"#;
        assert!(post(&srv, default).1.contains("--allow-write"));
        let (_, found) = post(&srv, &RECALL.replace("pytest hangs on teardown", "nightly export stalls lock file"));
        assert!(!found.contains("Over HTTP"), "nothing may have been banked: {found}");
    }
    let srv = start(&h, &["--allow-write"]);
    let (status, body) = post(&srv, BANK);
    assert_eq!(status, 200);
    assert!(body.contains("\"isError\":false"), "{body}");
    let (_, found) = post(&srv, &RECALL.replace("pytest hangs on teardown", "nightly export stalls lock file"));
    assert!(found.contains("Over HTTP"), "{found}");
}

#[test]
fn refuses_to_start_without_a_key() {
    let h = home("nokey");
    let o = cmd(&h, &["serve", "--port", "0"]).output().unwrap();
    assert!(!o.status.success());
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.contains("--init-key"), "{err}");
    assert!(o.stdout.is_empty(), "it must not have started listening");
}

#[test]
fn key_file_is_private_printed_once_and_never_overwritten() {
    let h = home("keyfile");
    let key = init_key(&h);
    assert_eq!(key.len(), 64);
    assert_eq!(std::fs::read_to_string(h.join("serve.key")).unwrap().trim(), key);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(std::fs::metadata(h.join("serve.key")).unwrap().permissions().mode() & 0o777, 0o600);
        std::fs::set_permissions(h.join("serve.key"), std::fs::Permissions::from_mode(0o644)).unwrap();
        let o = cmd(&h, &["serve", "--port", "0"]).output().unwrap();
        assert!(!o.status.success(), "a key readable by others is refused");
        std::fs::set_permissions(h.join("serve.key"), std::fs::Permissions::from_mode(0o600)).unwrap();
    }
    let again = cmd(&h, &["serve", "--init-key"]).output().unwrap();
    assert!(!again.status.success());
    assert_eq!(std::fs::read_to_string(h.join("serve.key")).unwrap().trim(), key);
}

#[test]
fn no_non_loopback_bind() {
    let h = home("loopback");
    init_key(&h);
    for host in ["0.0.0.0", "::", "::1", "localhost", "192.168.1.5", "example.com"] {
        let o = cmd(&h, &["serve", "--port", "0", "--host", host]).output().unwrap();
        assert!(!o.status.success(), "{host} must be refused");
        assert!(o.stdout.is_empty(), "{host}: it must not have started listening");
        assert!(String::from_utf8_lossy(&o.stderr).contains("127.0.0.1 only"), "{host}");
    }
    let srv = start(&h, &["--host", "127.0.0.1"]);
    assert_eq!(post(&srv, INIT).0, 200);
    // The only listener is on the loopback address: the same port on a different local address is closed.
    assert!(TcpStream::connect(("127.0.0.2", srv.port)).is_err());
}

/// Latency of recall over HTTP and over stdio at 2,000 lessons. Run: cargo test --release --test serve -- --ignored --nocapture
#[test]
#[ignore]
fn latency_recall_at_2000_lessons() {
    let h = home("latency");
    let srv = start(&h, &["--allow-write"]);
    for i in 0..2000 {
        let body = format!(
            r#"{{"jsonrpc":"2.0","id":{i},"method":"tools/call","params":{{"name":"instinct_bank","arguments":{{"title":"Lesson {i}","when":"service{} fails with code{} during step{}","found":"cause {i}","how":"check item{}","evidence":"measured {i}"}}}}}}"#,
            i % 97, i % 31, i % 13, i % 211
        );
        assert_eq!(post(&srv, &body).0, 200);
    }
    let q = |i: usize| format!(r#"{{"jsonrpc":"2.0","id":{i},"method":"tools/call","params":{{"name":"instinct_recall","arguments":{{"q":"service{} fails with code{} during step{}"}}}}}}"#, i % 97, i % 31, i % 13);
    let pct = |mut v: Vec<f64>, p: f64| {
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        v[((v.len() as f64 - 1.0) * p) as usize]
    };
    post(&srv, &q(0)); // warm the resident index
    let mut http = Vec::new();
    for i in 0..300 {
        let t = std::time::Instant::now();
        let (status, body) = post(&srv, &q(i));
        http.push(t.elapsed().as_secs_f64() * 1e3);
        assert_eq!(status, 200);
        assert!(body.contains("Lesson"), "{body}");
    }
    let reqs: Vec<String> = (0..301).map(q).collect();
    let mut child = cmd(&h, &["mcp"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut reader = BufReader::new(child.stdout.take().unwrap());
    let mut std_ms = Vec::new();
    for (i, r) in reqs.iter().enumerate() {
        let t = std::time::Instant::now();
        writeln!(stdin, "{r}").unwrap();
        stdin.flush().unwrap();
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        if i > 0 {
            std_ms.push(t.elapsed().as_secs_f64() * 1e3);
        }
    }
    drop(stdin);
    child.wait().unwrap();
    println!("LATENCY recall @2000 lessons, 300 requests each: http p50={:.2}ms p95={:.2}ms | stdio p50={:.2}ms p95={:.2}ms", pct(http.clone(), 0.5), pct(http, 0.95), pct(std_ms.clone(), 0.5), pct(std_ms, 0.95));
}
