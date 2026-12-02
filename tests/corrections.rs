//! Learning from corrections: the detector through the real `instinct prompt` hook, the once-per-session
//! line, the opt-out, and the way it shares a prompt with the verdict follow-up.
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_instinct")
}

fn store(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("instinct-corrections-{}-{}-{name}", std::process::id(), uniq()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("bank.hxdb")
}

/// Runs the binary with stdin and extra env; returns (exit code, stdout). Stderr must stay empty.
fn run_env(store: &PathBuf, args: &[&str], stdin: &str, env: &[(&str, &str)]) -> (i32, String) {
    let mut c = Command::new(bin());
    c.args(args).env("INSTINCT_STORE", store).env_remove("INSTINCT_CORRECTIONS").env_remove("INSTINCT_EXPLORE").env_remove("INSTINCT_PROJECT");
    for (k, v) in env {
        c.env(k, v);
    }
    let mut child = c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    if let Err(e) = child.stdin.take().unwrap().write_all(stdin.as_bytes()) {
        assert_eq!(e.kind(), std::io::ErrorKind::BrokenPipe, "unexpected write error: {e}");
    }
    let out = child.wait_with_output().unwrap();
    (out.status.code().unwrap(), String::from_utf8(out.stdout).unwrap())
}

fn run(store: &PathBuf, args: &[&str], stdin: &str) -> (i32, String) {
    run_env(store, args, stdin, &[])
}

fn bank(store: &PathBuf) -> String {
    let (code, out) = run(
        store,
        &["bank", "--title", "Cargo registry mirror outage", "--when", "zzzz yyyy", "--found", "f", "--how", "use the vendored dir",
          "--evidence", "seen twice", "--tags", "qqqq wwww"],
        "",
    );
    assert_eq!(code, 0, "{out}");
    out.split_whitespace().nth(1).unwrap().to_owned()
}

fn prompt(sid: &str, text: &str) -> String {
    let text = text.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n");
    format!("{{\"session_id\":\"{sid}\",\"prompt\":\"{text}\"}}")
}

const MARK: &str = "Instinct: this message may correct something you did.";
const LESSON_PROMPT: &str = "the cargo registry mirror is down again";

#[test]
fn the_hook_line_names_the_exact_bank_command_and_the_way_out() {
    let s = store("line");
    bank(&s);
    let (code, out) = run(&s, &["prompt"], &prompt("a", "No, use pnpm, not npm."));
    assert_eq!(code, 0);
    assert!(out.contains(MARK), "{out}");
    assert!(
        out.contains("instinct bank --title '…' --when 'WHEN' --found 'user correction' --how 'HOW' --evidence 'user correction in this session'"),
        "{out}"
    );
    assert!(out.contains("where WHEN is the situation"), "{out}");
    assert!(out.contains("HOW is the user's rule"), "{out}");
    assert!(out.contains("If it is not a reusable rule, ignore this line and say nothing about it."), "{out}");
    assert_eq!(out.matches("Instinct:").count(), 1, "one Instinct line: {out}");
}

#[test]
fn the_line_comes_once_per_session_and_is_recorded_in_the_sessions_ledger() {
    let s = store("once");
    bank(&s);
    let (_, first) = run(&s, &["prompt"], &prompt("a", "No, use pnpm, not npm."));
    assert!(first.contains(MARK), "{first}");
    let (code, second) = run(&s, &["prompt"], &prompt("a", "I told you, the tests live in tests/."));
    assert_eq!(code, 0);
    assert!(!second.contains(MARK), "asked twice: {second}");
    // Another session is asked again.
    let (_, other) = run(&s, &["prompt"], &prompt("b", "No, use pnpm, not npm."));
    assert!(other.contains(MARK), "{other}");
    let rec = std::fs::read_to_string(format!("{}.sessions", s.display())).unwrap();
    let rows: Vec<&str> = rec.lines().collect();
    assert_eq!(rows.len(), 2, "{rec}");
    for (row, sid) in rows.iter().zip(["a", "b"]) {
        let f: Vec<&str> = row.split('\t').collect();
        assert_eq!((f[1], f[2], f[3]), (sid, "C", "-"), "{rec}");
        assert!(f[0].parse::<u64>().is_ok(), "{rec}");
    }
}

#[test]
fn an_explicit_project_preference_can_be_captured_before_a_mistake() {
    let s = store("preference");
    let rule = "For this project, always lead customer updates with the decision.";
    let (_, out) = run(&s, &["prompt"], &prompt_in("desk", rule, "/work/desk"));
    assert!(out.contains("instinct default ID --project '/work/desk'"), "{out}");
    let (_, repeat) = run(&s, &["prompt"], &prompt_in("desk", rule, "/work/desk"));
    assert!(repeat.trim().is_empty(), "{repeat}");
    for (i, ordinary) in [
        "Lead this customer update with the decision.",
        "For this project, always lead customer updates with the decision?",
        "Rewrite the sentence: For this project, always lead customer updates with the decision.",
        "For this project, use the example in this draft.",
        "For this projection always use metric units.",
    ].iter().enumerate() {
        let (_, text) = run(&s, &["prompt"], &prompt_in(&format!("other-{i}"), ordinary, "/work/desk"));
        assert!(text.trim().is_empty(), "{ordinary}: {text}");
    }
    let (_, no_scope) = run(&s, &["prompt"], &prompt("no-scope", rule));
    assert!(!no_scope.contains("instinct default"), "{no_scope}");
}

#[test]
fn old_ledger_lines_stay_readable_next_to_the_new_one() {
    let s = store("old");
    let id = bank(&s);
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    std::fs::write(
        format!("{}.sessions", s.display()),
        format!("{}\ta\tD\t{id}\n{}\ta\tR\t-\n", now - 30, now - 20),
    )
    .unwrap();
    // The old lines already hold a delivery and a settled reminder for "a"; a correction is still asked once.
    let (_, out) = run(&s, &["prompt"], &prompt("a", "Stop adding comments to everything."));
    assert!(out.contains(MARK), "{out}");
    let (_, again) = run(&s, &["prompt"], &prompt("a", "Stop adding comments to everything."));
    assert!(!again.contains(MARK), "{again}");
    let rec = std::fs::read_to_string(format!("{}.sessions", s.display())).unwrap();
    assert!(rec.contains(&format!("\ta\tD\t{id}\n")), "{rec}");
    assert_eq!(rec.lines().count(), 3, "{rec}");
}

#[test]
fn opt_out_with_instinct_corrections_zero_is_silent_and_writes_nothing() {
    let s = store("optout");
    bank(&s);
    let (code, out) = run_env(&s, &["prompt"], &prompt("a", "No, use pnpm, not npm."), &[("INSTINCT_CORRECTIONS", "0")]);
    assert_eq!(code, 0);
    assert!(!out.contains("Instinct:"), "{out}");
    assert!(!PathBuf::from(format!("{}.sessions", s.display())).exists());
    // Any other value leaves it on.
    let (_, on) = run_env(&s, &["prompt"], &prompt("a", "No, use pnpm, not npm."), &[("INSTINCT_CORRECTIONS", "1")]);
    assert!(on.contains(MARK), "{on}");
}

#[test]
fn without_a_session_id_nothing_can_be_asked_once_so_nothing_is_asked() {
    let s = store("nosid");
    bank(&s);
    let (code, out) = run(&s, &["prompt"], "{\"prompt\":\"No, use pnpm, not npm.\"}");
    assert_eq!(code, 0);
    assert!(!out.contains("Instinct:"), "{out}");
}

#[test]
fn a_correction_reaches_the_agent_even_when_a_verdict_is_pending() {
    let s = store("verdict");
    let id = bank(&s);
    let (_, first) = run(&s, &["prompt"], &prompt("a", LESSON_PROMPT));
    assert!(first.contains(&id), "{first}");
    let (_, second) = run(&s, &["prompt"], &prompt_in("a", "No, use pnpm, not npm.", "/work/app"));
    assert!(second.contains(MARK), "{second}");
    assert!(second.contains("explicitly sets a continuing default"), "{second}");
    assert!(second.contains("instinct default ID --project '/work/app'"), "{second}");
    assert!(!second.contains("instinct hit"), "{second}");
    // The correction will never be repeated. The next ordinary prompt can still ask about the old lesson.
    let (_, third) = run(&s, &["prompt"], &prompt("a", "What time is it?"));
    assert!(third.contains(&format!("instinct hit {id}")), "{third}");
    assert!(!third.contains(MARK), "{third}");
    let (_, fourth) = run(&s, &["prompt"], &prompt("a", "Stop adding comments."));
    assert!(!fourth.contains("Instinct:"), "{fourth}");
}

#[test]
fn the_correction_line_follows_a_lesson_on_the_same_prompt() {
    let s = store("withlesson");
    let id = bank(&s);
    let (_, out) = run(&s, &["prompt"], &prompt("a", &format!("No, use pnpm. {LESSON_PROMPT}")));
    assert!(out.contains(&id), "{out}");
    assert!(out.contains(MARK), "{out}");
    assert!(out.find(&id).unwrap() < out.find(MARK).unwrap(), "{out}");
}

#[test]
fn non_correction_prompts_are_unchanged_by_the_feature() {
    for (i, text) in [LESSON_PROMPT, "Add a retry to the fetch helper.", "no rush, whenever you get to it", "hello"].iter().enumerate() {
        let s = store(&format!("plain{i}"));
        bank(&s);
        let (_, off) = run_env(&s, &["prompt"], &prompt("a", text), &[("INSTINCT_CORRECTIONS", "0")]);
        let rec_off = std::fs::read_to_string(format!("{}.sessions", s.display())).unwrap_or_default();
        let t = store(&format!("plain-on{i}"));
        bank(&t);
        let (_, on) = run(&t, &["prompt"], &prompt("a", text));
        let rec_on = std::fs::read_to_string(format!("{}.sessions", t.display())).unwrap_or_default();
        // Lesson ids are content hashes, so the two banks agree byte for byte.
        assert_eq!(on, off, "{text}");
        assert_eq!(rec_on.split('\t').nth(2), rec_off.split('\t').nth(2), "{text}");
        assert!(!rec_on.contains("\tC\t"), "{rec_on}");
    }
}

#[test]
fn the_hook_always_exits_zero_even_on_garbage() {
    let s = store("garbage");
    bank(&s);
    for input in ["", "not json", "{\"prompt\":42}", "{\"session_id\":\"a\"}"] {
        let (code, _) = run(&s, &["prompt"], input);
        assert_eq!(code, 0, "{input}");
    }
}

fn detect(s: &PathBuf, n: usize, text: &str) -> bool {
    let (code, out) = run(s, &["prompt"], &prompt(&format!("d{n}"), text));
    assert_eq!(code, 0);
    out.contains(MARK)
}

#[test]
fn detector_cases_through_the_hook() {
    let s = store("cases");
    bank(&s);
    let yes = [
        "No, use pnpm, not npm.",
        "I told you, the tests live in tests/.",
        "That's the wrong file, the config is in config/app.toml.",
        "Stop adding comments to everything.",
        "You keep using npm. This repo uses pnpm.",
        "that's not what I asked for",
        "Don't mock the clock, use the fake time helper.",
        "I did not ask you to change the tests.",
        "dude what the hell, i said dont touch main",
        "why did you delete the tests",
        "nope",
        "too long, cut it in half",
        "great, now nothing builds",
        "it's not running, check the logs",
    ];
    let no = [
        "no rush, whenever you get to it",
        "Don't forget to add tests for the new endpoint.",
        "Is there no way to make this faster?",
        "Sorry, I meant pnpm, typo in my last message.",
        "Can you run the tests again?",
        "Why is the build failing on Windows?",
        "No problem, that works for me.",
        "Add a retry to the fetch helper.",
        "oops, wrong paste. ignore that",
        "dude nice",
        "perfect ship it",
        "yes do it",
        "why does the cache use LRU?",
        "stop the dev server and run the tests again",
        "no worries",
        "error: cannot find module foo. can you fix it",
        "",
    ];
    for (i, t) in yes.iter().enumerate() {
        assert!(detect(&s, i, t), "missed: {t}");
    }
    for (i, t) in no.iter().enumerate() {
        assert!(!detect(&s, 100 + i, t), "false alarm: {t}");
    }
}

#[test]
fn dev_set_end_to_end_meets_the_target() {
    let s = store("devset");
    bank(&s);
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/corrections-dev.tsv")).unwrap();
    let (mut tp, mut fp, mut miss, mut tn) = (0, 0, 0, 0);
    for (i, line) in text.lines().filter(|l| !l.trim().is_empty()).enumerate() {
        let (label, msg) = line.split_once('|').unwrap();
        match (label, detect(&s, i, msg)) {
            ("yes", true) => tp += 1,
            ("yes", false) => miss += 1,
            ("no", true) => fp += 1,
            _ => tn += 1,
        }
    }
    let p = tp as f64 / (tp + fp).max(1) as f64;
    let r = tp as f64 / (tp + miss).max(1) as f64;
    let fa = fp as f64 * 100.0 / (fp + tn).max(1) as f64;
    assert!(p >= 0.97 && r >= 0.90 && fa <= 1.0, "dev precision {p:.3} recall {r:.3} false alarms per 100 non-corrections {fa:.2}");
}

fn prompt_in(sid: &str, text: &str, cwd: &str) -> String {
    let cwd = cwd.replace('\\', "\\\\").replace('"', "\\\"");
    format!("{{\"session_id\":\"{sid}\",\"cwd\":\"{cwd}\",\"prompt\":\"{text}\"}}")
}

/// The backticked `instinct bank ...` command from a hook line.
fn template(out: &str) -> String {
    let start = out.find("`instinct bank").expect(out) + 1;
    let end = start + out[start..].find('`').unwrap();
    out[start..end].to_owned()
}

#[test]
fn the_template_carries_the_shell_quoted_cwd_and_the_scope_advice() {
    let s = store("cwd");
    bank(&s);
    let (_, out) = run(&s, &["prompt"], &prompt_in("a", "No, use pnpm, not npm.", "/work/app"));
    assert!(template(&out).ends_with("--evidence 'user correction in this session' --project '/work/app'"), "{out}");
    assert!(out.contains("Keep --project when the rule is about this project"), "{out}");
    assert!(out.contains("drop it only when the rule holds in every project"), "{out}");
    // A single quote in the path is closed, escaped and reopened.
    let (_, quoted) = run(&s, &["prompt"], &prompt_in("b", "No, use pnpm, not npm.", "/home/o'neil/app"));
    assert!(template(&quoted).ends_with("--project '/home/o'\\''neil/app'"), "{quoted}");
}

#[test]
fn no_cwd_means_no_project_flag() {
    let s = store("nocwd");
    bank(&s);
    let (_, out) = run(&s, &["prompt"], &prompt("a", "No, use pnpm, not npm."));
    assert!(out.contains(MARK), "{out}");
    assert!(!out.contains("--project"), "{out}");
    assert!(!out.contains("Keep --project"), "{out}");
}

#[test]
fn a_lesson_banked_from_the_template_is_delivered_only_in_its_own_project() {
    let s = store("scope");
    // An existing bank, so the hook answers in plain text and not the first-run JSON form.
    let (code, _) = run(&s, &["bank", "--title", "Unrelated note", "--when", "mmmm nnnn", "--found", "f", "--how", "h", "--evidence", "e"], "");
    assert_eq!(code, 0);
    let home = "/work/o'neil app";
    let (_, out) = run(&s, &["prompt"], &prompt_in("a", "No, use pnpm, not npm.", home));
    let cmd = template(&out)
        .replacen("instinct bank", &format!("'{}' bank", bin()), 1)
        .replace("--title '…'", "--title 'Cargo registry mirror outage'")
        .replace("--when 'WHEN'", "--when 'zzzz yyyy' --tags 'qqqq wwww'")
        .replace("--how 'HOW'", "--how 'use pnpm here'");
    let done = Command::new("sh").arg("-c").arg(&cmd).env("INSTINCT_STORE", &s).env_remove("INSTINCT_PROJECT").output().unwrap();
    assert!(done.status.success(), "{cmd}: {}", String::from_utf8_lossy(&done.stderr));
    let id = String::from_utf8(done.stdout).unwrap().split_whitespace().nth(1).unwrap().to_owned();
    let (_, same) = run(&s, &["prompt"], &prompt_in("b", LESSON_PROMPT, home));
    assert!(same.contains(&id), "own project: {same}");
    let (_, other) = run(&s, &["prompt"], &prompt_in("c", LESSON_PROMPT, "/work/npm-project"));
    assert!(!other.contains(&id), "leaked into another project: {other}");
    let (_, none) = run(&s, &["prompt"], &prompt("d", LESSON_PROMPT));
    assert!(!none.contains(&id), "leaked without a cwd: {none}");
}

/// A number no other call in this test process has seen, so parallel tests never share a folder.
fn uniq() -> usize {
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}
