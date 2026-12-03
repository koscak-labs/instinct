//! The two advisory gates through the real binary: retry tripwire (`track` + `guard`) and verify-before-done (`stop`),
//! plus the two `instinct scan` lines. Synthetic fixtures only.
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_instinct")
}

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("instinct-gates-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn run(store: &PathBuf, env: &[(&str, &str)], args: &[&str], stdin: &str) -> (i32, String) {
    let mut c = Command::new(bin());
    c.args(args).env("INSTINCT_STORE", store).env_remove("INSTINCT_RETRY").env_remove("INSTINCT_DONE_GATE");
    for (k, v) in env {
        c.env(k, v);
    }
    let mut child = c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let _ = child.stdin.take().unwrap().write_all(stdin.as_bytes());
    let out = child.wait_with_output().unwrap();
    assert!(out.stderr.is_empty(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    (out.status.code().unwrap(), String::from_utf8(out.stdout).unwrap())
}

const RETRY: &[(&str, &str)] = &[("INSTINCT_RETRY", "1")];
const LINE: &str = "this exact command already failed twice in this session";

fn fail(sid: &str, cmd: &str) -> String {
    format!("{{\"session_id\":\"{sid}\",\"hook_event_name\":\"PostToolUseFailure\",\"tool_name\":\"Bash\",\"tool_input\":{{\"command\":\"{cmd}\"}},\"error\":\"Exit code 2\\nboom\",\"is_interrupt\":false}}")
}
fn pre(sid: &str, cmd: &str) -> String {
    format!("{{\"session_id\":\"{sid}\",\"hook_event_name\":\"PreToolUse\",\"tool_name\":\"Bash\",\"tool_input\":{{\"command\":\"{cmd}\"}}}}")
}

#[test]
fn restored_input_quiets_one_retry_without_spending_the_stale_warning() {
    let d = dir("restored");
    let store = d.join("bank.hxdb");
    let name = "calendar.csv";
    let cmd = "python3 prepare.py calendar.csv";
    let cwd = d.to_string_lossy().replace('\\', "\\\\").replace('"', r#"\""#);
    let path = d.join(name);
    let absolute = path.to_string_lossy().replace('\\', "\\\\").replace('"', r#"\""#);
    let event = |kind: &str, extra: &str| format!(r#"{{"session_id":"a","cwd":"{cwd}","hook_event_name":"{kind}","tool_name":"Bash","tool_input":{{"command":"{cmd}"}}{extra}}}"#);
    let err = format!(r#","error":"Exit code 1\nTraceback (most recent call last):\nFileNotFoundError: [Errno 2] No such file or directory: '{absolute}'""#);
    for _ in 0..2 {
        run(&store, RETRY, &["track"], &event("PostToolUseFailure", &err));
    }
    std::fs::write(&path, "ready").unwrap();
    let pre = event("PreToolUse", "");
    assert!(!run(&store, RETRY, &["guard"], &pre).1.contains(LINE));
    let ledger = std::fs::read_to_string(format!("{}.sessions", store.display())).unwrap();
    assert!(ledger.contains(":missing=") && !ledger.contains(name) && !ledger.contains("prepare.py"));
    std::fs::remove_file(&path).unwrap();
    assert!(run(&store, RETRY, &["guard"], &pre).1.contains(LINE));
}

#[test]
fn retry_warns_before_the_third_attempt_once_and_never_blocks() {
    let d = dir("retry");
    let s = d.join("bank.hxdb");
    // wrapper variants of one command count as one form
    for c in ["cargo build", "timeout --foreground 60 cargo build 2>&1 | tail -20"] {
        let (code, out) = run(&s, RETRY, &["track"], &fail("a", c));
        assert_eq!((code, out.as_str()), (0, ""));
    }
    let (code, out) = run(&s, RETRY, &["guard"], &pre("a", "cd /x && cargo build"));
    assert_eq!(code, 0);
    assert!(out.contains(LINE), "{out}");
    assert!(out.contains("\"hookEventName\":\"PreToolUse\""), "{out}");
    assert!(!out.contains("permissionDecision") && !out.contains("\"decision\""), "{out}");
    // once per form per session
    let (_, again) = run(&s, RETRY, &["guard"], &pre("a", "cargo build"));
    assert!(!again.contains(LINE), "{again}");
    // another session and another command are untouched
    let (_, other) = run(&s, RETRY, &["guard"], &pre("b", "cargo build"));
    assert!(!other.contains(LINE));
    let (_, other) = run(&s, RETRY, &["guard"], &pre("a", "cargo test"));
    assert!(!other.contains(LINE));
}

#[test]
fn retry_needs_two_failures_and_stays_quiet_when_off() {
    let d = dir("retry-off");
    let s = d.join("bank.hxdb");
    run(&s, RETRY, &["track"], &fail("a", "make"));
    let (_, out) = run(&s, RETRY, &["guard"], &pre("a", "make"));
    assert!(!out.contains(LINE), "one failure is not enough: {out}");
    run(&s, RETRY, &["track"], &fail("a", "make"));
    // gate off: nothing recorded and nothing said
    let (_, out) = run(&s, &[], &["guard"], &pre("a", "make"));
    assert!(!out.contains(LINE), "{out}");
    let off = dir("retry-never-on");
    let s2 = off.join("bank.hxdb");
    run(&s2, &[], &["track"], &fail("a", "make"));
    run(&s2, &[], &["track"], &fail("a", "make"));
    assert!(!PathBuf::from(format!("{}.sessions", s2.display())).exists(), "track wrote while off");
}

#[test]
fn track_ignores_success_interrupts_and_other_tools_and_stores_no_command_text() {
    let d = dir("track");
    let s = d.join("bank.hxdb");
    let ok = "{\"session_id\":\"a\",\"tool_name\":\"Bash\",\"tool_input\":{\"command\":\"make\"},\"tool_response\":{\"stdout\":\"\",\"stderr\":\"\"}}";
    let intr = fail("a", "make").replace("\"is_interrupt\":false", "\"is_interrupt\":true");
    let other = fail("a", "make").replace("\"Bash\"", "\"Edit\"");
    for p in [ok.to_string(), intr, other] {
        run(&s, RETRY, &["track"], &p);
    }
    assert!(!PathBuf::from(format!("{}.sessions", s.display())).exists());
    run(&s, RETRY, &["track"], &fail("a", "make --token sekrit-value"));
    let ledger = std::fs::read_to_string(format!("{}.sessions", s.display())).unwrap();
    assert!(ledger.contains("\tX\t") && ledger.trim_end().ends_with(":2"), "{ledger}");
    assert!(!ledger.contains("sekrit") && !ledger.contains("make"), "{ledger}");
}

// ---------------------------------------------------------------- verify-before-done

fn line(v: &str) -> String {
    format!("{v}\n")
}
fn u(text: &str) -> String {
    line(&format!("{{\"type\":\"user\",\"message\":{{\"role\":\"user\",\"content\":\"{text}\"}}}}"))
}
fn a(text: &str) -> String {
    line(&format!("{{\"type\":\"assistant\",\"message\":{{\"role\":\"assistant\",\"content\":[{{\"type\":\"text\",\"text\":\"{text}\"}}]}}}}"))
}
fn t(name: &str, input: &str) -> String {
    line(&format!("{{\"type\":\"assistant\",\"message\":{{\"role\":\"assistant\",\"content\":[{{\"type\":\"tool_use\",\"id\":\"x\",\"name\":\"{name}\",\"input\":{input}}}]}}}}"))
}

const DONE: &[(&str, &str)] = &[("INSTINCT_DONE_GATE", "1")];
const CORRECTION: &str = "No, that is not what I asked, it still does not work";

/// A path as a JSON string body: backslashes (Windows) and quotes escaped.
fn jpath(p: &std::path::Path) -> String {
    p.to_string_lossy().replace('\\', "\\\\").replace('"', "\\\"")
}

fn stop(sid: &str, transcript: &PathBuf, msg: &str, active: bool) -> String {
    format!(
        "{{\"session_id\":\"{sid}\",\"transcript_path\":\"{}\",\"hook_event_name\":\"Stop\",\"stop_hook_active\":{active},\"last_assistant_message\":\"{msg}\"}}",
        jpath(transcript)
    )
}

#[test]
fn done_gate_blocks_once_after_a_correction_when_nothing_ran() {
    let d = dir("done");
    let s = d.join("bank.hxdb");
    let tr = d.join("t.jsonl");
    std::fs::write(
        &tr,
        [u("make the page load"), t("Edit", "{\"file_path\":\"a.rs\"}"), a("Fixed."), u(CORRECTION), t("Edit", "{\"file_path\":\"a.rs\"}"), a("All done, it works now.")].concat(),
    )
    .unwrap();
    let (code, out) = run(&s, DONE, &["stop"], &stop("a", &tr, "All done, it works now.", false));
    assert_eq!(code, 0);
    assert!(out.starts_with("{\"decision\":\"block\",\"reason\":\"You said it is fixed after the user's correction, but nothing ran since your last change."), "{out}");
    // the documented flag: already continuing because of a stop hook, never block again
    let (_, out) = run(&s, DONE, &["stop"], &stop("a", &tr, "All done, it works now.", true));
    assert!(out.trim().is_empty(), "{out}");
    // at most once per correction, even if the flag were missing
    let (_, out) = run(&s, DONE, &["stop"], &stop("a", &tr, "All done, it works now.", false));
    assert!(out.trim().is_empty(), "{out}");
    // a gate that is off says nothing
    let (_, out) = run(&dir("done-off").join("b.hxdb"), &[], &["stop"], &stop("z", &tr, "Done.", false));
    assert!(out.trim().is_empty(), "{out}");
}

#[test]
fn done_gate_is_quiet_when_a_command_ran_or_nobody_corrected() {
    let d = dir("done-quiet");
    let s = d.join("bank.hxdb");
    let ran = d.join("ran.jsonl");
    std::fs::write(&ran, [u(CORRECTION), t("Edit", "{\"file_path\":\"a.rs\"}"), t("Bash", "{\"command\":\"cargo test\"}"), a("Done, tests pass.")].concat()).unwrap();
    let (_, out) = run(&s, DONE, &["stop"], &stop("a", &ran, "Done, tests pass.", false));
    assert!(out.trim().is_empty(), "{out}");
    let fresh = d.join("fresh.jsonl");
    std::fs::write(&fresh, [u("add a button"), t("Edit", "{\"file_path\":\"a.rs\"}"), a("Done.")].concat()).unwrap();
    let (_, out) = run(&s, DONE, &["stop"], &stop("b", &fresh, "Done.", false));
    assert!(out.trim().is_empty(), "{out}");
    // missing transcript, bad JSON: silence and exit 0
    let (code, out) = run(&s, DONE, &["stop"], &stop("c", &d.join("missing.jsonl"), "Done.", false));
    assert_eq!((code, out.trim()), (0, ""));
    let (code, out) = run(&s, DONE, &["stop"], "not json");
    assert_eq!((code, out.trim()), (0, ""));
}

const V2: &[(&str, &str)] = &[("INSTINCT_DONE_GATE", "2")];

#[test]
fn done_gate_v2_names_the_targets_the_checks_missed_and_blocks_once() {
    let d = dir("v2");
    let s = d.join("bank.hxdb");
    let tr = d.join("t.jsonl");
    std::fs::write(
        &tr,
        [
            u("the page lives at https://app.example.com/home and the file is src/a.css, make the button blue"),
            t("Edit", "{\"file_path\":\"src/b.css\"}"),
            t("Bash", "{\"command\":\"curl -s http://localhost:3000/home\"}"),
            a("Done, it works now."),
        ]
        .concat(),
    )
    .unwrap();
    let (code, out) = run(&s, V2, &["stop"], &stop("a", &tr, "Done, it works now.", false));
    assert_eq!(code, 0);
    assert!(
        out.starts_with("{\"decision\":\"block\",\"reason\":\"You said it is done, but your checks did not touch what the user will use: https://app.example.com/home, src/a.css."),
        "{out}"
    );
    assert!(out.contains("Check there and report what you saw."), "{out}");
    // once per claim, and never when already continuing because of a stop hook
    let (_, again) = run(&s, V2, &["stop"], &stop("a", &tr, "Done, it works now.", false));
    assert!(again.trim().is_empty(), "{again}");
    let (_, active) = run(&dir("v2b").join("b.hxdb"), V2, &["stop"], &stop("z", &tr, "Done, it works now.", true));
    assert!(active.trim().is_empty(), "{active}");
    // the flag value 1 is the old gate and ignores targets; unset is off
    let (_, v1) = run(&dir("v2c").join("c.hxdb"), DONE, &["stop"], &stop("y", &tr, "Done, it works now.", false));
    assert!(v1.trim().is_empty(), "{v1}");
}

#[test]
fn spaced_transcripts_preserve_user_messages_and_reset_checks_on_edits() {
    let d = dir("spaced-transcript");
    let store = d.join("bank.hxdb");
    let tr = d.join("turn.jsonl");
    let events = [
        u("No, use out/report.csv, not the sample file."),
        t("Bash", "{\"command\":\"cat out/report.csv\"}"),
        t("Edit", "{\"file_path\":\"render.py\"}"),
        a("Done."),
    ].concat().replace("\":", "\": \t");
    std::fs::write(&tr, events).unwrap();
    let (_, v1) = run(&store, DONE, &["stop"], &stop("a", &tr, "Done.", false));
    assert!(v1.contains("nothing ran"), "{v1}");
    let (_, v2) = run(&store, V2, &["stop"], &stop("b", &tr, "Done.", false));
    assert!(v2.contains("out/report.csv"), "{v2}");
}

#[test]
fn done_gate_v2_is_quiet_when_a_check_touched_a_target_or_none_were_named() {
    let d = dir("v2-quiet");
    let s = d.join("bank.hxdb");
    let touched = d.join("touched.jsonl");
    std::fs::write(
        &touched,
        [u("it is at https://app.example.com/home"), t("Edit", "{\"file_path\":\"a.css\"}"), t("Bash", "{\"command\":\"curl -s https://app.example.com/home\"}"), a("Done.")].concat(),
    )
    .unwrap();
    let (_, out) = run(&s, V2, &["stop"], &stop("a", &touched, "Done.", false));
    assert!(out.trim().is_empty(), "{out}");
    let none = d.join("none.jsonl");
    std::fs::write(&none, [u("make the button blue"), t("Edit", "{\"file_path\":\"a.css\"}"), a("Done.")].concat()).unwrap();
    let (_, out) = run(&s, V2, &["stop"], &stop("b", &none, "Done.", false));
    assert!(out.trim().is_empty(), "{out}");
}

#[test]
fn done_gate_v2_reads_verify_on_lessons_of_the_project_bank() {
    let d = dir("v2-bank");
    let repo = d.join("repo");
    std::fs::create_dir_all(repo.join(".instinct")).unwrap();
    std::fs::create_dir_all(repo.join(".git")).unwrap();
    let home = d.join("home").join("bank.hxdb");
    std::fs::create_dir_all(home.parent().unwrap()).unwrap();
    let init = Command::new(bin()).args(["team", "init"]).current_dir(&repo).env("INSTINCT_STORE", &home).output().unwrap();
    assert!(init.status.success(), "{}", String::from_utf8_lossy(&init.stderr));
    let made = Command::new(bin())
        .args(["bank", "--team", "--title", "Ship checks", "--when", "finishing a change", "--found", "checks ran in the wrong place", "--how", "Verify on the iphone. Then report.", "--evidence", "seen twice"])
        .current_dir(&repo)
        .env("INSTINCT_STORE", &home)
        .output()
        .unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    let tr = d.join("t.jsonl");
    std::fs::write(&tr, [u("make the button blue"), t("Edit", "{\"file_path\":\"a.css\"}"), t("Bash", "{\"command\":\"npm test\"}"), a("All done.")].concat()).unwrap();
    let payload = format!(
        "{{\"session_id\":\"a\",\"cwd\":\"{}\",\"transcript_path\":\"{}\",\"stop_hook_active\":false,\"last_assistant_message\":\"All done.\"}}",
        jpath(&repo),
        jpath(&tr)
    );
    let (_, out) = run(&home, V2, &["stop"], &payload);
    assert!(out.contains("did not touch what the user will use: the iphone"), "{out}");
}

// ---------------------------------------------------------------- scan

#[test]
fn scan_reports_both_counts() {
    let home = dir("scan");
    let proj = home.join(".claude/projects/-tmp-x");
    std::fs::create_dir_all(&proj).unwrap();
    let mut body = String::new();
    for i in 0..3 {
        body.push_str(&line(&format!("{{\"type\":\"assistant\",\"message\":{{\"role\":\"assistant\",\"content\":[{{\"type\":\"tool_use\",\"id\":\"b{i}\",\"name\":\"Bash\",\"input\":{{\"command\":\"make all\"}}}}]}}}}")));
        body.push_str(&line(&format!("{{\"type\":\"user\",\"message\":{{\"role\":\"user\",\"content\":[{{\"type\":\"tool_result\",\"tool_use_id\":\"b{i}\",\"content\":\"Exit code 2\",\"is_error\":true}}]}}}}")));
    }
    body.push_str(&u(CORRECTION));
    body.push_str(&t("Edit", "{\"file_path\":\"a.rs\"}"));
    body.push_str(&a("Fixed."));
    std::fs::write(proj.join("s.jsonl"), body).unwrap();
    let out = Command::new(bin())
        .args(["scan", "--days", "1"])
        .env("HOME", &home)
        .env_remove("USERPROFILE")
        .env_remove("INSTINCT_STORE")
        .output()
        .unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("Retried a failing command the same way 3+ times: 1"), "{text}");
    assert!(text.contains("Claimed done with nothing run since the last change, right after a correction: 1"), "{text}");
    assert!(!text.contains("make all"), "scan printed command text: {text}");
}
