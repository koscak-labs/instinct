//! `instinct doctor --waits`: real wait-loop fixtures. Linux only (reads /proc).
#![cfg(target_os = "linux")]
use std::process::{Child, Command, Stdio};

fn spawn(script: &str) -> Child {
    Command::new("bash").arg("-c").arg(script).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap()
}

fn doctor(args: &[&str], scope: &[u32]) -> String {
    let sc = scope.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
    let o = Command::new(env!("CARGO_BIN_EXE_instinct")).args(["doctor", "--waits", "--min-age", "0"]).args(args).env("INSTINCT_LEFTOVERS_SCOPE_PIDS", sc).output().unwrap();
    assert!(o.status.success());
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn uniq(tag: &str) -> String {
    format!("{tag}-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos())
}

#[test]
fn self_matching_and_finished_loops_are_found_and_stopped_but_a_live_wait_is_not() {
    let dir = std::env::temp_dir().join(uniq("waits"));
    std::fs::create_dir_all(&dir).unwrap();
    let out = dir.join("out.txt");
    std::fs::write(&out, "result").unwrap();
    let m1 = uniq("sleeper");
    let m2 = uniq("filewait");
    let m3 = uniq("livewait");
    let mut sleeper = Command::new("sleep").arg("600").stdout(Stdio::null()).spawn().unwrap();
    // 1: pgrep -f of a pattern that appears in the loop's own command line.
    let mut selfmatch = spawn(&format!("until ! pgrep -f \"{m1}\"; do sleep 1; done"));
    // 2: waits for a file that is already there (the loop was started stale).
    let mut filewait = spawn(&format!("# {m2}\nuntil [ -s {}x ] && false; do sleep 1; done; until [ -s {} ]; do sleep 1; done", out.display(), out.display()));
    // control: waits on a file that does not exist yet, which is a legitimate wait.
    // A self-matching loop outside the scope: --fix must leave it alone.
    let m4 = uniq("bystander");
    let mut bystander = spawn(&format!("until ! pgrep -f \"{m4}\"; do sleep 1; done"));
    let mut live = spawn(&format!("# {m3}\nuntil [ -s {}/never.txt ]; do sleep 1; done", dir.display()));
    std::thread::sleep(std::time::Duration::from_millis(400));

    let scope = [selfmatch.id(), filewait.id(), live.id()];
    let report = doctor(&[], &scope);
    assert!(!report.contains(&m4), "out of scope: {report}");
    assert!(report.contains(&m1), "{report}");
    assert!(report.contains(&m2), "{report}");
    assert!(!report.contains(&m3), "a live wait must not be listed: {report}");
    assert!(report.contains("matches this loop's own command line"), "{report}");
    assert!(report.contains("already exists"), "{report}");
    assert!(selfmatch.try_wait().unwrap().is_none() && filewait.try_wait().unwrap().is_none(), "no --fix: nothing stopped");

    let fixed = doctor(&["--fix"], &scope);
    assert!(bystander.try_wait().unwrap().is_none(), "an unrelated stale-looking loop outside the scope survives --fix");
    let _ = bystander.kill();
    let _ = bystander.wait();
    assert!(fixed.contains("stopped pid"), "{fixed}");
    assert!(selfmatch.wait().is_ok() && filewait.wait().is_ok());
    assert!(live.try_wait().unwrap().is_none(), "the live wait and the unrelated sleeper must survive");
    assert!(sleeper.try_wait().unwrap().is_none());
    let _ = live.kill();
    let _ = sleeper.kill();
    let _ = live.wait();
    let _ = sleeper.wait();
    let _ = std::fs::remove_dir_all(&dir);
}
