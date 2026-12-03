//! `instinct sync pull|push|status`: local file-level sync between two banks (hxdb or jsonl).
use std::path::PathBuf;
use std::process::{Command, Output};
use std::time::Instant;

static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// A sandbox folder, removed when the test ends, pass or fail.
struct Dir(PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn dir(name: &str) -> Dir {
    let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let p = std::env::temp_dir().join(format!("instinct-sync-{}-{n}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    Dir(p)
}

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_instinct")
}

#[derive(Clone)]
struct Bank(PathBuf);

impl Bank {
    fn new(d: &Dir, file: &str) -> Bank {
        Bank(d.0.join(file))
    }
    fn output(&self, args: &[&str]) -> Output {
        Command::new(bin())
            .args(args)
            .env("INSTINCT_STORE", &self.0)
            .env("INSTINCT_STARTER", "0")
            .env("INSTINCT_TEAM", "0")
            .env("HOME", self.0.parent().unwrap())
            .output()
            .unwrap()
    }
    fn run(&self, args: &[&str]) -> String {
        let out = self.output(args);
        assert!(out.status.success(), "instinct {args:?}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8(out.stdout).unwrap()
    }
    fn bank(&self, title: &str, when: &str) -> String {
        let out = self.run(&["bank", "--title", title, "--when", when, "--found", "f", "--how", "do the careful thing", "--evidence", "seen"]);
        out.split_whitespace().nth(1).unwrap().to_string()
    }
    fn bytes(&self) -> Vec<u8> {
        std::fs::read(&self.0).unwrap_or_default()
    }
    fn arg(&self) -> &str {
        self.0.to_str().unwrap()
    }
    fn pull(&self, from: &Bank) -> String {
        self.run(&["sync", "pull", "--from", from.arg()])
    }
    fn push(&self, to: &Bank) -> String {
        self.run(&["sync", "push", "--to", to.arg()])
    }
    fn ids(&self) -> Vec<String> {
        let mut ids: Vec<String> = self
            .run(&["export"])
            .lines()
            .filter(|l| l.starts_with(r#"{"kind":"discovery""#))
            .map(|l| l.split('"').nth(7).unwrap().to_string())
            .collect();
        ids.sort();
        ids
    }
    /// Folded lesson state: strength, hits and misses of every lesson, plus the bank totals.
    fn folded(&self) -> Vec<String> {
        let mut rows: Vec<String> = self.ids().iter().map(|id| self.run(&["show", id]).lines().next().unwrap().to_string()).collect();
        let stats = self.run(&["stats"]);
        rows.push(stats.lines().next().unwrap().split(" · ").skip(1).collect::<Vec<_>>().join(" · "));
        rows
    }
    fn export_lines(&self) -> Vec<String> {
        self.run(&["export"]).lines().map(str::to_string).collect()
    }
}

fn hxdb_of(d: &Dir, from: &Bank, name: &str) -> Bank {
    let to = Bank::new(d, name);
    from.run(&["migrate", "--to", to.arg()]);
    to
}

/// Two banks that start apart: each banks its own lesson and records outcomes on it.
fn two_banks(d: &Dir, a_file: &str, b_file: &str) -> (Bank, Bank, Vec<String>) {
    let a = Bank::new(d, a_file);
    let b = Bank::new(d, b_file);
    let x = a.bank("Migrating the orders table", "migrating the orders table while the queue still drains");
    let y = b.bank("Rotating the signing key", "rotating the signing key during a release freeze");
    a.run(&["hit", &x, "--note", "alice 1"]);
    a.run(&["hit", &x, "--note", "alice 2"]);
    b.run(&["hit", &y, "--note", "bob 1"]);
    b.run(&["miss", &y, "--note", "bob 2"]);
    (a, b, vec![x, y])
}

#[test]
fn round_trip_gives_both_banks_the_same_folded_state() {
    let d = dir("round");
    let (a, b, ids) = two_banks(&d, "a.jsonl", "b.jsonl");
    // Both banks also know a shared lesson and record different outcomes on it.
    let s = a.bank("Shared lesson", "a lesson both machines hold already");
    b.pull(&a);
    a.run(&["hit", &s, "--note", "from a"]);
    b.run(&["miss", &s, "--note", "from b"]);
    b.run(&["hit", &s, "--note", "from b again"]);
    let status = a.run(&["sync", "status", "--with", b.arg()]);
    assert!(status.contains("this bank lacks 5 event(s)") && status.contains("lacks 1 from this bank"), "{status}");
    let (a_before, b_before) = (a.bytes(), b.bytes());
    a.run(&["sync", "status", "--with", b.arg()]);
    assert_eq!((a.bytes(), b.bytes()), (a_before, b_before), "status writes nothing");

    a.pull(&b);
    b.pull(&a);
    assert_eq!(a.folded(), b.folded());
    let shown = a.run(&["show", &s]);
    assert!(shown.contains("2 hit / 1 miss"), "{shown}");
    for id in &ids {
        assert!(a.ids().contains(id) && b.ids().contains(id));
    }
    let settled = a.run(&["sync", "status", "--with", b.arg()]);
    assert_eq!(settled, format!("this bank lacks 0 event(s) from {p}; {p} lacks 0 from this bank; 0 conflicting outcome(s)\n", p = b.0.display()));
}

#[test]
fn pulling_twice_adds_nothing() {
    let d = dir("twice");
    for (a_file, b_file) in [("a.jsonl", "b.jsonl"), ("a.hxdb", "b.hxdb")] {
        let (a, b, _) = two_banks(&d, a_file, b_file);
        let first = a.pull(&b);
        assert!(first.starts_with("pulled 3 event(s)"), "{first}");
        let after_first = a.bytes();
        let second = a.pull(&b);
        assert!(second.starts_with("pulled 0 event(s)"), "{second}");
        assert_eq!(a.bytes(), after_first, "the second pull left the file alone");
        let third = a.push(&b);
        assert!(third.starts_with("pushed 3 event(s)"), "{third}");
        assert!(a.push(&b).starts_with("pushed 0 event(s)"));
    }
}

#[test]
fn identical_lines_keep_their_multiplicity_once() {
    // Two real hits in one second with the same note are two lines. The merge copies both, never more.
    let d = dir("multiset");
    let a = Bank::new(&d, "a.jsonl");
    let id = a.bank("Same second", "two hits land in one second");
    let line = |n: u32| format!("{{\"kind\":\"hit\",\"id\":\"{id}\",\"ts\":1796251072,\"note\":\"n{n}\"}}\n");
    let mut text = String::from_utf8(a.bytes()).unwrap();
    for n in [1, 1, 2] {
        text.push_str(&line(n));
    }
    std::fs::write(&a.0, text).unwrap();
    let b = Bank::new(&d, "b.jsonl");
    b.pull(&a);
    assert_eq!(b.export_lines(), a.export_lines());
    assert!(b.run(&["show", &id]).contains("3 hit"));
    a.pull(&b);
    a.pull(&b);
    assert_eq!(a.export_lines().len(), 4);
}

#[test]
fn corrupted_record_is_rejected_with_zero_writes() {
    let d = dir("corrupt");
    let (a, _, _) = two_banks(&d, "a.jsonl", "unused.jsonl");
    let (_, src, _) = two_banks(&d, "unused2.jsonl", "src.jsonl");
    let hx = hxdb_of(&d, &src, "src.hxdb");
    let before = a.bytes();

    // A flipped byte inside an hxdb record: its checksum no longer matches.
    let mut bytes = hx.bytes();
    let at = bytes.windows(7).position(|w| w == b"\"title\"").unwrap() + 10;
    bytes[at] ^= 0x01;
    std::fs::write(&hx.0, &bytes).unwrap();
    let out = a.output(&["sync", "pull", "--from", hx.arg()]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("invalid Helix DB event"), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(a.bytes(), before, "zero writes after a checksum failure");

    // A torn jsonl tail and a garbage row, in every direction.
    for junk in ["{\"kind\":\"hit\",\"id\"", "not json at all\n"] {
        let bad = Bank::new(&d, "bad.jsonl");
        let mut text = String::from_utf8(src.bytes()).unwrap();
        text.push_str(junk);
        std::fs::write(&bad.0, text).unwrap();
        assert!(!a.output(&["sync", "pull", "--from", bad.arg()]).status.success(), "{junk}");
        assert_eq!(a.bytes(), before, "zero writes for {junk:?}");
        assert!(!bad.output(&["sync", "push", "--to", a.arg()]).status.success());
        assert_eq!(a.bytes(), before);
        assert!(!a.output(&["sync", "status", "--with", bad.arg()]).status.success());
    }

    // A corrupt destination is refused too, and the healthy source is untouched.
    let src_before = src.bytes();
    assert!(!src.output(&["sync", "push", "--to", hx.arg()]).status.success());
    assert_eq!(src.bytes(), src_before);
    assert_eq!(hx.bytes(), bytes);

    // A missing source and the same file twice are errors, not empty pulls.
    assert!(!a.output(&["sync", "pull", "--from", d.0.join("nope.jsonl").to_str().unwrap()]).status.success());
    assert!(!a.output(&["sync", "pull", "--from", a.arg()]).status.success());
    assert_eq!(a.bytes(), before);
}

#[test]
fn hxdb_and_jsonl_sync_both_ways() {
    let d = dir("mixed");
    let (a, b, _) = two_banks(&d, "a.hxdb", "b.jsonl");
    // Warm the index snapshot first; the pull must invalidate it like any other bank change.
    let q = "rotating the signing key during a release freeze";
    let recall = |bank: &Bank| bank.run(&["recall", "--q", q, "--k", "3"]);
    assert!(!recall(&a).contains("Rotating the signing key"));
    a.pull(&b);
    assert!(recall(&a).contains("Rotating the signing key"));
    b.pull(&a);
    assert_eq!(a.folded(), b.folded());
    let b_lines = b.export_lines();
    assert!(a.export_lines().iter().all(|l| b_lines.contains(l)));
    // The hxdb side is still a verified journal: every record is a checksummed row.
    let text = String::from_utf8(a.bytes()).unwrap();
    assert!(text.lines().all(|l| l.contains("\tV\t")), "hxdb records only");
    // And into a fresh hxdb from the jsonl side.
    let c = Bank::new(&d, "c.hxdb");
    b.push(&c);
    assert_eq!(c.folded(), b.folded());
}

fn pull_cmd(dest: &Bank, src: &Bank) -> Output {
    dest.output(&["sync", "pull", "--from", src.arg()])
}

#[test]
fn concurrent_writers_serialize_under_the_lock() {
    let d = dir("concurrent");
    for dest_file in ["dest.jsonl", "dest.hxdb"] {
        let dest = Bank::new(&d, dest_file);
        dest.bank("Dest seed", "the destination already holds one lesson");
        let mut sources = Vec::new();
        for n in 0..4 {
            let s = Bank::new(&d, &format!("src-{dest_file}-{n}.jsonl"));
            for k in 0..3 {
                let id = s.bank(&format!("Source {n} lesson {k}"), &format!("source {n} knows lesson number {k} well"));
                s.run(&["hit", &id, "--note", &format!("s{n}k{k}")]);
            }
            sources.push(s);
        }
        // Four pulls and four ordinary writers hit the same bank at once.
        let handles: Vec<_> = (0..4)
            .map(|n| {
                let (dest, src) = (dest.clone(), sources[n].clone());
                std::thread::spawn(move || {
                    let pull = pull_cmd(&dest, &src);
                    assert!(pull.status.success(), "{}", String::from_utf8_lossy(&pull.stderr));
                    dest.bank(&format!("Live writer {n}"), &format!("writer {n} banks while the pulls run"));
                })
            })
            .collect();
        for h in handles {
            h.join().unwrap();
        }
        // 1 seed + 12 pulled + 4 live, and every pulled event exactly once.
        assert_eq!(dest.ids().len(), 17, "{dest_file}");
        let lines = dest.export_lines();
        let mut unique = lines.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(lines.len(), unique.len(), "no event was appended twice ({dest_file})");
        let stats = dest.run(&["stats"]);
        assert!(stats.contains("17 discoveries") && stats.contains("12 hits"), "{stats}");
    }
}

/// A jsonl bank with `n` lessons written straight to disk, every second one with a keyed hit.
/// `kind` keeps ids and titles disjoint from other banks.
fn big_bank(d: &Dir, file: &str, kind: &str, n: usize) -> Bank {
    let seed = Bank::new(d, &format!("seed-{kind}.jsonl"));
    let id = seed.bank("Template", "template lesson for the large bank");
    let template = String::from_utf8(seed.bytes()).unwrap().lines().next().unwrap().to_string();
    let mut text = String::new();
    for i in 0..n {
        text.push_str(&template.replace(&id, &format!("in-{kind}{i:05}")).replace("Template", &format!("Lesson {kind} {i}")));
        text.push('\n');
        if i % 2 == 0 {
            text.push_str(&format!("{{\"kind\":\"hit\",\"id\":\"in-{kind}{i:05}\",\"ts\":1796251072,\"note\":\"{kind}{i}\",\"outcome_id\":\"{kind}-{i}\"}}\n"));
        }
    }
    let bank = Bank::new(d, file);
    std::fs::write(&bank.0, text).unwrap();
    bank
}

#[test]
fn two_thousand_lesson_banks_sync_in_under_a_second() {
    let d = dir("timing");
    let a_src = big_bank(&d, "a-src.jsonl", "a", 2000);
    let b_src = big_bank(&d, "b-src.jsonl", "b", 2000);
    for (n, (a_hx, b_hx)) in [(false, false), (true, false), (true, true), (false, true)].into_iter().enumerate() {
        let make = |src: &Bank, hx: bool, tag: &str| {
            if hx {
                hxdb_of(&d, src, &format!("{tag}{n}.hxdb"))
            } else {
                let to = Bank::new(&d, &format!("{tag}{n}.jsonl"));
                std::fs::copy(&src.0, &to.0).unwrap();
                to
            }
        };
        let (a, b) = (make(&a_src, a_hx, "a"), make(&b_src, b_hx, "b"));
        let started = Instant::now();
        let out = a.pull(&b);
        let elapsed = started.elapsed();
        println!("sync 2000+2000 lessons a(hxdb={a_hx}) <- b(hxdb={b_hx}): {}, {elapsed:?}", out.trim());
        assert!(out.starts_with("pulled 3000 event(s)"), "{out}");
        assert!(elapsed.as_millis() < 1000, "pull took {elapsed:?}");
        let started = Instant::now();
        let again = a.pull(&b);
        let idle = started.elapsed();
        assert!(again.starts_with("pulled 0 event(s)"), "{again}");
        assert!(idle.as_millis() < 1000, "idle pull took {idle:?}");
        assert_eq!(a.ids().len(), 4000);
    }
}

#[test]
fn an_outcome_counts_once_across_sync() {
    let d = dir("outcome");
    let a = Bank::new(&d, "a.jsonl");
    let b = Bank::new(&d, "b.hxdb");
    let x = a.bank("Retry the flaky upload", "the upload fails once and works on retry");
    b.pull(&a);
    // The same observed outcome reaches both machines with different notes.
    a.run(&["hit", &x, "--note", "seen on laptop", "--outcome-id", "run-77"]);
    b.run(&["hit", &x, "--note", "seen on server", "--outcome-id", "run-77"]);
    // A second, distinct outcome is recorded on one side only.
    b.run(&["hit", &x, "--note", "later", "--outcome-id", "run-78"]);
    a.pull(&b);
    b.pull(&a);
    a.pull(&b);
    for bank in [&a, &b] {
        let shown = bank.run(&["show", &x]);
        assert!(shown.contains("2 hit / 0 miss"), "{shown}");
    }
    assert_eq!(a.folded(), b.folded());
    // run-77 is one event on each side: the other side's copy is not appended.
    for bank in [&a, &b] {
        assert_eq!(bank.export_lines().iter().filter(|l| l.contains("run-77")).count(), 1);
    }
    // Same id, opposite verdicts: each bank keeps its own and says so; neither counts it twice.
    a.run(&["hit", &x, "--note", "ok", "--outcome-id", "run-90"]);
    b.run(&["miss", &x, "--note", "failed", "--outcome-id", "run-90"]);
    let status = a.run(&["sync", "status", "--with", b.arg()]);
    assert!(status.contains("1 conflicting outcome"), "{status}");
    let out = a.pull(&b);
    assert!(out.contains("kept local"), "{out}");
    assert!(a.run(&["show", &x]).contains("3 hit / 0 miss"));
    assert!(b.run(&["show", &x]).contains("2 hit / 1 miss"));
}
