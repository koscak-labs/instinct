//! A stranger's first run: default store, usage before store errors, audit with no FILE, MCP over stdio.
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_instinct")
}

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("instinct-usability-{}-{}-{name}", std::process::id(), uniq()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// A command with no store variables and a HOME of its own.
fn cmd(home: &Path, args: &[&str]) -> Command {
    let mut c = Command::new(bin());
    c.args(args)
        .env_remove("INSTINCT_STORE")
        .env_remove("XDG_DATA_HOME")
        .env_remove("INSTINCT_TELEMETRY_DIR")
        .env("HOME", home)
        .env("LOCALAPPDATA", home.join(".local").join("share"))
        .current_dir(home);
    c
}

fn out(c: &mut Command) -> (i32, String, String) {
    let o = c.output().unwrap();
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

const BANK: [&str; 11] = [
    "bank", "--title", "Teardown hang", "--when", "pytest hangs on teardown", "--found", "a fixture holds a socket",
    "--how", "close the socket in the fixture finalizer", "--evidence", "suite passes in 4s",
];

#[test]
fn default_store_is_under_home_and_private() {
    let home = dir("home");
    let (code, _, err) = out(&mut cmd(&home, &BANK));
    assert_eq!(code, 0, "{err}");
    let store = home.join(".local/share/instinct/bank.hxdb");
    assert!(store.is_file());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(store.parent().unwrap()).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o700);
    }
    let (code, text, _) = out(&mut cmd(&home, &["recall", "--q", "pytest hangs"]));
    assert_eq!(code, 0);
    assert!(text.contains("Teardown hang"), "{text}");
}

#[test]
fn xdg_data_home_then_env_override() {
    let home = dir("xdg-home");
    let xdg = dir("xdg-data");
    let (code, _, err) = out(cmd(&home, &BANK).env("XDG_DATA_HOME", &xdg).env("LOCALAPPDATA", &xdg));
    assert_eq!(code, 0, "{err}");
    assert!(xdg.join("instinct/bank.hxdb").is_file());
    assert!(!home.join(".local").exists());
    let explicit = dir("explicit").join("mine.hxdb");
    let (code, _, err) = out(cmd(&home, &BANK).env("INSTINCT_STORE", &explicit).env("XDG_DATA_HOME", &xdg).env("LOCALAPPDATA", &xdg));
    assert_eq!(code, 0, "{err}");
    assert!(explicit.is_file());
}

#[test]
fn usage_prints_without_a_store() {
    let home = dir("usage"); // no store anywhere, and HOME removed for the harshest case
    for args in [&["--help"][..], &["help"], &["recall", "--help"], &["bank", "-h"]] {
        let (code, text, err) = out(cmd(&home, args).env_remove("HOME"));
        assert_eq!(code, 0, "{args:?}: {err}");
        assert!(text.contains("everyday") && text.contains("hooks and agents") && text.contains("maintenance"), "{text}");
        assert!(text.lines().count() > 15 && text.lines().all(|l| l.len() < 140), "{text}");
    }
    let (code, _, err) = out(cmd(&home, &["bogus"]).env_remove("HOME"));
    assert_eq!(code, 2);
    assert!(err.contains("unknown command bogus") && err.contains("everyday"), "{err}");
    assert!(!err.contains("no home directory"), "{err}");
    assert!(!home.join(".local").exists());
}

#[test]
fn mcp_tools_list_has_the_expected_tools_and_guide_is_read_only() {
    let home = dir("mcp-tool-names");
    let r = mcp_session(&home, &[r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#]);
    let mut names: Vec<_> = r[0]
        .split(r#""name":"instinct_"#)
        .skip(1)
        .map(|rest| rest.split('"').next().unwrap().to_string())
        .collect();
    names.sort();
    assert_eq!(names, ["bank", "check", "default", "feedback", "guide", "list", "recall"], "{}", r[0]);
    let guide = r[0].split(r#""name":"instinct_guide""#).nth(1).unwrap();
    let guide = guide.split(r#"{"name":"#).next().unwrap();
    assert!(guide.contains(r#""readOnlyHint":true"#), "{guide}");
}

#[test]
fn guide_examples_work_before_a_bank_or_home_exists() {
    let cwd = dir("guide-without-home");
    let (code, text, error) = out(cmd(&cwd, &["guide", "review", "--example", "spreadsheet"])
        .env_remove("HOME").env_remove("USERPROFILE").env_remove("LOCALAPPDATA")
        .env_remove("XDG_DATA_HOME").env_remove("INSTINCT_STORE"));
    assert_eq!(code, 0, "{error}");
    assert!(text.contains("00501") && text.contains("mismatch"), "{text}");
    assert!(!cwd.join(".instinct").exists());
    let (code, book, error) = out(cmd(&cwd, &["guidebook"]).env_remove("HOME").env_remove("INSTINCT_STORE"));
    assert_eq!(code, 0, "{error}");
    assert!(book.starts_with("<!doctype html>"));
    assert_eq!(book.matches(r#""source":"example""#).count(), 100);
    assert!(!book.contains("__GUIDE_DATA__"));
}

#[test]
fn audit_with_no_file_finds_the_memory_files_here() {
    let work = dir("audit");
    let (code, _, err) = out(&mut cmd(&work, &["audit"]));
    assert_eq!(code, 2);
    assert!(err.contains("looked for CLAUDE.md, AGENTS.md, GEMINI.md, .cursorrules"), "{err}");
    std::fs::write(work.join("AGENTS.md"), "# Rules\n- Always run the tests before pushing.\n- Never edit generated files.\n").unwrap();
    std::fs::create_dir_all(work.join(".github")).unwrap();
    std::fs::write(work.join(".github/copilot-instructions.md"), "# Style\n- Use tabs.\n").unwrap();
    let (code, text, err) = out(&mut cmd(&work, &["audit", "--json"]));
    assert_eq!(code, 0, "{err}");
    assert!(text.contains("AGENTS.md") && text.contains("copilot-instructions.md"), "{text}");
    assert!(!text.contains("CLAUDE.md"), "{text}");
}

// ---------------------------------------------------------------- MCP over stdio

fn mcp_session(home: &Path, requests: &[&str]) -> Vec<String> {
    let mut child = cmd(home, &["mcp"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut reader = BufReader::new(child.stdout.take().unwrap());
    let mut replies = Vec::new();
    for r in requests {
        writeln!(stdin, "{r}").unwrap();
        stdin.flush().unwrap();
        if r.contains("\"id\"") {
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            replies.push(line);
        }
    }
    drop(stdin);
    child.wait().unwrap();
    replies
}

#[test]
fn mcp_initialize_tools_and_prompts() {
    let home = dir("mcp");
    let r = mcp_session(
        &home,
        &[
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}"#,
            r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
            r#"{"jsonrpc":"2.0","id":3,"method":"prompts/list"}"#,
            r#"{"jsonrpc":"2.0","id":4,"method":"prompts/get","params":{"name":"wrong","arguments":{"text":"it was stale"}}}"#,
            r#"{"jsonrpc":"2.0","id":5,"method":"prompts/get","params":{"name":"nope"}}"#,
        ],
    );
    assert_eq!(r.len(), 5);
    assert!(r[0].contains("\"instructions\":\"Instinct is a local memory"), "{}", r[0]);
    assert!(r[0].contains("proven in use") && r[0].contains("instinct_bank") && r[0].contains("paid_off"), "{}", r[0]);
    assert!(r[0].contains("Select the methods that apply") && r[0].contains("Use none"), "{}", r[0]);
    assert!(r[0].contains("\"prompts\":{}") && r[0].contains("\"tools\":{}"), "{}", r[0]);
    for t in ["instinct_bank", "instinct_recall", "instinct_feedback", "instinct_list"] {
        assert!(r[1].contains(t), "{}", r[1]);
    }
    assert!(r[1].contains("\"description\":\"Call after a fix is verified"), "{}", r[1]);
    assert!(r[1].contains("\"description\":\"Call before starting a task"), "{}", r[1]);
    assert!(r[1].contains("\"description\":\"Call after acting on a recalled lesson"), "{}", r[1]);
    for p in ["learn", "recall", "worked", "wrong", "grade", "saved"] {
        assert!(r[2].contains(&format!("\"name\":\"{p}\"")), "{}", r[2]);
    }
    assert!(r[3].contains("\"role\":\"user\"") && r[3].contains("instinct_feedback") && r[3].contains("paid_off false"), "{}", r[3]);
    assert!(r[3].contains("From the user: it was stale"), "{}", r[3]);
    assert!(r[4].contains("\"error\"") && r[4].contains("unknown prompt nope"), "{}", r[4]);
}

#[test]
fn mcp_bank_then_recall_on_the_default_store() {
    let home = dir("mcp-loop");
    let r = mcp_session(
        &home,
        &[
            r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"instinct_bank","arguments":{"title":"T","when":"deploy fails with exit 137","found":"oom","how":"raise the memory limit","evidence":"deploy passes"}}}"#,
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"instinct_recall","arguments":{"q":"deploy fails 137"}}}"#,
        ],
    );
    assert!(r[0].contains("banked") && r[0].contains("\"isError\":false"), "{}", r[0]);
    assert!(r[1].contains("raise the memory limit"), "{}", r[1]);
    assert!(home.join(".local/share/instinct/bank.hxdb").is_file());
}

/// A number no other call in this test process has seen, so parallel tests never share a folder.
fn uniq() -> usize {
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

#[test]
fn checking_a_handoff_uses_normal_recall_without_recording_a_delivery() {
    let home = dir("expected-recall");
    let store = home.join("bank.hxdb");
    let run = |args: &[&str]| {
        let mut c = cmd(&home, args);
        c.env("INSTINCT_STORE", &store).env("INSTINCT_TEAM", "0").env_remove("INSTINCT_OLLAMA");
        out(&mut c)
    };
    let mut args = BANK.to_vec();
    args.extend(["--project", "juniper"]);
    let (code, receipt, err) = run(&args);
    assert_eq!(code, 0, "{err}");
    let id = receipt.split_whitespace().nth(1).unwrap();
    let probe = ["probe", "--q", "pytest hangs on teardown", "--project", "juniper", "--expect"];
    let check = |tail: &[&str]| run(&[&probe[..], tail].concat());

    let (code, selected, err) = check(&[id]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(selected.trim(), format!("matched {id} at rank 1 of 1"));
    let (code, stdout, err) = check(&["in-missing"]);
    assert_ne!(code, 0);
    assert!(stdout.is_empty() && err.contains("selected 1 other") && !err.contains(id));
    let (code, stdout, err) = run(&["probe", "--q", "pytest hangs on teardown", "--project", "harbor", "--expect", id]);
    assert_ne!(code, 0);
    assert!(stdout.is_empty() && err.contains("returned no lessons"));
    for tail in [&[][..], &[id, "--k", "0"], &[id, "--k", "bad"], &[id, "--projec", "harbor"], &[id, "--project", "harbor"]] {
        assert_ne!(check(tail).0, 0);
    }
    assert_ne!(run(&["probe", "--expect", id]).0, 0);
    assert!(!home.join("bank.hxdb.meter").exists());
    assert!(!home.join("bank.hxdb.sessions").exists());
    std::fs::remove_dir_all(home).unwrap();
}
