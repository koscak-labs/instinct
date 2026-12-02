//! The opt-in lesson index (`INSTINCT_INDEX=1` / `instinct prompt --index`) and `instinct show`.
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_instinct")
}

fn store(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("instinct-index-{}-{}-{name}", std::process::id(), uniq()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("bank.hxdb")
}

/// Runs the binary; returns (exit code, stdout, stderr). `env` is a list of extra variables.
fn run(store: &PathBuf, env: &[(&str, &str)], args: &[&str], stdin: &str) -> (i32, String, String) {
    let mut c = Command::new(bin());
    c.args(args).env_remove("INSTINCT_STORE").env_remove("INSTINCT_INDEX").env("INSTINCT_STORE", store);
    for (k, v) in env {
        c.env(k, v);
    }
    let mut child = c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    if let Err(e) = child.stdin.take().unwrap().write_all(stdin.as_bytes()) {
        assert_eq!(e.kind(), std::io::ErrorKind::BrokenPipe, "unexpected write error: {e}");
    }
    let out = child.wait_with_output().unwrap();
    (out.status.code().unwrap(), String::from_utf8(out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap())
}

fn bank(store: &PathBuf, title: &str, when: &str, tags: Option<&str>) -> String {
    let mut args = vec!["bank", "--title", title, "--when", when, "--found", "f", "--how", "use the vendored dir", "--evidence", "seen twice"];
    if let Some(t) = tags {
        args.extend(["--tags", t]);
    }
    let (code, out, err) = run(store, &[], &args, "");
    assert_eq!(code, 0, "{out}{err}");
    out.split_whitespace().nth(1).unwrap().to_owned()
}

fn prompt(sid: &str, text: &str) -> String {
    format!("{{\"session_id\":\"{sid}\",\"prompt\":\"{text}\"}}")
}

const HEADER: &str = "Instinct lessons: if one fits, run `instinct show ID` for the method";
const UNRELATED: &str = "please summarise the meeting notes";

fn sessions_text(store: &PathBuf) -> String {
    let mut p = store.as_os_str().to_owned();
    p.push(".sessions");
    std::fs::read_to_string(PathBuf::from(p)).unwrap_or_default()
}

#[test]
fn off_by_default_output_is_byte_identical_and_nothing_is_recorded() {
    let s = store("off");
    bank(&s, "Pin the lockfile", "A release build resolves dependencies", Some("qqqq wwww"));
    let (c0, plain, e0) = run(&s, &[], &["prompt"], &prompt("a", UNRELATED));
    let (c1, zero, _) = run(&s, &[("INSTINCT_INDEX", "0")], &["prompt"], &prompt("b", UNRELATED));
    let (c2, empty, _) = run(&s, &[("INSTINCT_INDEX", "")], &["prompt"], &prompt("c", UNRELATED));
    assert_eq!((c0, c1, c2), (0, 0, 0));
    assert!(e0.is_empty(), "{e0}");
    assert_eq!(plain, zero);
    assert_eq!(plain, empty);
    assert!(!plain.contains(HEADER));
    assert!(!sessions_text(&s).contains("\tI\t"), "{}", sessions_text(&s));
}

#[test]
fn the_first_prompt_of_a_session_gets_the_index_and_later_ones_do_not() {
    let s = store("once");
    let a = bank(&s, "Pin the lockfile", "A release build resolves dependencies", Some("qqqq wwww"));
    let b = bank(&s, "Warm the registry", "The build host has no network access", Some("eeee rrrr"));
    let env = [("INSTINCT_INDEX", "1")];
    let (code, first, err) = run(&s, &env, &["prompt"], &prompt("sess", UNRELATED));
    assert_eq!(code, 0, "{err}");
    assert!(err.is_empty(), "{err}");
    let lines: Vec<&str> = first.lines().collect();
    assert_eq!(lines[0], HEADER, "{first}");
    assert_eq!(lines.len(), 3, "{first}");
    assert!(lines[1..].iter().any(|l| *l == format!("{a} | Pin the lockfile | A release build resolves dependencies")), "{first}");
    assert!(lines[1..].iter().any(|l| *l == format!("{b} | Warm the registry | The build host has no network access")), "{first}");
    // Same session, later prompt: exactly what the hook prints with the index off.
    let (_, second, _) = run(&s, &env, &["prompt"], &prompt("sess", UNRELATED));
    let (_, baseline, _) = run(&s, &[], &["prompt"], &prompt("sess", UNRELATED));
    assert_eq!(second, baseline);
    assert!(!second.contains(HEADER));
    // A new session gets it again.
    let (_, other, _) = run(&s, &env, &["prompt"], &prompt("sess2", UNRELATED));
    assert!(other.starts_with(HEADER), "{other}");
    // One ledger line per session, no lesson text.
    let ledger = sessions_text(&s);
    assert_eq!(ledger.lines().filter(|l| l.contains("\tI\t")).count(), 2, "{ledger}");
    assert!(!ledger.contains("Pin the lockfile"), "{ledger}");
}

#[test]
fn the_flag_works_like_the_environment_variable() {
    let s = store("flag");
    bank(&s, "Pin the lockfile", "A release build resolves dependencies", None);
    let (code, out, err) = run(&s, &[], &["prompt", "--index"], &prompt("f", UNRELATED));
    assert_eq!(code, 0, "{err}");
    assert!(out.starts_with(HEADER), "{out}");
}

#[test]
fn without_a_session_id_there_is_no_index() {
    let s = store("nosid");
    bank(&s, "Pin the lockfile", "A release build resolves dependencies", None);
    let (code, out, _) = run(&s, &[("INSTINCT_INDEX", "1")], &["prompt"], &format!("{{\"prompt\":\"{UNRELATED}\"}}"));
    assert_eq!(code, 0);
    assert!(!out.contains(HEADER), "{out}");
}

#[test]
fn the_index_comes_before_the_recalled_lesson() {
    let s = store("withrecall");
    let a = bank(&s, "Cargo registry mirror outage", "the cargo registry mirror is down", Some("qqqq wwww"));
    let (code, out, _) = run(&s, &[("INSTINCT_INDEX", "1")], &["prompt"], &prompt("r", "the cargo registry mirror is down again"));
    assert_eq!(code, 0);
    let (idx, rest) = out.split_once("\n\n").expect(&out);
    assert!(idx.starts_with(HEADER) && idx.contains(&a), "{out}");
    assert!(rest.contains("HOW: use the vendored dir"), "{out}");
    // The recalled part is what the hook prints without the index.
    let s2 = store("withrecall-off");
    bank(&s2, "Cargo registry mirror outage", "the cargo registry mirror is down", Some("qqqq wwww"));
    let (_, plain, _) = run(&s2, &[], &["prompt"], &prompt("r", "the cargo registry mirror is down again"));
    assert_eq!(rest.replace(&a, "ID"), plain.replace(&bank_id(&s2), "ID"));
}

fn bank_id(store: &PathBuf) -> String {
    let (_, out, _) = run(store, &[], &["recall", "--q", "cargo registry mirror", "--k", "1"], "");
    out.split(|c| c == '[' || c == ']').nth(1).unwrap().to_owned()
}

#[test]
fn eighty_long_lessons_fit_in_six_kilobytes_strongest_first() {
    let s = store("budget");
    let mut ids = Vec::new();
    for i in 0..80 {
        let title = format!("Lesson number {i} about a rather long and winding title for the budget test");
        let when = format!("When situation {i} happens in a pipeline that keeps being described with many many words so that the cell must be cut down to fit");
        ids.push(bank(&s, &title, &when, None));
    }
    // Make the last lesson the strongest.
    let last = ids[79].clone();
    let (code, out, err) = run(&s, &[], &["hit", &last, "--note", "paid off"], "");
    assert_eq!(code, 0, "{out}{err}");
    let (code, block, err) = run(&s, &[("INSTINCT_INDEX", "1")], &["prompt"], &prompt("big", UNRELATED));
    assert_eq!(code, 0, "{err}");
    assert!(block.len() <= 6 * 1024, "{} bytes", block.len());
    let lines: Vec<&str> = block.lines().collect();
    assert_eq!(lines[0], HEADER);
    assert_eq!(lines.len(), 81, "every lesson is listed when the narrower columns fit: {}", lines.len());
    assert!(lines[1].starts_with(&format!("{last} | ")), "{}", lines[1]);
    for l in &lines[1..] {
        let cols: Vec<&str> = l.split(" | ").collect();
        assert_eq!(cols.len(), 3, "{l}");
        assert!(cols[0].starts_with("in-"), "{l}");
    }
}

#[test]
fn too_many_lessons_drop_the_weakest_not_the_budget() {
    let s = store("overflow");
    let mut ids = Vec::new();
    for i in 0..400 {
        ids.push(bank(&s, &format!("Lesson {i} with a title"), &format!("situation {i} happens"), None));
    }
    let (code, _, _) = run(&s, &[], &["hit", &ids[399], "--note", "x"], "");
    assert_eq!(code, 0);
    let (_, block, _) = run(&s, &[("INSTINCT_INDEX", "1")], &["prompt"], &prompt("o", UNRELATED));
    assert!(block.len() <= 6 * 1024, "{} bytes", block.len());
    assert!(block.lines().count() < 401);
    assert!(block.lines().nth(1).unwrap().starts_with(&ids[399]));
}

#[test]
fn quiet_lessons_are_left_out_of_the_index() {
    let s = store("quiet");
    let good = bank(&s, "Good lesson", "a situation", None);
    let bad = bank(&s, "Misleading lesson", "another situation", None);
    for _ in 0..2 {
        let (code, _, err) = run(&s, &[], &["miss", &bad, "--note", "wrong"], "");
        assert_eq!(code, 0, "{err}");
    }
    let (_, block, _) = run(&s, &[("INSTINCT_INDEX", "1")], &["prompt"], &prompt("q", UNRELATED));
    assert!(block.contains(&good), "{block}");
    assert!(!block.contains(&bad), "{block}");
}

#[test]
fn an_empty_bank_gets_no_index() {
    let s = store("empty");
    let (code, out, _) = run(&s, &[("INSTINCT_INDEX", "1"), ("INSTINCT_STARTER", "0")], &["prompt"], &prompt("e", UNRELATED));
    assert_eq!(code, 0);
    assert!(!out.contains(HEADER), "{out}");
}

#[test]
fn show_prints_the_lessons_the_way_recall_does() {
    let s = store("show");
    let a = bank(&s, "Cargo registry mirror outage", "the cargo registry mirror is down", Some("qqqq wwww"));
    let b = bank(&s, "Second lesson", "another situation entirely", None);
    let (code, one, err) = run(&s, &[], &["show", &a], "");
    assert_eq!(code, 0, "{err}");
    let (_, recall, _) = run(&s, &[], &["recall", "--q", "the cargo registry mirror is down", "--k", "1"], "");
    assert_eq!(one.trim_end(), recall.trim_end());
    let (code, two, _) = run(&s, &[], &["show", &a, &b], "");
    assert_eq!(code, 0);
    assert!(two.starts_with(one.trim_end()), "{two}");
    assert!(two.contains(&format!("[{b}] Second lesson")), "{two}");
    assert!(two.contains("\n\n"), "{two}");
}

#[test]
fn show_fails_on_an_unknown_id_and_on_no_id() {
    let s = store("showerr");
    let a = bank(&s, "One lesson", "a situation", None);
    let (code, out, err) = run(&s, &[], &["show", "in-nope"], "");
    assert_eq!(code, 2, "{out}");
    assert!(err.contains("no lesson in-nope"), "{err}");
    let (code, _, err) = run(&s, &[], &["show", &a, "in-nope"], "");
    assert_eq!(code, 2);
    assert!(err.contains("no lesson in-nope"), "{err}");
    let (code, _, err) = run(&s, &[], &["show"], "");
    assert_eq!(code, 2);
    assert!(err.contains("usage: show"), "{err}");
}

fn fixture(name: &str) -> String {
    format!("{}/tests/fixtures/transcripts/{name}", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn mined_lessons_stay_out_of_the_index_until_a_hit_unlocks_them() {
    let dir = std::env::temp_dir().join(format!("instinct-index-{}-{}-mined", std::process::id(), uniq()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let s = dir.join("bank.jsonl");
    let (code, out, err) = run(&s, &[("INSTINCT_STARTER", "0")], &["mine", &fixture("claude-correction.jsonl"), "--apply"], "");
    assert_eq!(code, 0, "{out}{err}");
    let env = [("INSTINCT_INDEX", "1"), ("INSTINCT_STARTER", "0")];
    let (_, first, _) = run(&s, &env, &["prompt"], &prompt("m1", UNRELATED));
    assert!(!first.contains(HEADER), "an unconfirmed mined lesson was indexed: {first}");
    let id = std::fs::read_to_string(&s).unwrap().split("\"id\":\"").nth(1).and_then(|t| t.split('"').next()).unwrap().to_owned();
    let (code, _, err) = run(&s, &env, &["hit", &id], "");
    assert_eq!(code, 0, "{err}");
    let (_, second, _) = run(&s, &env, &["prompt"], &prompt("m2", UNRELATED));
    assert!(second.starts_with(HEADER) && second.contains(&id), "{second}");
}

#[test]
fn project_bank_lessons_are_indexed_and_can_be_shown() {
    let dir = std::env::temp_dir().join(format!("instinct-index-{}-{}-team", std::process::id(), uniq()));
    let _ = std::fs::remove_dir_all(&dir);
    let repo = dir.join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    let store = dir.join("home").join("bank.jsonl");
    std::fs::create_dir_all(store.parent().unwrap()).unwrap();
    let at = |args: &[&str], stdin: &str| -> (i32, String, String) {
        let mut child = Command::new(bin())
            .current_dir(&repo)
            .args(args)
            .env("INSTINCT_STORE", &store)
            .env("HOME", dir.join("home"))
            .env("INSTINCT_STARTER", "0")
            .env("INSTINCT_INDEX", "1")
            .env_remove("INSTINCT_TEAM")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let _ = child.stdin.take().unwrap().write_all(stdin.as_bytes());
        let out = child.wait_with_output().unwrap();
        (out.status.code().unwrap(), String::from_utf8(out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap())
    };
    let init = Command::new("git").current_dir(&repo).args(["init", "-q"]).output().unwrap();
    assert!(init.status.success());
    let (code, out, err) = at(&["team", "init"], "");
    assert_eq!(code, 0, "{out}{err}");
    let (code, out, err) = at(&["bank", "--team", "--title", "Drain the queue first", "--when", "migrating while the queue drains", "--found", "f", "--how", "pause the workers", "--evidence", "seen"], "");
    assert_eq!(code, 0, "{out}{err}");
    let team_id = out.split_whitespace().nth(1).unwrap().to_owned();
    // A Windows path holds backslashes, which a JSON string must escape; Claude Code sends valid JSON.
    let cwd = repo.display().to_string().replace('\\', "\\\\");
    let event = format!("{{\"session_id\":\"t1\",\"cwd\":\"{cwd}\",\"prompt\":\"{UNRELATED}\"}}");
    let (code, block, err) = at(&["prompt"], &event);
    assert_eq!(code, 0, "stderr: {err}");
    assert!(block.starts_with(HEADER), "stdout: {block:?} stderr: {err:?} event: {event}");
    assert!(
        block.contains(&format!("{team_id} | Drain the queue first | migrating while the queue drains")),
        "stdout: {block:?} stderr: {err:?}"
    );
    let (code, shown, err) = at(&["show", &team_id], "");
    assert_eq!(code, 0, "{err}");
    assert!(shown.contains("HOW: pause the workers"), "{shown}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A number no other call in this test process has seen, so parallel tests never share a folder.
fn uniq() -> usize {
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}
