//! `instinct speed --import`: past Claude Code and Codex transcripts seed the timing file; idempotent; first-use auto import.
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("instinct-simport-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("home/.claude/projects/proj")).unwrap();
    std::fs::create_dir_all(d.join("home/.codex/sessions/2026/12/01")).unwrap();
    d
}

fn run(d: &Path, args: &[&str], stdin: &str) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_instinct"))
        .args(args)
        .env("INSTINCT_STORE", d.join("bank.hxdb"))
        .env("HOME", d.join("home"))
        .env_remove("CLAUDE_CONFIG_DIR")
        .env_remove("CODEX_HOME")
        .env_remove("INSTINCT_TIMING")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let _ = child.stdin.take().unwrap().write_all(stdin.as_bytes());
    String::from_utf8_lossy(&child.wait_with_output().unwrap().stdout).into_owned()
}

fn claude_call(id: &str, cmd: &str, t0: &str, t1: &str, bg: bool) -> String {
    format!(
        "{{\"timestamp\":\"{t0}\",\"message\":{{\"role\":\"assistant\",\"content\":[{{\"type\":\"tool_use\",\"id\":\"{id}\",\"name\":\"Bash\",\"input\":{{\"command\":\"{cmd}\",\"run_in_background\":{bg}}}}}]}}}}\n{{\"timestamp\":\"{t1}\",\"message\":{{\"role\":\"user\",\"content\":[{{\"type\":\"tool_result\",\"tool_use_id\":\"{id}\",\"content\":\"secret output SHOULD-NOT-BE-STORED\"}}]}}}}\n"
    )
}

fn codex_call(id: &str, cmd: &str, t0: &str, t1: &str) -> String {
    format!(
        "{{\"timestamp\":\"{t0}\",\"type\":\"response_item\",\"payload\":{{\"type\":\"function_call\",\"name\":\"exec_command\",\"arguments\":\"{{\\\"cmd\\\":\\\"{cmd}\\\"}}\",\"call_id\":\"{id}\"}}}}\n{{\"timestamp\":\"{t1}\",\"type\":\"response_item\",\"payload\":{{\"type\":\"function_call_output\",\"call_id\":\"{id}\",\"output\":\"x\"}}}}\n"
    )
}

fn append(p: &Path, text: &str) {
    std::fs::OpenOptions::new().create(true).append(true).open(p).unwrap().write_all(text.as_bytes()).unwrap();
}

#[test]
fn history_seeds_the_timing_file_once_and_only_once() {
    let d = dir("seed");
    let cl = d.join("home/.claude/projects/proj/s1.jsonl");
    let cx = d.join("home/.codex/sessions/2026/12/01/rollout-1.jsonl");
    let mut t = String::new();
    for n in 0..4 {
        t += &claude_call(&format!("toolu_{n}"), "cargo test --release", "2026-12-01T10:00:00.000Z", "2026-12-01T10:01:35.000Z", false);
    }
    t += &claude_call("toolu_bg", "cargo build", "2026-12-01T10:05:00.000Z", "2026-12-01T10:05:01.000Z", true);
    // A call with no result yet is dropped, not guessed.
    t += "{\"timestamp\":\"2026-12-01T10:06:00.000Z\",\"message\":{\"content\":[{\"type\":\"tool_use\",\"id\":\"open\",\"name\":\"Bash\",\"input\":{\"command\":\"npm test\"}}]}}\n";
    std::fs::write(&cl, t).unwrap();
    let mut x = String::new();
    for n in 0..3 {
        x += &codex_call(&format!("call_{n}"), "gh run watch 9", "2026-12-01T11:00:00.000Z", "2026-12-01T11:04:00.000Z");
    }
    std::fs::write(&cx, x).unwrap();

    let out = run(&d, &["speed", "--import"], "");
    assert!(out.contains("imported 8 timed shell calls from 2 transcript(s)"), "{out}");
    let json = run(&d, &["speed", "--json"], "");
    assert!(json.contains("\"class\":\"cargo test --release\"") && json.contains("\"class\":\"gh run watch\""), "{json}");
    assert!(!json.contains("SHOULD-NOT-BE-STORED") && !json.contains("run watch 9"), "{json}");
    let timing = std::fs::read_to_string(d.join("bank.hxdb.timing")).unwrap();
    let cargo = timing.lines().find(|l| l.starts_with("cargo test")).unwrap();
    assert!(cargo.split('\t').nth(1) == Some("4"), "four foreground runs: {cargo}");
    assert!(cargo.split('\t').nth(4) == Some("4"), "all four were over 30 s: {cargo}");
    let gh = timing.lines().find(|l| l.starts_with("gh run watch")).unwrap();
    assert!(gh.split('\t').nth(5) == Some("720000"), "3 runs of 240 s: {gh}");
    assert!(std::fs::read_to_string(d.join("bank.hxdb.timing-import")).unwrap().contains("#done"));

    // Second run: nothing new, file byte-identical.
    let before = std::fs::read(d.join("bank.hxdb.timing")).unwrap();
    let again = run(&d, &["speed", "--import"], "");
    assert!(again.contains("nothing new"), "{again}");
    assert_eq!(std::fs::read(d.join("bank.hxdb.timing")).unwrap(), before);

    // Appended lines: only those are added.
    append(&cl, &claude_call("toolu_late", "cargo test --release", "2026-12-02T10:00:00.000Z", "2026-12-02T10:00:10.000Z", false));
    let more = run(&d, &["speed", "--import"], "");
    assert!(more.contains("imported 1 timed shell calls from 1 transcript"), "{more}");
    let timing = std::fs::read_to_string(d.join("bank.hxdb.timing")).unwrap();
    assert_eq!(timing.lines().find(|l| l.starts_with("cargo test")).unwrap().split('\t').nth(1), Some("5"));
}

#[test]
fn the_first_guard_call_imports_history_without_printing_anything_extra() {
    let d = dir("auto");
    let mut t = String::new();
    for n in 0..3 {
        t += &claude_call(&format!("toolu_{n}"), "cargo test", "2026-12-01T10:00:00.000Z", "2026-12-01T10:01:40.000Z", false);
    }
    std::fs::write(d.join("home/.claude/projects/proj/s.jsonl"), t).unwrap();
    assert!(!d.join("bank.hxdb.timing").exists());
    let payload = "{\"hook_event_name\":\"PreToolUse\",\"session_id\":\"s\",\"tool_use_id\":\"t1\",\"tool_name\":\"Bash\",\"cwd\":\"/tmp\",\"tool_input\":{\"command\":\"cargo test\"}}";
    let out = run(&d, &["guard"], payload);
    // Three imported 100 s runs are enough history for the advisory on this very first call.
    assert!(out.contains("usually takes 1m50s"), "{out}");
    assert!(d.join("bank.hxdb.timing").exists());
    assert!(std::fs::read_to_string(d.join("bank.hxdb.timing-import")).unwrap().contains("#done"));
}

#[test]
fn timing_off_imports_nothing() {
    let d = dir("off");
    std::fs::write(d.join("home/.claude/projects/proj/s.jsonl"), claude_call("a", "cargo test", "2026-12-01T10:00:00.000Z", "2026-12-01T10:01:40.000Z", false)).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_instinct"))
        .args(["speed", "--import"])
        .env("INSTINCT_STORE", d.join("bank.hxdb"))
        .env("HOME", d.join("home"))
        .env("INSTINCT_TIMING", "0")
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&o.stdout).contains("nothing imported"));
    assert!(!d.join("bank.hxdb.timing").exists());
}
