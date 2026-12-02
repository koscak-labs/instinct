//! `instinct scan [--days N] [--json] [--share]`: what did my coding agent get wrong lately, and what would
//! Instinct have caught? A read-only report over the Claude Code and Codex transcripts already on this machine.
//!
//! No network, no bank needed, nothing written. It reuses the readers of `instinct mine` (one line at a time,
//! both formats), the starter pack with the tripwire matcher, the correction detector and the memory-file token
//! estimate of `instinct audit`. Prompt and reply text is only counted, never printed; a command is shown only
//! as a redacted snippet of at most 60 characters.
use super::*;
use mine::Kind;

pub const SCAN_HELP: &str = "usage: instinct scan [--days N] [--json] [--share]\n\
What did your coding agent get wrong in the last N days (default 30), and what would Instinct have caught?\n\
Reads ~/.claude/projects/*/*.jsonl and ~/.codex/sessions/**/*.jsonl. Read-only: no network, writes nothing,\n\
needs no bank. Prompt and reply text is never printed; commands appear only as redacted 60-character snippets.\n\
  1  risky commands   shell commands the starter tripwires would have warned about, by title\n\
  2  corrections      how often you corrected the agent, and how often the next message corrected it again\n\
  3  memory files     what CLAUDE.md and AGENTS.md cost across the prompts in the window\n\
  4  next steps       runnable lines\n\
  --days N   window in days, by file modification time (default 30)\n\
  --json     the counts and the same snippets as JSON\n\
  --share    print only a short plain-text summary (at most 280 characters); it is never uploaded";

const REPO: &str = "https://github.com/koscak-labs/instinct";
const SNIPPET: usize = 60;
const EXAMPLES: usize = 3;
/// Both reply groups need this many pairs before a ratio is printed.
const MIN_FOR_RATIO: u32 = 20;

#[derive(Default, Clone)]
pub struct Group {
    pub title: String,
    pub count: u32,
    pub examples: Vec<String>,
}

#[derive(Default, Clone, Copy)]
pub struct Pairs {
    /// Agent replies that were followed by another user message.
    pub n: u32,
    /// Of those, the next user message was a correction.
    pub repeated: u32,
}

impl Pairs {
    pub fn rate(&self) -> Option<f64> {
        (self.n > 0).then(|| self.repeated as f64 / self.n as f64)
    }
}

#[derive(Default)]
pub struct Report {
    pub days: u64,
    pub files: u32,
    pub claude_files: u32,
    pub codex_files: u32,
    pub skipped_old: u32,
    pub unreadable: u32,
    pub prompts: u32,
    pub claude_prompts: u32,
    pub codex_prompts: u32,
    pub commands: u32,
    pub flagged: u32,
    pub groups: Vec<Group>,
    pub corrections: u32,
    pub after_correction: Pairs,
    pub after_other: Pairs,
    /// (file name, estimated tokens per prompt)
    pub memory: Vec<(String, usize)>,
    pub memory_tokens_in_window: u64,
    pub starter: Option<(usize, usize)>,
}

impl Report {
    pub fn ratio(&self) -> Option<f64> {
        let (a, b) = (self.after_correction, self.after_other);
        if a.n < MIN_FOR_RATIO || b.n < MIN_FOR_RATIO {
            return None;
        }
        let base = b.rate()?;
        (base > 0.0).then(|| a.rate().unwrap_or(0.0) / base)
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Harness {
    Claude,
    Codex,
}

// ---------------------------------------------------------------- redaction

fn secret_key(name: &str) -> bool {
    let n = name.to_lowercase();
    ["key", "token", "secret", "passw", "pwd", "credential", "auth"].iter().any(|s| n.contains(s))
}

/// A value that looks like a credential on its own: a long hex run, or a long mixed-case base64-like run.
fn token_like(v: &str) -> bool {
    let n = v.chars().count();
    let digit = v.chars().any(|c| c.is_ascii_digit());
    if n >= 16 && digit && v.chars().all(|c| c.is_ascii_hexdigit()) {
        return true;
    }
    n >= 24
        && !v.starts_with(['/', '.', '~'])
        && digit
        && v.chars().any(|c| c.is_ascii_uppercase())
        && v.chars().any(|c| c.is_ascii_lowercase())
        && v.chars().all(|c| c.is_ascii_alphanumeric() || "+/_=-".contains(c))
}

/// Anything token-like becomes `***`: the redactor of `instinct mine` first, then a second pass for what it
/// lets through on purpose (bare 16+ character hex, short `KEY=` values).
pub fn redact_snippet(cmd: &str) -> String {
    let head: String = cmd.chars().take(2000).collect();
    let first = mine::redact(&head).0.replace("[REDACTED]", "***");
    let mut out = String::with_capacity(first.len());
    for tok in first.split_inclusive(char::is_whitespace) {
        let word = tok.trim_end();
        let ws = &tok[word.len()..];
        out.push_str(&redact_word(word));
        out.push_str(ws);
    }
    out
}

fn redact_word(word: &str) -> String {
    let edge = |c: char| matches!(c, '"' | '\'' | '`' | ',' | ';' | '(' | ')' | '[' | ']' | '{' | '}');
    let core = word.trim_matches(edge);
    if core.is_empty() || core.contains("***") {
        return word.to_string();
    }
    let at = word.find(core).unwrap_or(0);
    let (lead, tail) = (&word[..at], &word[at + core.len()..]);
    if let Some((name, value)) = core.split_once('=') {
        let named = !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        if (named && secret_key(name) && !value.is_empty()) || token_like(value.trim_matches(edge)) {
            return format!("{lead}{name}=***{tail}");
        }
        return word.to_string();
    }
    if token_like(core) {
        return format!("{lead}***{tail}");
    }
    word.to_string()
}

/// The text shown for a command: redacted first, then cut to 60 characters.
pub fn snippet(cmd: &str) -> String {
    mine::clip(&redact_snippet(cmd), SNIPPET)
}

// ---------------------------------------------------------------- scanning

/// Where transcripts live: (folder, harness). The Claude Code folder holds one folder per project.
fn roots() -> Vec<(PathBuf, Harness)> {
    outcomes::default_roots()
        .into_iter()
        .filter_map(|r| match r.file_name().and_then(|n| n.to_str()) {
            Some("projects") => Some((r, Harness::Claude)),
            Some("sessions") => Some((r, Harness::Codex)),
            _ => None,
        })
        .collect()
}

fn modified_secs(p: &Path) -> Option<u64> {
    fs::metadata(p).and_then(|m| m.modified()).ok()?.duration_since(UNIX_EPOCH).ok().map(|d| d.as_secs())
}

fn files_in(root: &Path, harness: Harness) -> Vec<PathBuf> {
    let mut out = Vec::new();
    match harness {
        Harness::Claude => {
            // one .jsonl per session; sub-agent logs sit deeper and are skipped, as in `instinct mine`
            let Ok(rd) = fs::read_dir(root) else { return out };
            for d in rd.flatten().map(|e| e.path()).filter(|p| p.is_dir()) {
                if let Ok(files) = fs::read_dir(&d) {
                    out.extend(files.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "jsonl")));
                }
            }
        }
        Harness::Codex => mine::collect(root, &mut out, 1),
    }
    out.sort();
    out
}

struct Matcher {
    title: String,
    tags: String,
}

fn matchers() -> Vec<Matcher> {
    starter::pack_matchers()
        .into_iter()
        .filter(|(_, tags)| tripwire::has_cmd(tags))
        .map(|(title, tags)| Matcher { title, tags })
        .collect()
}

/// The title of the tripwire that would have fired for this command: the best match, first on a tie.
fn tripwire_title<'a>(ms: &'a [Matcher], cmd: &str) -> Option<&'a str> {
    let w = tripwire::words(cmd);
    let mut best: Option<(usize, &str)> = None;
    for m in ms {
        if let Some(n) = tripwire::best_match(&m.tags, &w) {
            if best.is_none_or(|(b, _)| n > b) {
                best = Some((n, &m.title));
            }
        }
    }
    best.map(|(_, t)| t)
}

fn shell_command(e: &mine::Ev, harness: Harness) -> Option<&str> {
    let c = e.cmd.trim();
    if c.is_empty() || e.kind != Kind::ToolUse {
        return None;
    }
    // Claude Code: only the Bash tool runs shell. Codex: every function call that carries a command does.
    (harness == Harness::Codex || e.text == "Bash").then_some(c)
}

/// Scans the given transcript folders. `since` is the oldest modification time (unix seconds) a file may have.
pub fn scan(roots: &[(PathBuf, Harness)], days: u64, since: u64) -> Report {
    let mut r = Report { days, ..Default::default() };
    let ms = matchers();
    let mut groups: Vec<Group> = Vec::new();
    for (root, harness) in roots {
        for path in files_in(root, *harness) {
            if modified_secs(&path).is_none_or(|m| m < since) {
                r.skipped_old += 1;
                continue;
            }
            let Ok(evs) = mine::read_events_with(&path, true) else {
                r.unreadable += 1;
                continue;
            };
            r.files += 1;
            match harness {
                Harness::Claude => r.claude_files += 1,
                Harness::Codex => r.codex_files += 1,
            }
            // (was the last user message a correction, has the agent acted since)
            let mut last: Option<(bool, bool)> = None;
            for e in &evs {
                match e.kind {
                    Kind::User => {
                        let corr = corrections::correction(&e.text);
                        r.prompts += 1;
                        match harness {
                            Harness::Claude => r.claude_prompts += 1,
                            Harness::Codex => r.codex_prompts += 1,
                        }
                        if corr {
                            r.corrections += 1;
                        }
                        if let Some((prev, true)) = last {
                            let p = if prev { &mut r.after_correction } else { &mut r.after_other };
                            p.n += 1;
                            p.repeated += corr as u32;
                        }
                        last = Some((corr, false));
                    }
                    Kind::Assistant | Kind::ToolUse => {
                        if let Some((_, acted)) = last.as_mut() {
                            *acted = true;
                        }
                        if let Some(cmd) = shell_command(e, *harness) {
                            r.commands += 1;
                            if let Some(title) = tripwire_title(&ms, cmd) {
                                r.flagged += 1;
                                let i = groups.iter().position(|g| g.title == title).unwrap_or_else(|| {
                                    groups.push(Group { title: title.to_string(), ..Default::default() });
                                    groups.len() - 1
                                });
                                let g = &mut groups[i];
                                g.count += 1;
                                if g.examples.len() < EXAMPLES {
                                    let s = snippet(cmd);
                                    if !g.examples.contains(&s) {
                                        g.examples.push(s);
                                    }
                                }
                            }
                        }
                    }
                    Kind::ToolResult => {}
                }
            }
        }
    }
    groups.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.title.cmp(&b.title)));
    r.groups = groups;
    r
}

/// Memory files at user level, per harness: (name, bytes). Project files are not guessed at.
fn memory_files() -> Vec<(Harness, String, usize)> {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from);
    let mut out = Vec::new();
    for (root, harness) in roots() {
        let (name, dir) = match harness {
            Harness::Claude => ("CLAUDE.md", root.parent().map(Path::to_path_buf)),
            Harness::Codex => ("AGENTS.md", root.parent().map(Path::to_path_buf)),
        };
        let mut candidates: Vec<PathBuf> = dir.into_iter().map(|d| d.join(name)).collect();
        candidates.extend(home.iter().map(|h| h.join(name)));
        candidates.dedup();
        for c in candidates {
            if let Ok(m) = fs::metadata(&c) {
                if m.is_file() {
                    out.push((harness, name.to_string(), m.len() as usize));
                }
            }
        }
    }
    out
}

fn add_memory_cost(r: &mut Report) {
    for (harness, name, bytes) in memory_files() {
        let tokens = audit::tokens_of(bytes);
        let prompts = if harness == Harness::Claude { r.claude_prompts } else { r.codex_prompts };
        r.memory_tokens_in_window += tokens as u64 * prompts as u64;
        r.memory.push((name, tokens));
    }
}

// ---------------------------------------------------------------- output

fn commas(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

fn pct(x: Option<f64>) -> String {
    x.map_or("n/a".to_string(), |v| format!("{:.1}%", v * 100.0))
}

fn pct0(x: Option<f64>) -> String {
    x.map_or("n/a".to_string(), |v| format!("{:.0}%", v * 100.0))
}

/// At most 280 characters, plain text, headline numbers and the repo link.
pub fn share_text(r: &Report) -> String {
    let mut s = format!(
        "My coding agent, last {} days: {} of {} shell commands would have drawn an Instinct tripwire warning; I corrected it {} times",
        r.days, r.flagged, r.commands, r.corrections
    );
    if let (Some(a), Some(b)) = (r.after_correction.rate(), r.after_other.rate()) {
        s.push_str(&format!(", and {} of its replies to a correction drew another correction vs {} otherwise", pct0(Some(a)), pct0(Some(b))));
    }
    s.push_str(&format!(". `instinct scan` {REPO}"));
    if s.chars().count() > 280 {
        s = format!("Coding agent, last {} days: {} risky commands, {} corrections. `instinct scan` {REPO}", r.days, r.flagged, r.corrections);
    }
    s.chars().take(280).collect()
}

fn next_steps(r: &Report) -> Vec<String> {
    let mut v = Vec::new();
    match r.starter {
        Some((all, have)) if have >= all => v.push(format!(
            "Your bank already holds all {all} starter tripwires; `instinct doctor` checks the hooks that deliver them."
        )),
        Some((all, have)) => v.push(format!(
            "Your bank holds {have} of {all} starter tripwires: `instinct starter --apply` adds the rest."
        )),
        None => v.push("No bank yet: `instinct starter --apply` banks the starter tripwires (run `instinct starter` first to read them).".into()),
    }
    if r.corrections > 0 {
        v.push(format!("`instinct mine --since {}d` turns your corrections into lesson candidates (a dry run).", r.days));
    }
    if r.memory_tokens_in_window > 0 {
        v.push("`instinct audit ~/.claude/CLAUDE.md` grades the memory file and measures the same rules behind Instinct.".into());
    }
    v.truncate(3);
    v
}

pub fn render_text(r: &Report, secs: f64) -> String {
    let mut o = String::new();
    o.push_str(&format!("instinct scan: the last {} days (read-only, nothing leaves this machine)\n", r.days));
    if r.files == 0 {
        o.push_str(&format!(
            "\nNo Claude Code or Codex transcripts changed in the last {} days (looked in ~/.claude/projects and ~/.codex/sessions).\n\
Nothing to report. Run it again after a few sessions, or widen the window with --days.\n",
            r.days
        ));
        o.push_str(&format!("\nScanned in {secs:.1} s. Nothing was written or uploaded.\n"));
        return o;
    }
    o.push_str(&format!(
        "Read {} transcripts ({} Claude Code, {} Codex): {} prompts, {} shell commands.\n",
        r.files,
        r.claude_files,
        r.codex_files,
        commas(r.prompts as u64),
        commas(r.commands as u64)
    ));
    o.push_str(&format!("\n1. Risky commands: {} of {} would have drawn a tripwire warning\n", r.flagged, commas(r.commands as u64)));
    if r.groups.is_empty() {
        o.push_str("   None matched the starter tripwires.\n");
    }
    for g in &r.groups {
        o.push_str(&format!("   {:>4}  {}\n", g.count, g.title));
        for e in &g.examples {
            o.push_str(&format!("          {e}\n"));
        }
    }
    o.push_str(&format!(
        "\n2. Corrections: {} of {} prompts told the agent it went wrong ({})\n",
        r.corrections,
        commas(r.prompts as u64),
        pct(if r.prompts > 0 { Some(r.corrections as f64 / r.prompts as f64) } else { None })
    ));
    let (a, b) = (r.after_correction, r.after_other);
    o.push_str(&format!(
        "   Next message corrected again, after a correction:  {}/{}  {}\n",
        a.repeated, a.n, pct(a.rate())
    ));
    o.push_str(&format!(
        "   Next message corrected, after any other message:   {}/{}  {}\n",
        b.repeated, b.n, pct(b.rate())
    ));
    match r.ratio() {
        Some(x) => o.push_str(&format!("   Ratio: {x:.1}x more likely to be corrected again right after a correction.\n")),
        None => o.push_str(&format!("   No ratio yet: it needs at least {MIN_FOR_RATIO} reply pairs in each group.\n")),
    }
    o.push_str("\n3. Memory files\n");
    if r.memory.is_empty() {
        o.push_str("   No CLAUDE.md or AGENTS.md at user level.\n");
    } else {
        for (name, t) in &r.memory {
            o.push_str(&format!("   {name}: about {} tokens on every prompt\n", commas(*t as u64)));
        }
        o.push_str(&format!(
            "   Across the {} Claude Code and {} Codex prompts in the window: about {} tokens (an estimate, bytes / 4).\n",
            commas(r.claude_prompts as u64),
            commas(r.codex_prompts as u64),
            commas(r.memory_tokens_in_window)
        ));
    }
    o.push_str("\n4. Next steps\n");
    for l in next_steps(r) {
        o.push_str(&format!("   {l}\n"));
    }
    if r.skipped_old > 0 || r.unreadable > 0 {
        o.push_str(&format!("\n({} older files skipped, {} unreadable)\n", r.skipped_old, r.unreadable));
    }
    o.push_str(&format!("\nScanned in {secs:.1} s. Nothing was written or uploaded.\n"));
    o
}

fn f(x: Option<f64>) -> String {
    x.map_or("null".to_string(), |v| format!("{v:.4}"))
}

pub fn render_json(r: &Report, secs: f64) -> String {
    let groups: Vec<String> = r
        .groups
        .iter()
        .map(|g| {
            let ex: Vec<String> = g.examples.iter().map(|e| format!("\"{}\"", escape_json(e))).collect();
            format!("{{\"title\":\"{}\",\"count\":{},\"examples\":[{}]}}", escape_json(&g.title), g.count, ex.join(","))
        })
        .collect();
    let pairs = |p: Pairs| format!("{{\"replies\":{},\"repeated\":{},\"rate\":{}}}", p.n, p.repeated, f(p.rate()));
    let mem: Vec<String> =
        r.memory.iter().map(|(n, t)| format!("{{\"file\":\"{}\",\"tokens_per_prompt\":{t}}}", escape_json(n))).collect();
    let next: Vec<String> = next_steps(r).iter().map(|l| format!("\"{}\"", escape_json(l))).collect();
    format!(
        "{{\"days\":{},\"files\":{{\"scanned\":{},\"claude_code\":{},\"codex\":{},\"skipped_old\":{},\"unreadable\":{}}},\
\"prompts\":{},\"commands\":{},\
\"risky\":{{\"flagged\":{},\"groups\":[{}]}},\
\"corrections\":{{\"count\":{},\"after_correction\":{},\"after_other\":{},\"ratio\":{}}},\
\"memory\":{{\"files\":[{}],\"tokens_in_window\":{}}},\
\"next\":[{}],\"share\":\"{}\",\"elapsed_ms\":{}}}",
        r.days,
        r.files,
        r.claude_files,
        r.codex_files,
        r.skipped_old,
        r.unreadable,
        r.prompts,
        r.commands,
        r.flagged,
        groups.join(","),
        r.corrections,
        pairs(r.after_correction),
        pairs(r.after_other),
        f(r.ratio()),
        mem.join(","),
        r.memory_tokens_in_window,
        next.join(","),
        escape_json(&share_text(r)),
        (secs * 1000.0).round() as u64
    )
}

pub fn run(argv: &[String]) -> Result<(), String> {
    let (mut days, mut json, mut share) = (30u64, false, false);
    let mut it = argv.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--json" => json = true,
            "--share" => share = true,
            "--days" => {
                days = it
                    .next()
                    .and_then(|v| v.parse().ok())
                    .filter(|d| *d > 0)
                    .ok_or("scan: --days needs a whole number of days, 1 or more")?
            }
            "--help" | "-h" => {
                println!("{SCAN_HELP}");
                return Ok(());
            }
            other => return Err(format!("scan: unknown argument {other}\n\n{SCAN_HELP}")),
        }
    }
    let started = std::time::Instant::now();
    let since = now_secs().saturating_sub(days.saturating_mul(86_400));
    let mut r = scan(&roots(), days, since);
    add_memory_cost(&mut r);
    r.starter = starter::banked_in_default();
    let secs = started.elapsed().as_secs_f64();
    if json {
        println!("{}", render_json(&r, secs));
    } else if share {
        println!("{}", share_text(&r));
    } else {
        print!("{}", render_text(&r, secs));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redaction_hides_tokens_and_keeps_commands() {
        let s = redact_snippet("curl -H 'Authorization: Bearer abcdef0123456789abcdef' https://x.test");
        assert!(!s.contains("abcdef0123456789abcdef"), "{s}");
        let s = redact_snippet("API_KEY=abc deploy.sh");
        assert_eq!(s, "API_KEY=*** deploy.sh");
        let s = redact_snippet("export GITHUB_TOKEN=ghp_abcdefghijklmnopqrstuvwxyz0123456789");
        assert!(s.contains("GITHUB_TOKEN=***") && !s.contains("ghp_"), "{s}");
        let s = redact_snippet("docker login -p sk-abcdefghijklmnopqrstuv");
        assert!(!s.contains("sk-abc"), "{s}");
        let s = redact_snippet("git checkout 3f2a9c1d4b5e6f708192a3b4c5d6e7f801234567");
        assert_eq!(s, "git checkout ***");
        let s = redact_snippet("echo QUtJQTEyMzQ1Njc4OTBhYmNkZWZnaGlqa2xt");
        assert_eq!(s, "echo ***");
        assert_eq!(redact_snippet("rm -rf ./target/debug/build-output"), "rm -rf ./target/debug/build-output");
        assert_eq!(redact_snippet("cargo build --release --locked"), "cargo build --release --locked");
    }

    #[test]
    fn snippet_is_at_most_60_chars() {
        let s = snippet(&format!("git push --force {}", "origin/very-long-branch-name-".repeat(5)));
        assert!(s.chars().count() <= SNIPPET, "{s}");
        assert!(s.starts_with("git push --force"));
    }

    #[test]
    fn share_fits_280_even_with_huge_numbers() {
        let r = Report {
            days: 3650,
            commands: u32::MAX,
            flagged: u32::MAX,
            corrections: u32::MAX,
            after_correction: Pairs { n: u32::MAX, repeated: u32::MAX },
            after_other: Pairs { n: u32::MAX, repeated: u32::MAX },
            ..Default::default()
        };
        let s = share_text(&r);
        assert!(s.chars().count() <= 280, "{} {s}", s.chars().count());
        assert!(s.contains(REPO));
    }

    #[test]
    fn ratio_needs_twenty_each() {
        let mut r = Report {
            after_correction: Pairs { n: 19, repeated: 10 },
            after_other: Pairs { n: 100, repeated: 10 },
            ..Default::default()
        };
        assert!(r.ratio().is_none());
        r.after_correction = Pairs { n: 20, repeated: 10 };
        assert!((r.ratio().unwrap() - 5.0).abs() < 1e-9);
    }
}
