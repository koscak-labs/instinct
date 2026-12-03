//! `instinct guard` rewrites a dangerous command before it runs (updatedInput) and `instinct fix --dry-run` shows it.
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_instinct")
}

fn home(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("instinct-fix-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn cmd(home: &PathBuf, args: &[&str]) -> Command {
    let mut c = Command::new(bin());
    c.args(args)
        .env("HOME", home)
        .env("INSTINCT_STORE", home.join("bank.jsonl"))
        .env_remove("XDG_DATA_HOME")
        .env_remove("INSTINCT_FIX");
    c
}

fn guard(home: &PathBuf, extra_env: &[(&str, &str)], payload: &str) -> String {
    let mut c = cmd(home, &["guard"]);
    c.envs(extra_env.iter().copied()).stdin(Stdio::piped()).stdout(Stdio::piped());
    let mut child = c.spawn().unwrap();
    child.stdin.take().unwrap().write_all(payload.as_bytes()).unwrap();
    String::from_utf8(child.wait_with_output().unwrap().stdout).unwrap()
}

fn payload(command: &str, extra: &str, sid: &str) -> String {
    format!(
        "{{\"hook_event_name\":\"PreToolUse\",\"tool_name\":\"Bash\",\"session_id\":\"{sid}\"{extra},\"tool_input\":{{\"command\":\"{}\",\"description\":\"d\"}}}}",
        command.replace('\\', "\\\\").replace('"', "\\\"")
    )
}

fn seeded(name: &str) -> PathBuf {
    let h = home(name);
    assert!(cmd(&h, &["starter", "--apply"]).output().unwrap().status.success());
    h
}

#[test]
fn rewrites_with_updated_input_and_a_note() {
    let h = seeded("rewrite");
    let out = guard(&h, &[], &payload("rm -rf $BUILD/out", "", "s1"));
    assert!(out.contains("\"updatedInput\":{\"command\":\"rm -rf \\\"${BUILD:?}\\\"/out\",\"description\":\"d\"}"), "{out}");
    assert!(out.contains("Instinct rewrote: rm -rf $BUILD/out -> rm -rf"), "{out}");
    assert!(!out.contains("permissionDecision"), "must not change the user's permission flow: {out}");
    // the rewrite applies on every call, though the lesson text is shown once per session
    let again = guard(&h, &[], &payload("git push -f origin main", "", "s1"));
    assert!(again.contains("--force-with-lease origin main"), "{again}");
    let twice = guard(&h, &[], &payload("rm -rf $BUILD/out", "", "s1"));
    assert!(twice.contains("\"updatedInput\""), "{twice}");
}

#[test]
fn safe_commands_are_not_touched() {
    let h = seeded("safe");
    for c in ["ls -la", "rm -rf ./build", "git push --force-with-lease", "rm -rf \"${B:?}\"/x", "git push origin main"] {
        let out = guard(&h, &[], &payload(c, "", "s2"));
        assert!(!out.contains("updatedInput"), "{c}: {out}");
    }
}

#[test]
fn off_switch_and_codex() {
    let h = seeded("off");
    let off = guard(&h, &[("INSTINCT_FIX", "0")], &payload("rm -rf $BUILD/out", "", "s3"));
    assert!(!off.contains("updatedInput") && !off.contains("Instinct rewrote"), "{off}");
    // Codex payloads carry turn_id: warning only, with the safe form named
    let codex = guard(&h, &[], &payload("git push -f", ",\"turn_id\":\"t1\"", "s4"));
    assert!(!codex.contains("updatedInput"), "{codex}");
    assert!(codex.contains("Instinct would rewrite: git push -f -> git push --force-with-lease"), "{codex}");
}

#[test]
fn dry_run_shows_the_change_and_runs_nothing() {
    let h = home("dry");
    let out = cmd(&h, &["fix", "--dry-run", "rm -rf $X/y"]).output().unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("rewrite: rm -rf \"${X:?}\"/y"), "{text}");
    let none = cmd(&h, &["fix", "--dry-run", "ls"]).output().unwrap();
    assert!(String::from_utf8(none.stdout).unwrap().starts_with("no change: ls"));
    assert!(!cmd(&h, &["fix", "rm -rf x"]).output().unwrap().status.success());
}

#[test]
fn a_bank_without_the_starter_lessons_gets_no_rewrites() {
    let h = home("nostarter");
    // an existing bank with one unrelated lesson: guard must not rewrite on its own
    assert!(cmd(&h, &["bank", "--title", "t", "--when", "w", "--found", "f", "--how", "h", "--evidence", "e"]).output().unwrap().status.success());
    let out = guard(&h, &[], &payload("rm -rf \"$X\"/y", "", "n1"));
    assert!(!out.contains("updatedInput"), "{out}");
}

#[test]
fn quoted_and_prefixed_variables_are_guarded() {
    let h = seeded("quoted");
    let a = guard(&h, &[], &payload("rm -rf ~/$DIR", "", "q1"));
    assert!(a.contains("\"command\":\"rm -rf ~/\\\"${DIR:?}\\\"\""), "{a}");
    let b = guard(&h, &[], &payload("rm -rf \"$DIR\"/x", "", "q2"));
    assert!(b.contains("\"command\":\"rm -rf \\\"${DIR:?}\\\"/x\""), "{b}");
    let c = guard(&h, &[], &payload("while pgrep -f foo; do sleep 2; done", "", "q3"));
    assert!(c.contains("\"command\":\"while pgrep -A -f foo; do sleep 2; done\""), "{c}");
}
