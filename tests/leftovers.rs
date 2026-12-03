//! `instinct doctor --leftovers`: real fixtures. Linux only. Orphans are made by double-forking a shell, so their
//! parent is init (or the user's systemd subreaper) and they have no controlling terminal (`setsid`).
#![cfg(target_os = "linux")]
use std::process::{Command, Stdio};
use std::sync::Mutex;

/// Every test here runs `--fix` machine-wide, so they must not overlap.
static SERIAL: Mutex<()> = Mutex::new(());

fn doctor(args: &[&str], envs: &[(&str, &str)]) -> String {
    let o = Command::new(env!("CARGO_BIN_EXE_instinct"))
        .args(["doctor", "--leftovers", "--min-age", "0"])
        .args(args)
        .envs(envs.iter().copied())
        .current_dir(std::env::temp_dir()) // never a real repo: --fix would remove its merged worktrees
        .output()
        .unwrap();
    assert!(o.status.success());
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn uniq(tag: &str) -> String {
    format!("{tag}-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos())
}

fn alive(pid: u32) -> bool {
    // A zombie still has a /proc entry; its state is Z.
    std::fs::read_to_string(format!("/proc/{pid}/stat")).map(|s| !s.rsplit(") ").next().unwrap_or("").starts_with('Z')).unwrap_or(false)
}

/// Starts `cmd` detached from this test (new session, no tty, reparented away) and returns its pid.
fn orphan(cmd: &str) -> u32 {
    let pidfile = std::env::temp_dir().join(uniq("pid"));
    let script = format!("setsid sh -c 'echo $$ > {}; exec {cmd}' </dev/null >/dev/null 2>&1 &", pidfile.display());
    assert!(Command::new("sh").arg("-c").arg(script).status().unwrap().success());
    for _ in 0..50 {
        if let Ok(t) = std::fs::read_to_string(&pidfile) {
            if let Ok(p) = t.trim().parse() {
                let _ = std::fs::remove_file(&pidfile);
                return p;
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(40));
    }
    panic!("orphan did not start");
}

fn gone(pid: u32) -> bool {
    for _ in 0..50 {
        if !alive(pid) {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(40));
    }
    false
}

#[test]
fn orphans_with_a_leftover_shape_are_stopped_and_everything_else_survives() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    // Distinct sleep durations give each fixture a unique command line.
    let marker = 600_000 + (std::process::id() % 1000);
    let leftover = orphan(&format!("sleep {marker}"));
    let tail = orphan("tail -f /dev/null");
    // Not a leftover shape: an orphan with no known shape must survive.
    let other = orphan("tail -f /etc/hostname");
    // Has a controlling terminal / is a child of this test (its parent is not init): must survive.
    let mut child = Command::new("sleep").arg((marker + 1).to_string()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();

    let report = doctor(&[], &[]);
    assert!(report.contains(&format!("pid {leftover}")), "{report}");
    assert!(report.contains(&format!("pid {tail}")), "{report}");
    assert!(!report.contains(&format!("pid {other}")), "{report}");
    assert!(!report.contains(&format!("pid {}", child.id())), "{report}");
    assert!(alive(leftover) && alive(tail), "no --fix: nothing stopped");

    let fixed = doctor(&["--fix"], &[]);
    assert!(fixed.contains("stopped pid"), "{fixed}");
    assert!(gone(leftover) && gone(tail), "{fixed}");
    assert!(alive(other), "an orphan without a leftover shape must survive");
    assert!(child.try_wait().unwrap().is_none(), "a child of the caller is not an orphan");
    // Second run: idempotent.
    let again = doctor(&["--fix"], &[]);
    assert!(!again.contains(&format!("pid {leftover}")), "{again}");

    unsafe_kill(other);
    let _ = child.kill();
    let _ = child.wait();
}

fn unsafe_kill(pid: u32) {
    let _ = Command::new("kill").arg(pid.to_string()).status();
}

#[test]
fn young_processes_survive_the_default_age_and_opt_out_works() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let marker = 610_000 + (std::process::id() % 1000);
    let young = orphan(&format!("sleep {marker}"));
    let o = Command::new(env!("CARGO_BIN_EXE_instinct")).args(["doctor", "--leftovers", "--fix"]).current_dir(std::env::temp_dir()).output().unwrap();
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(!out.contains(&format!("pid {young}")), "15 minutes is the default age: {out}");
    assert!(alive(young));
    let off = doctor(&["--fix"], &[("INSTINCT_CLEANUP", "0")]);
    assert!(off.contains("cleanup is off") && alive(young), "{off}");
    unsafe_kill(young);
}

#[test]
fn a_merged_clean_idle_worktree_is_removed_but_a_dirty_one_is_not() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let root = std::env::temp_dir().join(uniq("wt"));
    let main = root.join("main");
    std::fs::create_dir_all(&main).unwrap();
    let g = |dir: &std::path::Path, args: &[&str]| {
        let o = Command::new("git")
            .arg("-C").arg(dir)
            .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"])
            .args(args)
            .output()
            .unwrap();
        assert!(o.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&o.stderr));
    };
    g(&main, &["init", "-q", "-b", "main"]);
    std::fs::write(main.join("a"), "1").unwrap();
    g(&main, &["add", "a"]);
    g(&main, &["commit", "-q", "-m", "one"]);
    // origin/main: a ref at the current tip (no network needed).
    g(&main, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let clean = root.join("clean");
    let dirty = root.join("dirty");
    g(&main, &["worktree", "add", "-q", "-b", "merged-clean", clean.to_str().unwrap()]);
    g(&main, &["worktree", "add", "-q", "-b", "merged-dirty", dirty.to_str().unwrap()]);
    std::fs::write(dirty.join("wip.txt"), "uncommitted").unwrap();

    let run = |args: &[&str]| {
        let o = Command::new(env!("CARGO_BIN_EXE_instinct")).args(["doctor", "--leftovers", "--min-age", "0"]).args(args).current_dir(&main).output().unwrap();
        String::from_utf8_lossy(&o.stdout).into_owned()
    };
    let report = run(&[]);
    assert!(report.contains(&format!("worktree    {}", clean.display())), "{report}");
    assert!(!report.contains(&format!("{}", dirty.display())), "uncommitted work must not be listed: {report}");
    assert!(clean.exists(), "no --fix: nothing removed");
    let fixed = run(&["--fix"]);
    assert!(fixed.contains("removed worktree"), "{fixed}");
    assert!(!clean.exists() && dirty.exists() && main.exists());
    assert!(!run(&["--fix"]).contains("worktree    "), "second run is idempotent");
    let _ = std::fs::remove_dir_all(&root);
}

