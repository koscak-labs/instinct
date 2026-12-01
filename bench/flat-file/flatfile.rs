// Flat memory file versus an Instinct bank, 80 hand-written developer lessons, 60 queries, offline.
// Drives the `instinct` executable exactly as a user would. No model calls, no network, std only.
// Run: cargo run --release --locked --offline --example flatfile
use std::{
    collections::HashMap,
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    time::Instant,
};

const LESSONS: &str = include_str!("lessons.tsv");
const QUERIES: &str = include_str!("queries.tsv");
const HOLDOUT: &str = include_str!("holdout.tsv");
const HOLDOUT2: &str = include_str!("holdout2.tsv");

struct Lesson {
    key: String,
    title: String,
    when: String,
    found: String,
    how: String,
    evidence: String,
    reconsider: String,
}

struct Query {
    tag: String,
    target: String,
    text: String,
}

fn parse_lessons() -> Vec<Lesson> {
    LESSONS
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let f: Vec<&str> = l.split('|').collect();
            assert_eq!(f.len(), 7, "lesson line needs 7 fields: {l}");
            Lesson {
                key: f[0].into(),
                title: f[1].into(),
                when: f[2].into(),
                found: f[3].into(),
                how: f[4].into(),
                evidence: f[5].into(),
                reconsider: f[6].into(),
            }
        })
        .collect()
}

fn parse_queries(src: &str) -> Vec<Query> {
    src.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let f: Vec<&str> = l.splitn(3, '|').collect();
            assert_eq!(f.len(), 3, "query line needs 3 fields: {l}");
            Query { tag: f[0].into(), target: f[1].into(), text: f[2].into() }
        })
        .collect()
}

/// The engine sits next to the example directory: target/<profile>/instinct.
fn engine_path() -> PathBuf {
    if let Ok(p) = env::var("FLATFILE_INSTINCT") {
        return PathBuf::from(p);
    }
    let exe = env::current_exe().expect("current exe");
    let p = exe.parent().and_then(Path::parent).expect("target dir").join("instinct");
    {
        // `cargo run --example` does not build the binary target, so build it here every time.
        // Cargo makes this a no-op when the binary is fresh, and a stale binary never gets measured.
        let mut c = Command::new(env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
        c.args(["build", "--locked", "--offline", "--bin", "instinct"]);
        if p.parent().and_then(|d| d.file_name()).map(|n| n == "release").unwrap_or(false) {
            c.arg("--release");
        }
        assert!(c.status().expect("run cargo").success(), "building the instinct binary failed");
    }
    assert!(p.is_file(), "engine not found at {}; build it or set FLATFILE_INSTINCT", p.display());
    p
}

struct Engine {
    bin: PathBuf,
    store: PathBuf,
    calls: u32,
    ms: f64,
}

impl Engine {
    fn run(&mut self, args: &[String]) -> String {
        let mut cmd = Command::new(&self.bin);
        for (k, _) in env::vars_os().filter(|(k, _)| k.to_string_lossy().starts_with("INSTINCT_")) {
            cmd.env_remove(k);
        }
        cmd.env("INSTINCT_STORE", &self.store).args(args);
        // FLATFILE_CONCEPTS=0 measures the same binary with the synonym groups off (INSTINCT_CONCEPTS=0).
        if let Ok(v) = env::var("FLATFILE_RARE") {
            cmd.env("INSTINCT_RARE", v);
        }
        if let Ok(v) = env::var("FLATFILE_CONCEPTS") {
            cmd.env("INSTINCT_CONCEPTS", v);
        }
        let t = Instant::now();
        let out = cmd.output().expect("start instinct");
        self.ms += t.elapsed().as_secs_f64() * 1000.0;
        self.calls += 1;
        assert!(out.status.success(), "instinct {:?} failed: {}", args, String::from_utf8_lossy(&out.stderr));
        String::from_utf8(out.stdout).expect("utf8")
    }
}

/// Render the whole bank as one markdown memory file, the CLAUDE.md / AGENTS.md way.
fn render_flat(lessons: &[Lesson]) -> String {
    let mut s = String::from("# Project lessons\n\n");
    for l in lessons {
        s.push_str(&format!("## {}\n- When: {}\n- Found: {}\n- How: {}\n- Evidence: {}\n", l.title, l.when, l.found, l.how, l.evidence));
        if !l.reconsider.is_empty() {
            s.push_str(&format!("- Reconsider: {}\n", l.reconsider));
        }
        s.push('\n');
    }
    s
}

/// Recall prints one block per lesson, first line `[in-xxxx] Title ...`.
fn ids_of(out: &str) -> Vec<String> {
    out.lines()
        .filter_map(|l| l.strip_prefix("[in-").and_then(|r| r.split(']').next()).map(|r| format!("in-{r}")))
        .collect()
}

#[derive(Default, Clone)]
struct Agg {
    n: usize,
    top1: usize,
    present: usize,
    bytes: usize,
    wrong: usize,
    nonempty: usize,
}

struct Row {
    tag: String,
    target: String,
    text: String,
    flat_bytes: usize,
    k1: Vec<String>,
    k1_bytes: usize,
    k3: Vec<String>,
    k3_bytes: usize,
}

fn main() {
    let started = Instant::now();
    let lessons = parse_lessons();
    let queries = parse_queries(QUERIES);
    let holdout = parse_queries(HOLDOUT);
    let holdout2 = parse_queries(HOLDOUT2);
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("bench/flat-file");
    let dir = env::temp_dir().join(format!("instinct-flatfile-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let mut eng = Engine { bin: engine_path(), store: dir.join("bank.hxdb"), calls: 0, ms: 0.0 };

    // Timing mode: `FLATFILE_LATENCY=N` writes N synthetic lessons, migrates them to the native store, and times
    // 33 cold `recall --k=1` processes (the first 3 build the index snapshot and are dropped). Prints p50 and p95
    // in ms. This is the hook path with a verified snapshot on disk.
    if let Ok(n) = env::var("FLATFILE_LATENCY") {
        let n: usize = n.parse().expect("FLATFILE_LATENCY is a lesson count");
        let jsonl = dir.join("lat.jsonl");
        let mut body = String::new();
        for i in 0..n {
            let cue = if i == 0 { "approved headline".to_string() } else { format!("delivery packing group{i} item{i}") };
            body.push_str(&format!(
                "{{\"kind\":\"discovery\",\"id\":\"fixture-{i}\",\"title\":\"Task {i}\",\"when\":\"{cue}\",\"found\":\"The requested edit worked\",\"how\":\"Use the accepted revision\",\"evidence\":\"Checked the output\",\"source\":\"banked\",\"state\":\"candidate\"}}\n"
            ));
        }
        fs::write(&jsonl, body).unwrap();
        let native = dir.join("lat.hxdb");
        let mut mig = Command::new(&eng.bin);
        for (k, _) in env::vars_os().filter(|(k, _)| k.to_string_lossy().starts_with("INSTINCT_")) {
            mig.env_remove(k);
        }
        let ok = mig.arg("migrate").arg("--store").arg(&jsonl).arg("--to").arg(&native).output().expect("migrate").status.success();
        assert!(ok, "migrate failed");
        eng.store = native;
        let mut samples: Vec<f64> = Vec::new();
        for trial in 0..33 {
            let id = 1 + (trial * 271) % (n - 1);
            let t = Instant::now();
            let out = eng.run(&["recall".into(), format!("--q=delivery packing group{id} item{id}"), "--k=1".into()]);
            let ms = t.elapsed().as_secs_f64() * 1000.0;
            assert!(out.contains(&format!("Task {id}")), "wrong lesson for {id}: {out}");
            if trial >= 3 {
                samples.push(ms);
            }
        }
        samples.sort_by(f64::total_cmp);
        println!("latency lessons={n} p50_ms={:.2} p95_ms={:.2} snapshot_idx={}", samples[samples.len() / 2], samples[samples.len() * 95 / 100], eng.store.with_extension("hxdb.idx").exists());
        let _ = fs::remove_dir_all(&dir);
        return;
    }

    // Arm B: bank every lesson the way a user would.
    let mut ids: HashMap<String, String> = HashMap::new();
    for l in &lessons {
        let mut a: Vec<String> = vec!["bank".into()];
        for (k, v) in [("title", &l.title), ("when", &l.when), ("found", &l.found), ("how", &l.how), ("evidence", &l.evidence)] {
            a.push(format!("--{k}={v}"));
        }
        if !l.reconsider.is_empty() {
            a.push(format!("--reconsider={}", l.reconsider));
        }
        let out = eng.run(&a);
        let id = out.split_whitespace().nth(1).unwrap_or("").to_string();
        assert!(id.starts_with("in-"), "bank gave no id for {}: {out}", l.key);
        ids.insert(l.key.clone(), id);
    }
    let by_id: HashMap<String, String> = ids.iter().map(|(k, v)| (v.clone(), k.clone())).collect();
    let n_lessons = lessons.len();

    // Blind-set mode: `FLATFILE_HOLDOUT=path` banks the lessons, asks every `para|Lxx|q` and `none|-|q` line
    // for one result, prints per-line detail and the score `correct_first - 2 * wrong_injected`, then exits.
    if let Ok(path) = env::var("FLATFILE_HOLDOUT") {
        let src = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {path}: {e}"));
        let set = parse_queries(&src);
        let (mut correct, mut wrong, mut none_inj, mut n_para, mut n_none) = (0, 0, 0, 0, 0);
        for q in &set {
            let out = eng.run(&["recall".into(), format!("--q={}", q.text), "--k=1".into()]);
            let got: Vec<String> = ids_of(&out).iter().map(|i| by_id.get(i).cloned().unwrap_or(i.clone())).collect();
            let first = got.first().cloned().unwrap_or_else(|| "-".into());
            if q.target != "-" {
                n_para += 1;
                if first == q.target {
                    correct += 1;
                } else if !got.is_empty() {
                    wrong += 1;
                }
            } else {
                n_none += 1;
                none_inj += got.len();
                wrong += got.len();
            }
            println!("{}\t{}\t{}\t{}", q.tag, q.target, first, q.text);
        }
        println!(
            "para={n_para} none={n_none} correct_first={correct} wrong_injected={wrong} (of which none_injected={none_inj}) score={}",
            correct as i64 - 2 * wrong as i64
        );
        let _ = fs::remove_dir_all(&dir);
        return;
    }

    // Arm A: one flat file.
    let flat = render_flat(&lessons);
    fs::write(here.join("flat-memory.md"), &flat).unwrap();

    let recall = |eng: &mut Engine, q: &str, k: usize| -> (Vec<String>, usize) {
        let out = eng.run(&["recall".into(), format!("--q={q}"), format!("--k={k}")]);
        (ids_of(&out).iter().map(|i| by_id.get(i).cloned().unwrap_or(i.clone())).collect(), out.len())
    };

    let run_set = |eng: &mut Engine, set: &[Query]| -> Vec<Row> {
        let mut rows: Vec<Row> = Vec::new();
        for q in set {
            let (k1, k1_bytes) = recall(eng, &q.text, 1);
            let (k3, k3_bytes) = recall(eng, &q.text, 3);
            rows.push(Row { tag: q.tag.clone(), target: q.target.clone(), text: q.text.clone(), flat_bytes: flat.len(), k1, k1_bytes, k3, k3_bytes });
        }
        rows
    };
    let rows = run_set(&mut eng, &queries);
    // The holdout was written before the concept table existed. Same bank, same recall, queried before
    // the stale-lesson step changes the bank.
    let hrows = run_set(&mut eng, &holdout);
    let h2rows = run_set(&mut eng, &holdout2);

    // Aggregate per group and arm. The last field picks the query set (false = queries.tsv, true = holdout.tsv).
    let groups: Vec<(&str, Vec<&str>, u8)> = vec![
        ("all_hit", vec!["exact", "infl", "para"], 0),
        ("exact", vec!["exact"], 0),
        ("inflected", vec!["infl"], 0),
        ("paraphrase", vec!["para"], 0),
        ("unrelated_all", vec!["far", "near"], 0),
        ("unrelated_far", vec!["far"], 0),
        ("unrelated_near_software", vec!["near"], 0),
        ("holdout_paraphrase", vec!["para"], 1),
        ("holdout_unrelated_all", vec!["far", "near"], 1),
        ("holdout_unrelated_far", vec!["far"], 1),
        ("holdout_unrelated_near_software", vec!["near"], 1),
        ("holdout2_paraphrase", vec!["para"], 2),
        ("holdout2_unrelated_all", vec!["far", "near"], 2),
        ("holdout2_unrelated_far", vec!["far"], 2),
        ("holdout2_unrelated_near_software", vec!["near"], 2),
    ];
    let mut tsv = String::from("arm\tgroup\tqueries\ttarget_in_top1\ttarget_in_output\tmean_bytes\ttotal_bytes\twrong_lessons_injected\tqueries_that_inject_something\n");
    let mut summary: Vec<(String, String, Agg)> = Vec::new();
    for (gname, tags, is_holdout) in &groups {
        let src = match *is_holdout { 0 => &rows, 1 => &hrows, _ => &h2rows };
        let sel: Vec<&Row> = src.iter().filter(|r| tags.contains(&r.tag.as_str())).collect();
        let hit_group = sel.first().map(|r| r.target != "-").unwrap_or(false);
        let mut a = Agg::default();
        let mut b1 = Agg::default();
        let mut b3 = Agg::default();
        for r in &sel {
            a.n += 1;
            a.present += hit_group as usize;
            a.bytes += r.flat_bytes;
            a.wrong += if hit_group { n_lessons - 1 } else { n_lessons };
            a.nonempty += 1;
            for (agg, got, bytes) in [(&mut b1, &r.k1, r.k1_bytes), (&mut b3, &r.k3, r.k3_bytes)] {
                agg.n += 1;
                agg.bytes += bytes;
                agg.nonempty += (!got.is_empty()) as usize;
                if hit_group {
                    agg.top1 += (got.first() == Some(&r.target)) as usize;
                    agg.present += got.contains(&r.target) as usize;
                    agg.wrong += got.iter().filter(|g| **g != r.target).count();
                } else {
                    agg.wrong += got.len();
                }
            }
        }
        for (arm, agg) in [("A_flat_file", a), ("B_instinct_k1", b1), ("B_instinct_k3", b3)] {
            let top1 = if arm == "A_flat_file" || !hit_group { "-".to_string() } else { agg.top1.to_string() };
            let present = if hit_group { agg.present.to_string() } else { "-".to_string() };
            let mean = if agg.n > 0 { agg.bytes as f64 / agg.n as f64 } else { 0.0 };
            tsv.push_str(&format!("{arm}\t{gname}\t{}\t{top1}\t{present}\t{mean:.0}\t{}\t{}\t{}\n", agg.n, agg.bytes, agg.wrong, agg.nonempty));
            summary.push((arm.to_string(), gname.to_string(), agg));
        }
    }
    fs::write(here.join("results.tsv"), &tsv).unwrap();

    // Per-query detail.
    for (file, set) in [("results-queries.tsv", &rows), ("results-holdout.tsv", &hrows), ("results-holdout2.tsv", &h2rows)] {
        let mut q = String::from("tag\ttarget\tquery\tflat_bytes\tk1_returned\tk1_bytes\tk3_returned\tk3_bytes\ttarget_rank_in_k3\n");
        for r in set {
            let rank = r.k3.iter().position(|g| *g == r.target).map(|p| (p + 1).to_string()).unwrap_or("-".into());
            q.push_str(&format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n", r.tag, r.target, r.text, r.flat_bytes, r.k1.join(","), r.k1_bytes, r.k3.join(","), r.k3_bytes, rank));
        }
        fs::write(here.join(file), &q).unwrap();
    }

    // Stale-lesson case: three `miss` feedbacks on one lesson, then ask the same question again.
    let mut st = String::from("arm\tlesson\tquery\tstate\tin_top1\tin_top3\tbytes\treturned\n");
    for (key, tag) in [("L16", "exact"), ("L63", "infl")] {
        let query = queries.iter().find(|x| x.target == key && x.tag == tag).expect("stale query").text.clone();
        let before = recall(&mut eng, &query, 3);
        let id = ids[key].clone();
        for i in 0..3 {
            eng.run(&["miss".into(), id.clone(), format!("--note=Synthetic stale check {}: advice did not fit", i + 1)]);
        }
        let after1 = recall(&mut eng, &query, 1);
        let after3 = recall(&mut eng, &query, 3);
        let top1 = |v: &(Vec<String>, usize)| (v.0.first().map(|s| s.as_str()) == Some(key)).to_string();
        let top3 = |v: &(Vec<String>, usize)| v.0.iter().any(|s| s == key).to_string();
        st.push_str(&format!("B_instinct\t{key}\t{query}\tbefore_3_misses\t{}\t{}\t{}\t{}\n", top1(&before), top3(&before), before.1, before.0.join(",")));
        st.push_str(&format!("B_instinct\t{key}\t{query}\tafter_3_misses_k1\t{}\t{}\t{}\t{}\n", top1(&after1), top3(&after1), after1.1, after1.0.join(",")));
        st.push_str(&format!("B_instinct\t{key}\t{query}\tafter_3_misses_k3\t{}\t{}\t{}\t{}\n", top1(&after3), top3(&after3), after3.1, after3.0.join(",")));
        st.push_str(&format!("A_flat_file\t{key}\t{query}\tafter_3_misses\tn/a\ttrue\t{}\t(whole file)\n", flat.len()));
    }
    fs::write(here.join("results-stale.tsv"), &st).unwrap();

    // Print the headline table.
    println!("{tsv}");
    println!("{st}");
    println!(
        "flat file: {} bytes, {} lessons | engine calls: {} | mean call {:.1} ms | total {:.1} s",
        flat.len(),
        n_lessons,
        eng.calls,
        eng.ms / eng.calls as f64,
        started.elapsed().as_secs_f64()
    );
    let _ = fs::remove_dir_all(&dir);
}
