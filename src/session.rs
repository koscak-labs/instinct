//! Per-session memory for the hooks: `<store>.sessions`, append-only, one tab-separated line per event:
//! `unix_ts  session_id  D|R  lesson_id`. `D` = a lesson was delivered in that session, `R` = the settle
//! reminder was shown. Counts and ids only, never text. Lines older than 35 days are pruned on write.
//! Every function is best effort: a missing, unwritable or garbled file reads as "nothing recorded".
use super::*;

/// 35 days, so `instinct eval --since 30d` can see which lessons were delivered.
const KEEP_SECS: u64 = 35 * 86_400;

/// Every delivery on record: (unix_ts, session_id, lesson_id), oldest first. Read only.
pub fn deliveries(store: &Path) -> Vec<(u64, String, String)> {
    let text = std::fs::read_to_string(file(store)).unwrap_or_default();
    text.lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            (f.len() == 4 && f[2] == "D").then(|| Some((f[0].parse().ok()?, f[1].to_owned(), f[3].to_owned())))?
        })
        .collect()
}

fn file(store: &Path) -> PathBuf {
    let mut p = store.as_os_str().to_owned();
    p.push(".sessions");
    PathBuf::from(p)
}

/// Tabs and newlines would break the line format; an empty id means "no session memory".
pub fn clean(id: &str) -> Option<String> {
    let id: String = id.chars().filter(|c| !c.is_control()).collect();
    let id = id.trim();
    (!id.is_empty() && id.len() <= 200).then(|| id.to_owned())
}

#[derive(Debug, Default, PartialEq)]
pub struct Seen {
    /// Delivered lesson ids with the first delivery time, in delivery order, without repeats.
    pub delivered: Vec<(String, u64)>,
    pub reminded: bool,
}

pub fn seen(store: &Path, sid: &str) -> Seen {
    let mut out = Seen::default();
    let text = std::fs::read_to_string(file(store)).unwrap_or_default();
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() != 4 || f[1] != sid {
            continue;
        }
        match f[2] {
            "D" if !out.delivered.iter().any(|(i, _)| i == f[3]) => {
                out.delivered.push((f[3].to_owned(), f[0].parse().unwrap_or(0)))
            }
            "R" => out.reminded = true,
            _ => {}
        }
    }
    out
}

pub fn delivered_ids(store: &Path, sid: &str) -> Vec<String> {
    seen(store, sid).delivered.into_iter().map(|(i, _)| i).collect()
}

fn append(store: &Path, sid: &str, kind: &str, ids: &[String]) {
    let path = file(store);
    let now = now_secs();
    prune(&path, now);
    let mut body = String::new();
    for id in ids {
        body.push_str(&format!("{now}\t{sid}\t{kind}\t{id}\n"));
    }
    #[cfg(unix)]
    let opened = {
        use std::os::unix::fs::OpenOptionsExt;
        std::fs::OpenOptions::new().create(true).append(true).mode(0o600).open(&path)
    };
    #[cfg(not(unix))]
    let opened = std::fs::OpenOptions::new().create(true).append(true).open(&path);
    if let Ok(mut f) = opened {
        let _ = f.write_all(body.as_bytes());
    }
}

pub fn record_delivered(store: &Path, sid: &str, ids: &[String]) {
    if !ids.is_empty() {
        append(store, sid, "D", ids);
    }
}

pub fn record_reminded(store: &Path, sid: &str) {
    append(store, sid, "R", &["-".to_owned()]);
}

/// Rewrites the file without lines older than 35 days, only when there is something to drop.
fn prune(path: &Path, now: u64) {
    let Ok(text) = std::fs::read_to_string(path) else { return };
    let live = |l: &str| {
        l.split('\t')
            .next()
            .and_then(|t| t.parse::<u64>().ok())
            .is_some_and(|t| now.saturating_sub(t) < KEEP_SECS)
    };
    if text.lines().all(live) {
        return;
    }
    let kept: String = text.lines().filter(|l| live(l)).map(|l| format!("{l}\n")).collect();
    let tmp = path.with_extension("sessions.tmp");
    if std::fs::write(&tmp, kept).is_ok() {
        let _ = std::fs::rename(&tmp, path);
    }
}

/// Ids among `delivered` that have no hit or miss line in the journal at or after their delivery time.
pub fn unsettled(store: &Path, delivered: &[(String, u64)]) -> Vec<String> {
    let journal = journal::read(&store.to_path_buf()).unwrap_or_default();
    let marks: Vec<(String, u64)> = journal
        .lines()
        .filter(|l| l.contains("\"hit\"") || l.contains("\"miss\""))
        .filter_map(|l| parse_json(l).ok())
        .filter(|v| matches!(v.get("kind").and_then(Json::as_str), Some("hit" | "miss")))
        .filter_map(|v| {
            Some((
                v.get("id")?.as_str()?.to_owned(),
                v.get("ts").and_then(Json::as_f64).unwrap_or(0.0) as u64,
            ))
        })
        .collect();
    delivered
        .iter()
        .filter(|(id, ts)| !marks.iter().any(|(m, t)| m == id && *t >= *ts))
        .map(|(id, _)| id.clone())
        .collect()
}

pub enum Format {
    /// Claude Code: `hookSpecificOutput.additionalContext` on Stop.
    Claude,
    /// Codex: `{"decision":"block","reason":...}` (Stop continues once with the reason as a prompt).
    Codex,
    Text,
}

pub fn reminder(ids: &[String]) -> String {
    let shown: Vec<&str> = ids.iter().take(3).map(String::as_str).collect();
    if let [one] = shown[..] {
        format!(
            "You used lesson {one} this session. If it helped, run `instinct hit {one} --note '…'`; if it misled you, `instinct miss {one} --note '…'`."
        )
    } else {
        format!(
            "You used lessons {} this session. For each one, if it helped, run `instinct hit ID --note '…'`; if it misled you, `instinct miss ID --note '…'`.",
            shown.join(", ")
        )
    }
}

pub fn render(text: &str, format: &Format) -> String {
    match format {
        Format::Claude => format!(
            "{{\"hookSpecificOutput\":{{\"hookEventName\":\"Stop\",\"additionalContext\":\"{}\"}}}}",
            escape_json(text)
        ),
        Format::Codex => format!("{{\"decision\":\"block\",\"reason\":\"{}\"}}", escape_json(text)),
        Format::Text => text.to_owned(),
    }
}

/// `instinct settle`: the Stop hook. Never returns an error, never exits non-zero, silent unless a lesson
/// delivered in this session still has no hit or miss. Reminds at most once per session.
pub fn settle(a: &Args) {
    let mut input = String::new();
    if std::io::stdin().take(1 << 20).read_to_string(&mut input).is_err() {
        return;
    }
    let Ok(store) = store_path(a) else { return };
    let Ok(event) = parse_json(&input) else { return };
    if matches!(event.get("stop_hook_active"), Some(Json::Bool(true))) {
        return;
    }
    let Some(sid) = event.get("session_id").and_then(Json::as_str).and_then(clean) else { return };
    let state = seen(&store, &sid);
    if state.reminded || state.delivered.is_empty() {
        return;
    }
    let owed = unsettled(&store, &state.delivered);
    if owed.is_empty() {
        return;
    }
    let format = match a.opt("format") {
        Some("codex") => Format::Codex,
        Some("text") => Format::Text,
        _ => Format::Claude,
    };
    record_reminded(&store, &sid);
    println!("{}", render(&reminder(&owed), &format));
}
