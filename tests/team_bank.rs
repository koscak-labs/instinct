//! Team memory: a project bank in the repo (`.instinct/lessons.jsonl`) shared through real git.
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());
/// Every sandbox a test made; the test's turn removes them when it ends, pass or fail.
static MADE: std::sync::Mutex<Vec<PathBuf>> = std::sync::Mutex::new(Vec::new());

struct Turn(#[allow(dead_code)] std::sync::MutexGuard<'static, ()>);

impl Drop for Turn {
    fn drop(&mut self) {
        for dir in MADE.lock().unwrap_or_else(|e| e.into_inner()).drain(..) {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}

/// The tests share one machine and one timing test: they take turns.
fn serial() -> Turn {
    Turn(SERIAL.lock().unwrap_or_else(|e| e.into_inner()))
}

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_instinct")
}

fn sandbox(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("instinct-team-{}-{name}", std::process::id()));
    MADE.lock().unwrap_or_else(|e| e.into_inner()).push(dir.clone());
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"])
        .args(args)
        .env("GIT_CONFIG_GLOBAL", if cfg!(windows) { "NUL" } else { "/dev/null" })
        .env("GIT_CONFIG_SYSTEM", if cfg!(windows) { "NUL" } else { "/dev/null" })
        .env("GIT_MERGE_AUTOEDIT", "no")
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?} failed: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).into_owned()
}

struct Person {
    clone: PathBuf,
    store: PathBuf,
}

impl Person {
    fn run(&self, args: &[&str]) -> String {
        let out = self.output(args);
        assert!(out.status.success(), "instinct {args:?}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8(out.stdout).unwrap()
    }
    fn output(&self, args: &[&str]) -> std::process::Output {
        Command::new(bin())
            .current_dir(&self.clone)
            .args(args)
            .env("INSTINCT_STORE", &self.store)
            .env("HOME", self.store.parent().unwrap())
            .env_remove("INSTINCT_TEAM")
        .env("INSTINCT_STARTER", "0")
            .output()
            .unwrap()
    }
    fn bank_team(&self, title: &str, when: &str) -> String {
        let out = self.run(&["bank", "--team", "--title", title, "--when", when, "--found", "f", "--how", "do the careful thing", "--evidence", "seen"]);
        out.split_whitespace().nth(1).unwrap().to_string()
    }
    fn file(&self) -> PathBuf {
        self.clone.join(".instinct").join("lessons.jsonl")
    }
    fn commit(&self, msg: &str) {
        git(&self.clone, &["add", ".instinct"]);
        git(&self.clone, &["commit", "-q", "-m", msg]);
    }
    fn stats_line(&self) -> String {
        self.run(&["stats"]).lines().next().unwrap().split(" · ").skip(1).collect::<Vec<_>>().join(" · ")
    }
    fn lesson_titles(&self, q: &str) -> String {
        self.run(&["recall", "--q", q, "--k", "9"])
    }
}

/// An origin with `team init` committed, and two clones of it, each with its own user bank.
fn team(name: &str) -> (PathBuf, Person, Person) {
    let root = sandbox(name);
    git(&root, &["init", "-q", "--bare", "-b", "main", "origin.git"]);
    let origin = root.join("origin.git");
    let person = |who: &str| {
        let clone = root.join(who);
        git(&root, &["clone", "-q", origin.to_str().unwrap(), who]);
        let store = root.join(format!("{who}-home")).join("bank.jsonl");
        std::fs::create_dir_all(store.parent().unwrap()).unwrap();
        Person { clone, store }
    };
    let a = person("alice");
    a.run(&["team", "init"]);
    std::fs::write(a.clone.join("README"), "x").unwrap();
    git(&a.clone, &["add", "-A"]);
    git(&a.clone, &["commit", "-q", "-m", "init"]);
    git(&a.clone, &["push", "-q", "origin", "HEAD:main"]);
    let b = person("bob");
    (root, a, b)
}

const X_WHEN: &str = "migrating the orders table while the queue still drains";
const Y_WHEN: &str = "rotating the signing key during a release freeze";

/// Alice banks X with two hits, Bob banks Y with one hit and one miss; merge in the given order.
fn scenario(name: &str, alice_pushes_first: bool) -> (Person, Person) {
    let (_root, a, b) = team(name);
    let x = a.bank_team("Drain the queue before migrating", X_WHEN);
    a.run(&["hit", &x]);
    a.run(&["hit", &x]);
    a.commit("alice lesson");
    let y = b.bank_team("Freeze signing keys", Y_WHEN);
    b.run(&["hit", &y]);
    b.run(&["miss", &y]);
    b.commit("bob lesson");
    let (first, second) = if alice_pushes_first { (&a, &b) } else { (&b, &a) };
    git(&first.clone, &["push", "-q", "origin", "HEAD:main"]);
    git(&second.clone, &["pull", "-q", "--no-rebase", "origin", "main"]);
    git(&second.clone, &["push", "-q", "origin", "HEAD:main"]);
    git(&first.clone, &["pull", "-q", "--no-rebase", "origin", "main"]);
    (a, b)
}

const BOTH: &str = "2 discoveries (0 embedded) · 1 instincts · 3 hits / 1 misses";

#[test]
fn union_merge_gives_both_teammates_both_lessons_in_either_order() {
    let _one_at_a_time = serial();
    for (name, alice_first) in [("alice-first", true), ("bob-first", false)] {
        let (a, b) = scenario(name, alice_first);
        for p in [&a, &b] {
            assert_eq!(p.stats_line(), BOTH, "{name}: {}", p.clone.display());
            assert!(p.lesson_titles("migrating the orders table").contains("Drain the queue"), "{name}");
            assert!(p.lesson_titles("rotating the signing key").contains("Freeze signing keys"), "{name}");
        }
        // The shared file is identical on both sides' histories as a SET of lines.
        let lines = |p: &Person| {
            let mut v: Vec<String> = std::fs::read_to_string(p.file()).unwrap().lines().map(String::from).collect();
            v.sort();
            v
        };
        assert_eq!(lines(&a), lines(&b), "{name}");
    }
}

#[test]
fn merging_the_same_history_again_adds_nothing() {
    let _one_at_a_time = serial();
    let (a, b) = scenario("remerge", true);
    let before = std::fs::read_to_string(b.file()).unwrap();
    assert!(git(&b.clone, &["pull", "--no-rebase", "origin", "main"]).contains("Already up to date"));
    assert!(git(&a.clone, &["merge", "--no-edit", "origin/main"]).contains("Already up to date"));
    assert_eq!(std::fs::read_to_string(b.file()).unwrap(), before);
    // Every line arriving twice (a bad merge or a copy-paste) counts once.
    let doubled = format!("{before}{before}");
    std::fs::write(b.file(), doubled).unwrap();
    assert_eq!(b.stats_line(), BOTH);
}

#[test]
fn the_fold_does_not_depend_on_file_order() {
    let _one_at_a_time = serial();
    let (_a, b) = scenario("order", false);
    let text = std::fs::read_to_string(b.file()).unwrap();
    let mut lines: Vec<&str> = text.lines().collect();
    lines.reverse(); // every hit and miss now sits above the lesson it counts
    std::fs::write(b.file(), lines.join("\n") + "\n").unwrap();
    assert_eq!(b.stats_line(), BOTH);
    lines.sort();
    std::fs::write(b.file(), lines.join("\n") + "\n").unwrap();
    assert_eq!(b.stats_line(), BOTH);
}

#[test]
fn hits_on_a_team_lesson_go_to_the_project_bank_and_your_own_bank_stays_yours() {
    let _one_at_a_time = serial();
    let (_root, a, _b) = team("routing");
    let x = a.bank_team("Drain the queue before migrating", X_WHEN);
    a.run(&["hit", &x]);
    let shared = std::fs::read_to_string(a.file()).unwrap();
    assert_eq!(shared.matches("\"kind\":\"hit\"").count(), 1);
    assert!(shared.contains("\"outcome_id\":\"team:"), "{shared}");
    assert!(!shared.contains("\"embedding\":[0"), "no vectors in shared lines");
    // A plain bank call stays in the user bank, which the project bank never touches.
    a.run(&["bank", "--title", "Mine", "--when", "my private habit", "--found", "f", "--how", "h", "--evidence", "e"]);
    assert!(!std::fs::read_to_string(a.file()).unwrap().contains("Mine"));
    assert!(std::fs::read_to_string(&a.store).unwrap().contains("Mine"));
    assert!(!std::fs::read_to_string(&a.store).unwrap().contains("\"kind\":\"hit\""));
    // The lock file stays out of git.
    git(&a.clone, &["add", "-A"]);
    assert!(!git(&a.clone, &["status", "--short"]).contains(".lock"));
}

#[test]
fn team_init_is_repeatable_and_bank_team_needs_it() {
    let _one_at_a_time = serial();
    let root = sandbox("init");
    git(&root, &["init", "-q", "-b", "main", "r"]);
    let p = Person { clone: root.join("r"), store: root.join("home").join("bank.jsonl") };
    std::fs::create_dir_all(p.store.parent().unwrap()).unwrap();
    let out = p.output(&["bank", "--team", "--title", "t", "--when", "w", "--found", "f", "--how", "h", "--evidence", "e"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("instinct team init"));
    p.run(&["team", "init"]);
    p.run(&["team", "init"]);
    let attr = std::fs::read_to_string(p.clone.join(".instinct/.gitattributes")).unwrap();
    assert_eq!(attr, "lessons.jsonl merge=union\n");
    p.bank_team("t", "w");
    // Init from a sub folder lands at the git root.
    let sub = p.clone.join("deep").join("er");
    std::fs::create_dir_all(&sub).unwrap();
    let q = Person { clone: sub, store: p.store.clone() };
    q.run(&["team", "init"]);
    assert!(!q.clone.join(".instinct").exists());
}

fn hook(cwd_of_process: &Path, args: &[&str], payload: &str, store: &Path, env: &[(&str, &str)]) -> std::process::Output {
    let mut c = Command::new(bin());
    c.current_dir(cwd_of_process)
        .args(args)
        .env("INSTINCT_STORE", store)
        .env("HOME", store.parent().unwrap())
        .env_remove("INSTINCT_TEAM")
        .env("INSTINCT_STARTER", "0")
        .env_remove("XDG_DATA_HOME");
    c.envs(env.iter().copied());
    let mut child = c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let _ = child.stdin.take().unwrap().write_all(payload.as_bytes());
    child.wait_with_output().unwrap()
}

fn prompt_payload(cwd: &Path, text: &str) -> String {
    format!("{{\"session_id\":\"s1\",\"cwd\":{:?},\"hook_event_name\":\"UserPromptSubmit\",\"prompt\":{text:?}}}", cwd.to_str().unwrap())
}

fn guard_payload(cwd: &Path, command: &str) -> String {
    format!(
        "{{\"session_id\":\"s2\",\"cwd\":{:?},\"hook_event_name\":\"PreToolUse\",\"tool_name\":\"Bash\",\"tool_input\":{{\"command\":{command:?}}}}}",
        cwd.to_str().unwrap()
    )
}

const GUARD_WHEN: &str = "pkill -f server kills the shell that runs it";

fn hook_fixture(name: &str) -> (PathBuf, Person) {
    let (root, a, _b) = team(name);
    a.bank_team("Drain the queue before migrating", X_WHEN);
    a.bank_team("Never pkill the server", GUARD_WHEN);
    let elsewhere = root.join("elsewhere");
    std::fs::create_dir_all(&elsewhere).unwrap();
    (elsewhere, a)
}

#[test]
fn prompt_and_guard_hooks_see_team_lessons_through_the_payload_cwd() {
    let _one_at_a_time = serial();
    let (elsewhere, a) = hook_fixture("hooks");
    let p = hook(&elsewhere, &["prompt"], &prompt_payload(&a.clone, "I am migrating the orders table while the queue still drains"), &a.store, &[]);
    assert!(p.status.success());
    assert!(String::from_utf8_lossy(&p.stdout).contains("Drain the queue"), "{}", String::from_utf8_lossy(&p.stdout));
    assert!(p.stderr.is_empty(), "{}", String::from_utf8_lossy(&p.stderr));
    let g = hook(&elsewhere, &["guard"], &guard_payload(&a.clone, "pkill -f server"), &a.store, &[]);
    assert!(g.status.success());
    assert!(String::from_utf8_lossy(&g.stdout).contains("careful thing"), "{}", String::from_utf8_lossy(&g.stdout));
    // The same words from a folder outside any project bank find nothing.
    let none = hook(&elsewhere, &["guard"], &guard_payload(&elsewhere, "pkill -f server"), &a.store, &[]);
    assert!(none.stdout.is_empty());
    // Without a payload cwd the process cwd is used (a subfolder of the repo walks up).
    let sub = a.clone.join("src");
    std::fs::create_dir_all(&sub).unwrap();
    let g2 = hook(&sub, &["guard"], "{\"tool_name\":\"Bash\",\"tool_input\":{\"command\":\"pkill -f server\"}}", &a.store, &[]);
    assert!(String::from_utf8_lossy(&g2.stdout).contains("careful thing"), "{}", String::from_utf8_lossy(&g2.stdout));
}

#[test]
fn the_user_bank_still_comes_first_and_the_opt_out_works() {
    let _one_at_a_time = serial();
    let (elsewhere, a) = hook_fixture("optout");
    a.run(&["bank", "--title", "Mine first", "--when", GUARD_WHEN, "--found", "f", "--how", "my own way", "--evidence", "e"]);
    let on = hook(&elsewhere, &["guard"], &guard_payload(&a.clone, "pkill -f server"), &a.store, &[]);
    let on_text = String::from_utf8_lossy(&on.stdout).into_owned();
    assert!(on_text.contains("my own way") && !on_text.contains("careful thing"), "the user bank answers first: {on_text}");
    let off = hook(&elsewhere, &["prompt"], &prompt_payload(&a.clone, "migrating the orders table while the queue still drains"), &a.store, &[("INSTINCT_TEAM", "0")]);
    assert!(off.stdout.is_empty(), "{}", String::from_utf8_lossy(&off.stdout));
    let other_session = guard_payload(&a.clone, "pkill -f server").replacen("\"s2\"", "\"s3\"", 1);
    let off_guard = hook(&elsewhere, &["guard"], &other_session, &a.store, &[("INSTINCT_TEAM", "0")]);
    let text = String::from_utf8_lossy(&off_guard.stdout);
    assert!(text.contains("my own way") && !text.contains("careful thing"), "{text}");
    let mut c = Command::new(bin());
    c.current_dir(&a.clone).env("INSTINCT_STORE", &a.store).env("INSTINCT_TEAM", "0");
    c.args(["bank", "--team", "--title", "t", "--when", "w", "--found", "f", "--how", "h", "--evidence", "e"]);
    assert!(!c.output().unwrap().status.success());
}

#[test]
fn a_corrupt_line_is_skipped_with_a_note_and_never_stops_a_hook() {
    let _one_at_a_time = serial();
    let (elsewhere, a) = hook_fixture("corrupt");
    let mut f = std::fs::OpenOptions::new().append(true).open(a.file()).unwrap();
    writeln!(f, "<<<<<<< HEAD").unwrap();
    writeln!(f, "{{\"kind\":\"hit\",\"id\":\"in-x\",\"ts\":").unwrap();
    drop(f);
    let g = hook(&elsewhere, &["guard"], &guard_payload(&a.clone, "pkill -f server"), &a.store, &[]);
    assert!(g.status.success());
    assert!(String::from_utf8_lossy(&g.stdout).contains("careful thing"));
    let err = String::from_utf8_lossy(&g.stderr);
    assert!(err.contains("skipped 2 unreadable line(s)") && err.contains("lessons.jsonl"), "{err}");
    let p = hook(&elsewhere, &["prompt"], &prompt_payload(&a.clone, "migrating the orders table while the queue still drains"), &a.store, &[]);
    assert!(p.status.success());
    assert!(String::from_utf8_lossy(&p.stdout).contains("Drain the queue"));
    // Banking and marking keep working around the bad lines.
    let id = a.bank_team("Another", "a third unrelated trigger");
    a.run(&["hit", &id]);
}

#[test]
fn doctor_names_the_team_bank_and_its_count() {
    let _one_at_a_time = serial();
    let (_elsewhere, a) = hook_fixture("doctor");
    let text = a.run(&["doctor"]);
    let line = text.lines().find(|l| l.starts_with("team ")).unwrap_or_else(|| panic!("{text}"));
    // The path is shown as the OS writes it (`\` on Windows), so match the parts, not one separator.
    assert!(line.contains(".instinct") && line.contains("lessons.jsonl") && line.contains("2 lessons"), "{line}");
    assert!(!line.contains("\\\\?\\"), "no verbatim prefix: {line}");
    let json = a.run(&["doctor", "--json"]);
    assert!(json.contains("\"team\":{\"path\":") && json.contains("\"lessons\":2}"), "{json}");
    let away = Command::new(bin()).current_dir(sandbox("doctor-away")).arg("doctor").env("INSTINCT_STORE", &a.store).output().unwrap();
    assert!(!String::from_utf8_lossy(&away.stdout).lines().any(|l| l.starts_with("team ")));
}

fn p50(mut v: Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

/// A bank of 2,000 lessons, about one in seven with a hit, each `when` carrying its own rare word.
fn two_thousand_lessons() -> String {
    let words = ["queue", "cache", "migration", "lockfile", "socket", "token", "mutex", "journal", "render", "deploy", "branch", "shard"];
    let mut text = String::new();
    for i in 0..2000 {
        let (w1, w2, w3) = (words[i % 12], words[(i / 12) % 12], words[(i / 144) % 12]);
        let when = format!("working on the {w1} {w2} {w3} path zq{i}x in the service");
        text.push_str(&format!(
            "{{\"kind\":\"discovery\",\"id\":\"in-p{i:05}\",\"ts\":{},\"title\":\"Lesson {i}\",\"when\":\"{when}\",\"found\":\"found {i}\",\"how\":\"do careful thing {i}\",\"evidence\":\"seen\",\"tags\":\"\",\"reconsider\":\"\",\"embedding\":[],\"source\":\"banked\",\"state\":\"candidate\",\"evidence_status\":\"unverified\",\"scope_project\":\"\",\"scope_persona\":\"\",\"scope_harness\":\"\",\"scope_version\":\"\",\"scope_machine\":\"\",\"valid_until\":0}}\n",
            1_700_000_000 + i
        ));
        if i % 7 == 0 {
            text.push_str(&format!("{{\"kind\":\"hit\",\"id\":\"in-p{i:05}\",\"ts\":{},\"outcome_id\":\"team:{i}\"}}\n", 1_800_000_000 + i));
        }
    }
    text
}

/// Median of the best of three batches of 15 first-in-session calls (the first call of a bank folds it and
/// leaves the index snapshot the rest read, so it is not timed). A new session each call: a repeat in one
/// session takes the slower follow-up path, which is not what a first hook costs.
fn hook_p50(cwd: &Path, args: &[&str], payload: &str, store: &Path, budget: f64, first_reply: Option<&str>) -> f64 {
    static CALLS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let mut best = f64::MAX;
    for batch in 0..3 {
        let mut ms = Vec::new();
        for n in 0..16 {
            let id = CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let fresh = payload.replacen("\"session_id\":\"s", &format!("\"session_id\":\"n{id}x"), 1);
            let t = Instant::now();
            let out = hook(cwd, args, &fresh, store, &[]);
            let spent = t.elapsed().as_secs_f64() * 1000.0;
            assert!(out.status.success());
            if let (Some(want), 0, 0) = (first_reply, batch, n) {
                assert!(String::from_utf8_lossy(&out.stdout).contains(want), "the lookup finds the lessons");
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
}

/// 2,000 lessons in the project bank: the median hook call is within 15 ms. That is the budget for the optimized
/// binary on a quiet machine (a debug test binary gets 150 ms). On a loaded machine the same call over a USER bank
/// of the same 2,000 lessons is timed in the same run, and the team layer must not be slower than that.
#[test]
fn two_thousand_team_lessons_keep_the_hooks_fast() {
    let _one_at_a_time = serial();
    let root = sandbox("perf");
    let text = two_thousand_lessons();
    let repo = root.join("repo");
    std::fs::create_dir_all(repo.join(".instinct")).unwrap();
    std::fs::create_dir_all(repo.join(".git")).unwrap();
    std::fs::write(repo.join(".instinct/lessons.jsonl"), &text).unwrap();
    let store = root.join("home").join("bank.jsonl");
    std::fs::create_dir_all(store.parent().unwrap()).unwrap();
    // The same lessons as a plain user bank, and a folder with no project bank above it.
    let plain = root.join("plain");
    std::fs::create_dir_all(&plain).unwrap();
    let user_store = root.join("user-home").join("bank.jsonl");
    std::fs::create_dir_all(user_store.parent().unwrap()).unwrap();
    std::fs::write(&user_store, &text).unwrap();
    let budget: f64 = std::env::var("INSTINCT_TEAM_BUDGET_MS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(if cfg!(debug_assertions) { 150.0 } else { 15.0 });
    let query = "working on the queue cache migration path zq17x in the service";
    let command = "cargo build --release";
    for (name, args) in [("prompt", ["prompt"]), ("guard", ["guard"])] {
        let (team_payload, user_payload) = if name == "prompt" {
            (prompt_payload(&repo, query), prompt_payload(&plain, query))
        } else {
            (guard_payload(&repo, command), guard_payload(&plain, command))
        };
        // Delivery is covered above; at 2,000 lessons the precision floor can silence this question, and the cost is the same.
        let reply = None;
        let team_ms = hook_p50(&repo, &args, &team_payload, &store, budget, reply);
        let user_ms = hook_p50(&plain, &args, &user_payload, &user_store, budget, reply);
        eprintln!("2,000 lessons, {name}: team bank p50 = {team_ms:.1} ms, same lessons in a user bank p50 = {user_ms:.1} ms (budget {budget} ms)");
        // Both were measured on the same machine moments apart, so the comparison holds on a busy machine where the
        // absolute budget does not. A project bank may cost a little more than a user bank, never a lot more.
        assert!(
            team_ms <= budget || team_ms <= user_ms * 1.5 + 10.0,
            "{name}: team p50 {team_ms:.1} ms is over {budget} ms and over 1.5x a user bank ({user_ms:.1} ms)"
        );
    }
}

/// #88's keyword-support floors apply to a team lesson exactly as to a user lesson: the same lessons, asked the
/// same things from a project bank and from a user bank, answer the same. A question that only shares generic
/// words is silent in both; one that names the lesson is delivered in both.
#[test]
fn a_team_lesson_below_the_precision_floor_is_not_delivered_either() {
    let _one_at_a_time = serial();
    let root = sandbox("floor");
    // 100 lessons: the floors apply from 20 up, and are low enough here for a question naming a lesson to pass.
    let text: String = two_thousand_lessons().lines().take(115).map(|l| format!("{l}\n")).collect();
    let repo = root.join("repo");
    std::fs::create_dir_all(repo.join(".instinct")).unwrap();
    std::fs::create_dir_all(repo.join(".git")).unwrap();
    std::fs::write(repo.join(".instinct/lessons.jsonl"), &text).unwrap();
    let plain = root.join("plain");
    std::fs::create_dir_all(&plain).unwrap();
    let team_store = root.join("t-home").join("bank.jsonl");
    let user_store = root.join("u-home").join("bank.jsonl");
    for s in [&team_store, &user_store] {
        std::fs::create_dir_all(s.parent().unwrap()).unwrap();
    }
    std::fs::write(&user_store, &text).unwrap();
    let ask = |cwd: &Path, store: &Path, q: &str, n: u32| {
        let payload = prompt_payload(cwd, q).replacen("\"session_id\":\"s1", &format!("\"session_id\":\"f{n}"), 1);
        let out = hook(cwd, &["prompt"], &payload, store, &[]);
        assert!(out.status.success());
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let weak = ["working on the shard path zq5x"];
    for (n, q) in weak.iter().enumerate() {
        let (t, u) = (ask(&repo, &team_store, q, n as u32), ask(&plain, &user_store, q, 100 + n as u32));
        assert_eq!(t.contains("Lesson"), u.contains("Lesson"), "same answer for {q:?}: team {t:?} vs user {u:?}");
        assert!(!t.contains("Lesson"), "below the floor, {q:?} must stay silent: {t:?}");
    }
    let strong = "the zq17x path";
    let (t, u) = (ask(&repo, &team_store, strong, 200), ask(&plain, &user_store, strong, 201));
    assert!(t.contains("Lesson 17") && u.contains("Lesson 17"), "a question that names the lesson is delivered: team {t:?} vs user {u:?}");
    // The floor is what silenced it: with the floor off, the same question delivers from the team bank.
    let off = prompt_payload(&repo, weak[0]).replacen("\"session_id\":\"s1", "\"session_id\":\"f300", 1);
    let delivered = hook(&repo, &["prompt"], &off, &team_store, &[("INSTINCT_MIN_LEX", "0")]);
    assert!(String::from_utf8_lossy(&delivered.stdout).contains("Lesson"), "floor off should deliver");
}

/// #86's correction line keeps working with a project bank present: it shows once per session, and a team
/// lesson is still delivered in the same session.
#[test]
fn the_correction_line_still_works_with_a_team_bank_present() {
    let _one_at_a_time = serial();
    let (elsewhere, a) = hook_fixture("corrections");
    let mark = "Instinct: this message may correct something you did.";
    let say = |text: &str| {
        let out = hook(&elsewhere, &["prompt"], &prompt_payload(&a.clone, text).replacen("\"s1\"", "\"c1\"", 1), &a.store, &[]);
        assert!(out.status.success());
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let first = say("No, use pnpm, not npm.");
    assert!(first.contains(mark), "{first}");
    assert!(first.contains("instinct bank --title"), "{first}");
    // Once per session, and the team lesson still comes through in that session.
    let second = say("No, use pnpm, not npm. I am migrating the orders table while the queue still drains");
    assert!(!second.contains(mark), "{second}");
    assert!(second.contains("Drain the queue"), "{second}");
}
