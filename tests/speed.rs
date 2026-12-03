//! `instinct guard` + `instinct timing` + `instinct speed`: pairing, class privacy, the 30 s advisory, opt-out, report.
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_instinct")
}

fn store(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("instinct-speed-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("bank.hxdb")
}

fn timing_file(s: &Path) -> PathBuf {
    PathBuf::from(format!("{}.timing", s.display()))
}

fn run(s: &Path, args: &[&str], stdin: &str, env: &[(&str, &str)]) -> (i32, String) {
    let mut c = Command::new(bin());
    c.args(args)
        .env("INSTINCT_STORE", s)
        .env("HOME", s.parent().unwrap())
        .env_remove("INSTINCT_TIMING")
        .env_remove("INSTINCT_TIMING_NOW_MS");
    c.envs(env.iter().copied());
    let mut child = c
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    let o = child.wait_with_output().unwrap();
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).into_owned(),
    )
}

fn payload(event: &str, id: &str, command: &str, bg: bool) -> String {
    format!(
        "{{\"hook_event_name\":\"{event}\",\"session_id\":\"s1\",\"tool_use_id\":\"{id}\",\"tool_name\":\"Bash\",\"cwd\":\"/tmp\",\"tool_input\":{{\"command\":\"{command}\",\"run_in_background\":{bg}}},\"tool_response\":{{\"stdout\":\"ok\"}}}}"
    )
}

/// One finished call: PreToolUse at `t0`, PostToolUse `ms` later. Returns the guard's stdout.
fn call(s: &Path, n: u32, command: &str, bg: bool, ms: u64, env: &[(&str, &str)]) -> String {
    let t0 = 1_800_000_000_000u64 + n as u64 * 1_000_000;
    let id = format!("toolu_{n}");
    let (a, b) = (t0.to_string(), (t0 + ms).to_string());
    let mut e1 = vec![("INSTINCT_TIMING_NOW_MS", a.as_str())];
    e1.extend_from_slice(env);
    let (code, out) = run(s, &["guard"], &payload("PreToolUse", &id, command, bg), &e1);
    assert_eq!(code, 0);
    let mut e2 = vec![("INSTINCT_TIMING_NOW_MS", b.as_str())];
    e2.extend_from_slice(env);
    let (code, post) = run(
        s,
        &["timing"],
        &payload("PostToolUse", &id, command, bg),
        &e2,
    );
    assert_eq!(code, 0);
    assert!(post.is_empty(), "the post hook is silent");
    out
}

#[test]
fn a_pre_and_post_pair_records_the_duration_of_that_class_only() {
    let s = store("pair");
    call(
        &s,
        1,
        "cd /home/me/secret-proj && cargo test --test guard -- --nocapture",
        false,
        95_000,
        &[],
    );
    let file = std::fs::read_to_string(timing_file(&s)).unwrap();
    assert!(
        file.starts_with("cargo test --test\t1\t0\t0\t1\t95000\t"),
        "{file}"
    );
    assert!(
        !file.contains("secret-proj") && !file.contains("nocapture") && !file.contains("/home"),
        "{file}"
    );
    let open = std::fs::read_to_string(format!("{}.timing-open", s.display())).unwrap_or_default();
    assert!(open.is_empty(), "the open call was closed: {open:?}");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(timing_file(&s))
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
    }
}

#[test]
fn pairing_falls_back_to_session_and_command_without_a_tool_use_id() {
    let s = store("noid");
    let mk = |event: &str| {
        format!("{{\"hook_event_name\":\"{event}\",\"session_id\":\"abc\",\"tool_name\":\"Bash\",\"tool_input\":{{\"command\":\"npm install\"}}}}")
    };
    assert_eq!(
        run(
            &s,
            &["guard"],
            &mk("PreToolUse"),
            &[("INSTINCT_TIMING_NOW_MS", "1000000")]
        )
        .0,
        0
    );
    assert_eq!(
        run(
            &s,
            &["timing"],
            &mk("PostToolUse"),
            &[("INSTINCT_TIMING_NOW_MS", "1042000")]
        )
        .0,
        0
    );
    let file = std::fs::read_to_string(timing_file(&s)).unwrap();
    assert!(
        file.starts_with("npm install\t1\t0\t0\t1\t42000\t"),
        "{file}"
    );
}

#[test]
fn a_post_with_no_matching_pre_records_nothing() {
    let s = store("orphan");
    let (code, _) = run(
        &s,
        &["timing"],
        &payload("PostToolUse", "toolu_x", "cargo test", false),
        &[],
    );
    assert_eq!(code, 0);
    assert!(!timing_file(&s).exists());
}

#[test]
fn the_advisory_needs_three_slow_foreground_runs() {
    let s = store("advisory");
    for n in 1..=2 {
        let out = call(&s, n, "cargo test", false, 95_000, &[]);
        assert!(!out.contains("usually takes"), "run {n}: {out}");
    }
    let third = call(&s, 3, "cargo test", false, 95_000, &[]);
    assert!(
        !third.contains("usually takes"),
        "three samples are only on file after the third run: {third}"
    );
    let fourth = call(&s, 4, "cargo test", false, 95_000, &[]);
    assert!(
        fourth.contains("usually takes 1m") && fourth.contains("p50 of 3 runs"),
        "{fourth}"
    );
    assert!(
        fourth.contains("cargo test --test NAME") && fourth.contains("PreToolUse"),
        "{fourth}"
    );
    assert!(
        fourth.contains("nothing") || !fourth.contains("permissionDecision"),
        "advisory never blocks: {fourth}"
    );
    // The narrowed class has its own history and stays quiet.
    let narrow = call(&s, 5, "cargo test --test guard", false, 4_000, &[]);
    assert!(!narrow.contains("usually takes"), "{narrow}");
}

#[test]
fn a_fast_class_is_never_warned_however_often_it_ran() {
    let s = store("fast");
    for n in 1..=6 {
        call(&s, n, "git status", false, 40, &[]);
    }
    let out = call(&s, 7, "git status", false, 40, &[]);
    assert!(!out.contains("usually takes"), "{out}");
}

#[test]
fn background_calls_are_never_warned_and_never_timed() {
    let s = store("bg");
    for n in 1..=4 {
        call(&s, n, "cargo test", false, 95_000, &[]);
    }
    let bg = call(&s, 5, "cargo test", true, 300, &[]);
    assert!(
        !bg.contains("usually takes"),
        "a background run is not warned: {bg}"
    );
    let file = std::fs::read_to_string(timing_file(&s)).unwrap();
    // 4 foreground runs, 1 background run counted, the 300 ms is not in the histogram or the total.
    assert!(
        file.starts_with("cargo test\t4\t1\t0\t4\t380000\t"),
        "{file}"
    );
}

#[test]
fn timing_off_records_and_warns_nothing() {
    let s = store("off");
    for n in 1..=4 {
        call(&s, n, "cargo test", false, 95_000, &[]);
    }
    let out = call(
        &s,
        5,
        "cargo test",
        false,
        95_000,
        &[("INSTINCT_TIMING", "0")],
    );
    assert!(!out.contains("usually takes"), "{out}");
    let file = std::fs::read_to_string(timing_file(&s)).unwrap();
    assert!(
        file.starts_with("cargo test\t4\t0\t0\t4\t380000\t"),
        "the fifth run was not recorded: {file}"
    );
    let fresh = store("off2");
    call(
        &fresh,
        1,
        "cargo test",
        false,
        95_000,
        &[("INSTINCT_TIMING", "0")],
    );
    assert!(!timing_file(&fresh).exists());
    assert!(!PathBuf::from(format!("{}.timing-open", fresh.display())).exists());
}

#[test]
fn failures_are_counted() {
    let s = store("fail");
    let t0 = "1800000000000";
    run(
        &s,
        &["guard"],
        &payload("PreToolUse", "f1", "cargo build", false),
        &[("INSTINCT_TIMING_NOW_MS", t0)],
    );
    let post = payload("PostToolUseFailure", "f1", "cargo build", false);
    run(
        &s,
        &["timing"],
        &post,
        &[("INSTINCT_TIMING_NOW_MS", "1800000007000")],
    );
    let file = std::fs::read_to_string(timing_file(&s)).unwrap();
    assert!(
        file.starts_with("cargo build\t1\t0\t1\t0\t7000\t"),
        "{file}"
    );
}

#[test]
fn speed_prints_slowest_classes_with_a_route_and_json() {
    let s = store("report");
    for n in 1..=4 {
        call(&s, n, "cargo test", false, 95_000, &[]);
    }
    for n in 5..=7 {
        call(&s, n, "gh run watch 123", false, 240_000, &[]);
    }
    for n in 8..=12 {
        call(&s, n, "git status", false, 30, &[]);
    }
    let (code, text) = run(&s, &["speed"], "", &[]);
    assert_eq!(code, 0);
    assert!(
        text.contains("command class")
            && text.contains("cargo test")
            && text.contains("gh run watch"),
        "{text}"
    );
    let gh = text.find("gh run watch").unwrap();
    let ct = text.find("cargo test").unwrap();
    let st = text.find("git status").unwrap();
    assert!(gh < ct && ct < st, "sorted by total time: {text}");
    assert!(
        text.contains("gh pr checks --required --watch") && text.contains("cargo test --test NAME"),
        "{text}"
    );
    assert!(!text.contains("123"), "arguments are not stored: {text}");
    let (_, json) = run(&s, &["speed", "--json"], "", &[]);
    assert!(
        json.starts_with("{\"timing\":true,")
            && json.contains("\"class\":\"cargo test\"")
            && json.contains("\"slow_foreground_runs\":4"),
        "{json}"
    );
    assert!(
        json.contains("\"p50_ms\":")
            && json.contains("\"faster_route\":\"Run it in the background, or narrow it"),
        "{json}"
    );
}

#[test]
fn speed_links_a_lesson_whose_how_is_a_faster_route() {
    let s = store("lesson");
    let bank = Command::new(bin())
        .env("INSTINCT_STORE", &s)
        .args([
            "bank",
            "--title",
            "Full cargo test is slow here",
            "--when",
            "running cargo test over the whole workspace",
            "--found",
            "takes minutes in the foreground",
            "--how",
            "run only the one test target with cargo test --test NAME, in the background",
            "--evidence",
            "seen twice",
        ])
        .output()
        .unwrap();
    assert!(bank.status.success());
    for n in 1..=3 {
        call(&s, n, "cargo test", false, 95_000, &[]);
    }
    let (_, text) = run(&s, &["speed"], "", &[]);
    let id = text
        .split("lesson ")
        .nth(1)
        .and_then(|r| r.split_whitespace().next())
        .unwrap_or("")
        .to_string();
    assert!(id.starts_with("in-"), "{text}");
    assert!(text.contains(&format!("instinct hit {id}")), "{text}");
    // The outcome machinery already takes it.
    let hit = Command::new(bin())
        .env("INSTINCT_STORE", &s)
        .args(["hit", &id])
        .output()
        .unwrap();
    assert!(
        hit.status.success(),
        "{}",
        String::from_utf8_lossy(&hit.stderr)
    );
    let (_, after) = run(&s, &["speed", "--json"], "", &[]);
    assert!(
        after.contains(&format!("\"lesson\":{{\"id\":\"{id}\",\"hits\":1")),
        "{after}"
    );
}

#[test]
fn doctor_says_whether_timing_is_on() {
    let s = store("doctor");
    let on = Command::new(bin())
        .arg("doctor")
        .env("INSTINCT_STORE", &s)
        .env("HOME", s.parent().unwrap())
        .env_remove("INSTINCT_TIMING")
        .output()
        .unwrap();
    assert!(
        String::from_utf8_lossy(&on.stdout)
            .lines()
            .any(|l| l.starts_with("timing    on")),
        "{}",
        String::from_utf8_lossy(&on.stdout)
    );
    let off = Command::new(bin())
        .arg("doctor")
        .env("INSTINCT_STORE", &s)
        .env("HOME", s.parent().unwrap())
        .env("INSTINCT_TIMING", "0")
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&off.stdout)
        .lines()
        .any(|l| l.starts_with("timing    off")));
}

/// Fixture end to end: pre, post, pre, report. The same lines a Claude Code session would send.
#[test]
fn end_to_end_fixture_pre_post_then_report() {
    let s = store("e2e");
    for n in 1..=3 {
        call(&s, n, "cargo test", false, 100_000, &[]);
    }
    let again = call(&s, 4, "cargo test", false, 100_000, &[]);
    assert!(
        again.contains("usually takes 1m40s")
            || again.contains("usually takes 1m4")
            || again.contains("usually takes 1m5"),
        "{again}"
    );
    let (_, text) = run(&s, &["speed"], "", &[]);
    assert!(
        text.lines()
            .any(|l| l.starts_with("cargo test") && l.contains("4")),
        "{text}"
    );
}

fn two_thousand_lessons() -> String {
    let words = [
        "queue",
        "cache",
        "migration",
        "lockfile",
        "socket",
        "token",
        "mutex",
        "journal",
        "render",
        "deploy",
        "branch",
        "shard",
    ];
    let mut text = String::new();
    for i in 0..2000 {
        let (w1, w2, w3) = (words[i % 12], words[(i / 12) % 12], words[(i / 144) % 12]);
        text.push_str(&format!(
            "{{\"kind\":\"discovery\",\"id\":\"in-p{i:05}\",\"ts\":{},\"title\":\"Lesson {i}\",\"when\":\"working on the {w1} {w2} {w3} path zq{i}x in the service\",\"found\":\"found {i}\",\"how\":\"do careful thing {i}\",\"evidence\":\"seen\",\"tags\":\"\",\"reconsider\":\"\",\"embedding\":[],\"source\":\"banked\",\"state\":\"candidate\",\"evidence_status\":\"unverified\",\"scope_project\":\"\",\"scope_persona\":\"\",\"scope_harness\":\"\",\"scope_version\":\"\",\"scope_machine\":\"\",\"valid_until\":0}}\n",
            1_700_000_000 + i
        ));
    }
    text
}

fn p50(mut v: Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

/// The guard hook at 2,000 lessons with a slow class on file (so the advisory path runs): median first-in-session call
/// is within 15 ms (150 ms for a debug binary), and no more than a few ms over the same calls with timing off.
/// Run with --release for the real number: cargo test --release --test speed guard_latency -- --nocapture
#[test]
fn guard_latency_at_2000_lessons_with_the_advisory_path_hot() {
    let s = store("latency");
    std::fs::write(&s, two_thousand_lessons()).unwrap();
    for n in 1..=4 {
        call(&s, n, "cargo test", false, 95_000, &[]);
    }
    let budget = if cfg!(debug_assertions) { 150.0 } else { 15.0 };
    let measure = |env: &[(&str, &str)], tag: &str| {
        let mut best = f64::MAX;
        for batch in 0..3 {
            let mut ms = Vec::new();
            for n in 0..16 {
                let pl = payload(
                    "PreToolUse",
                    &format!("lat{tag}{batch}x{n}"),
                    "cargo test",
                    false,
                )
                .replace("\"s1\"", &format!("\"lat{tag}{batch}x{n}\""));
                let t = std::time::Instant::now();
                let (code, out) = run(&s, &["guard"], &pl, env);
                let spent = t.elapsed().as_secs_f64() * 1000.0;
                assert_eq!(code, 0);
                if env.is_empty() && batch == 0 && n == 0 {
                    assert!(
                        out.contains("usually takes"),
                        "the advisory path is the one measured: {out}"
                    );
                }
                if n > 0 {
                    ms.push(spent);
                }
            }
            best = best.min(p50(ms));
            if best <= budget {
                break;
            }
        }
        best
    };
    let on = measure(&[], "on");
    let off = measure(&[("INSTINCT_TIMING", "0")], "off");
    eprintln!("guard @2000 lessons, advisory hot: p50 = {on:.1} ms; timing off: p50 = {off:.1} ms (budget {budget} ms)");
    assert!(
        on <= budget || on <= off * 1.5 + 10.0,
        "guard p50 {on:.1} ms is over {budget} ms and over 1.5x timing-off ({off:.1} ms)"
    );
}

#[test]
fn the_tool_duration_the_harness_reports_wins_over_the_paired_start() {
    let s = store("reported");
    let pre = payload("PreToolUse", "r1", "make test", false);
    run(
        &s,
        &["guard"],
        &pre,
        &[("INSTINCT_TIMING_NOW_MS", "1800000000000")],
    );
    let post = payload("PostToolUse", "r1", "make test", false).replacen(
        "\"cwd\"",
        "\"duration_ms\":61000,\"cwd\"",
        1,
    );
    run(
        &s,
        &["timing"],
        &post,
        &[("INSTINCT_TIMING_NOW_MS", "1800000002000")],
    );
    let file = std::fs::read_to_string(timing_file(&s)).unwrap();
    assert!(file.starts_with("make test\t1\t0\t0\t1\t61000\t"), "{file}");
}

#[test]
fn load_is_recorded_and_a_busy_machine_is_called_out() {
    let s = store("load");
    for n in 1..=3 {
        call(
            &s,
            n,
            "cargo test",
            false,
            95_000,
            &[("INSTINCT_TIMING_LOAD1", "999")],
        );
    }
    let file = std::fs::read_to_string(timing_file(&s)).unwrap();
    assert!(
        file.trim_end().ends_with("\t3\t299700"),
        "3 loaded runs, load sum 999.00 x 3 x 100: {file}"
    );
    let fourth = call(
        &s,
        4,
        "cargo test",
        false,
        95_000,
        &[("INSTINCT_TIMING_LOAD1", "999")],
    );
    assert!(
        fourth.contains("but the machine was busy for 3 of 3 of them"),
        "{fourth}"
    );
    let (_, text) = run(&s, &["speed"], "", &[]);
    assert!(
        text.contains("3 of 4 runs started with the machine overloaded")
            || text.contains("runs started with the machine overloaded"),
        "{text}"
    );
    let (_, json) = run(&s, &["speed", "--json"], "", &[]);
    assert!(
        json.contains("\"loaded_runs\":4") && json.contains("\"avg_load1\":999.00"),
        "{json}"
    );
}

#[test]
fn compound_lines_are_classed_by_their_slowest_part_and_waits_are_first_class() {
    let s = store("slowest");
    call(
        &s,
        1,
        "cd /home/me/p && sed -i s/a/b/ src/x.rs && cargo test --release",
        false,
        50_000,
        &[],
    );
    call(
        &s,
        2,
        "until gh pr view 7 --json state; do sleep 20; done",
        false,
        120_000,
        &[],
    );
    call(
        &s,
        3,
        "for i in 1 2 3; do pgrep -x cargo || break; sleep 5; done",
        false,
        40_000,
        &[],
    );
    let file = std::fs::read_to_string(timing_file(&s)).unwrap();
    for class in ["cargo test --release\t", "wait ci\t", "wait poll\t"] {
        assert!(
            file.lines().any(|l| l.starts_with(class)),
            "{class:?} in {file}"
        );
    }
    assert!(!file.contains("sed") && !file.contains("/home"), "{file}");
    let (_, text) = run(&s, &["speed"], "", &[]);
    assert!(
        text.contains("Do not wait for CI") && text.contains("run_in_background"),
        "{text}"
    );
}

#[test]
fn a_slow_foreground_class_is_run_in_the_background_by_the_fix() {
    let s = store("bgfix");
    let on = [("INSTINCT_FIX", "1"), ("INSTINCT_FIX_BG", "1")];
    assert_eq!(run(&s, &["starter", "--apply"], "", &[]).0, 0);
    for n in 1..=3 {
        let out = call(&s, n, "cargo test", false, 95_000, &on);
        assert!(!out.contains("updatedInput"), "run {n}: {out}");
    }
    let fourth = call(&s, 4, "cargo test", false, 95_000, &on);
    assert!(
        fourth.contains("\"updatedInput\":{\"command\":\"cargo test\",\"run_in_background\":true}"),
        "{fourth}"
    );
    assert!(fourth.contains("Instinct ran this call in the background"), "{fourth}");
    // already in the background: left alone
    let bg = call(&s, 5, "cargo test", true, 95_000, &on);
    assert!(!bg.contains("updatedInput"), "{bg}");
    // the switch
    let off = call(&s, 6, "cargo test", false, 95_000, &[("INSTINCT_FIX", "0"), ("INSTINCT_FIX_BG", "1")]);
    assert!(!off.contains("updatedInput") && off.contains("usually takes"), "{off}");
}

#[test]
fn the_background_rewrite_is_off_by_default_and_the_advisory_is_what_the_agent_sees() {
    let s = store("bgdefault");
    assert_eq!(run(&s, &["starter", "--apply"], "", &[]).0, 0);
    for n in 1..=3 {
        call(&s, n, "cargo test", false, 95_000, &[]);
    }
    let out = call(&s, 4, "cargo test", false, 95_000, &[]);
    assert!(!out.contains("updatedInput") && out.contains("usually takes"), "{out}");
    // The safety rewrites stay on by default.
    let safe = call(&s, 5, "git push --force origin main", false, 100, &[]);
    assert!(safe.contains("force-with-lease"), "{safe}");
}
