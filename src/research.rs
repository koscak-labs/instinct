//! A recalled tactic proposes a check. Only the built-in checker can license a search cut.
use super::{
    bank_discovery, eligibility, json_out, load, op_bank, parse_json_mode, Args, BankIn, Json,
};
use std::io::Read;

pub(super) const INPUT_LIMIT: usize = 1 << 20;
const HELP: &str = "instinct research example --kind ramsey-core|room-swap\ninstinct research check --kind ramsey-core|room-swap --input FILE|-\ninstinct research learn|status --kind ramsey-core|room-swap [--store BANK] [--project P]";

pub(super) struct Verdict {
    pub(super) decision: &'static str,
    reason: String,
}

impl Verdict {
    fn new(decision: &'static str, reason: &str) -> Self {
        Self {
            decision,
            reason: reason.to_owned(),
        }
    }
    pub(super) fn prune(reason: &str) -> Self {
        Self::new("prune", reason)
    }
    pub(super) fn equivalent(reason: &str) -> Self {
        Self::new("keep_representative", reason)
    }
    pub(super) fn explore(reason: &str) -> Self {
        Self::new("explore", reason)
    }
}

struct Method {
    title: &'static str,
    cue: &'static str,
    finding: &'static str,
    action: &'static str,
    boundary: &'static str,
    source: &'static str,
    revision: &'static str,
    check: fn(&Json) -> Result<Verdict, String>,
}

pub(super) fn example(kind: &str) -> Result<&'static str, String> {
    match kind {
        "room-swap" => Ok(include_str!("../bench/research/rooms/equivalent.json")),
        "ramsey-core" => Ok(include_str!("../bench/research/ramsey/core34.json")),
        _ => Err("unknown research kind; choose ramsey-core or room-swap".into()),
    }
}

fn method(kind: &str) -> Result<Method, String> {
    match kind {
        "ramsey-core" => Ok(Method {
            title: "Check the fixed Exoo core before extending it",
            cue: "Can we extend this red-blue Ramsey coloring to 37 vertices? Which fixed core should we try next?",
            finding: "The pinned search ruled out a 37-vertex extension retaining 34 original induced vertices of this Exoo coloring under the specified forbidden graphs.",
            action: "Pass the labeled fixed core and the problem specification to instinct_research_check (ramsey-core). Cut this branch only if the decision is prune.",
            boundary: "Keep searching when fewer than 34 original vertices are fixed, the induced colors change, or the proof covers a different problem.",
            source: "https://github.com/koscak-labs/instinct/pull/19/commits/58aa12e5a8d2007f70b516e3ae89b6e6f3bf31ba",
            revision: "exoo-core/v1",
            check: super::ramsey_scope::check,
        }),
        "room-swap" => Ok(Method {
            title: "Test a room swap before searching duplicate schedules",
            cue: "Can two rooms be interchanged in this timetable? Can we cut duplicate assignments without losing the cheapest schedule?",
            finding: "If swapping two room labels preserves feasibility and cost, each orbit of complete schedules has an optimal-cost representative for that orbit.",
            action: "Send the complete rooms/v1 model to instinct_research_check (room-swap). On keep_representative, retain the lexicographically smaller complete assignment in each swap orbit, including every fixed point.",
            boundary: "A lock, difference in eligibility, or room cost may break the swap. Include every real constraint. A different scheduling model needs its own check.",
            source: "bench/research/rooms/",
            revision: "room-swap/v1",
            check: super::room_symmetry::check,
        }),
        _ => Err("unknown research kind; choose ramsey-core or room-swap".into()),
    }
}

impl Method {
    fn lesson(&self, project: &str) -> BankIn {
        BankIn {
            title: self.title.into(),
            when: self.cue.into(),
            found: self.finding.into(),
            how: self.action.into(),
            evidence: self.source.into(),
            reconsider: self.boundary.into(),
            tags: self.revision.into(),
            project: project.into(),
            persona: String::new(),
            applicability_harness: String::new(),
            applicability_version: String::new(),
            applicability_machine: None,
        }
    }
}

fn string(s: &str) -> Json {
    Json::Str(s.to_owned())
}

fn evaluate(kind: &str, input: &Json) -> Result<String, String> {
    let m = method(kind)?;
    let v = (m.check)(input)?;
    Ok(json_out(&Json::Obj(vec![
        ("schema".into(), string("instinct.research-decision/v1")),
        ("kind".into(), string(kind)),
        ("checker".into(), string(m.revision)),
        ("decision".into(), string(v.decision)),
        ("reason".into(), string(&v.reason)),
        ("source".into(), string(m.source)),
    ])))
}

fn mcp_check(args: Option<&Json>) -> Result<String, String> {
    let Some(args @ Json::Obj(fields)) = args else {
        return Err("expected kind and input".into());
    };
    if fields.len() != 2 {
        return Err("expected only kind and input".into());
    }
    evaluate(
        args.get("kind")
            .and_then(Json::as_str)
            .ok_or("missing kind")?,
        args.get("input").ok_or("missing input")?,
    )
}

pub(super) fn check_wire(line: &str) -> Result<(String, Vec<String>), String> {
    // The limit here includes the MCP envelope. No filesystem access is exposed by this tool.
    if line.len() > INPUT_LIMIT {
        return Err("request exceeds 1 MiB".into());
    }
    let msg = parse_json_mode(line, true)?;
    mcp_check(msg.get("params").and_then(|p| p.get("arguments"))).map(|s| (s, vec![]))
}

pub(super) fn checked_input(reader: impl Read) -> Result<Json, String> {
    let mut input = String::new();
    reader
        .take(INPUT_LIMIT as u64 + 1)
        .read_to_string(&mut input)
        .map_err(|e| e.to_string())?;
    if input.len() > INPUT_LIMIT {
        return Err("request exceeds 1 MiB".into());
    }
    parse_json_mode(&input, true)
}

pub(super) fn cli(argv: &[String]) -> Result<(), String> {
    if argv.is_empty() || matches!(argv[0].as_str(), "--help" | "-h" | "help") {
        println!("{HELP}");
        return Ok(());
    }
    let a = Args::parse(&argv[1..]);
    let operation = argv[0].as_str();
    let allowed: &[&str] = match operation {
        "example" => &["kind"],
        "check" => &["kind", "input"],
        "learn" | "status" => &["kind", "store", "project"],
        _ => return Err(HELP.into()),
    };
    let mut seen = std::collections::HashSet::new();
    if !a.pos.is_empty()
        || a.kv
            .iter()
            .any(|(k, v)| !allowed.contains(&k.as_str()) || v.is_empty() || !seen.insert(k))
    {
        return Err(HELP.into());
    }
    let kind = a.opt("kind").ok_or(HELP)?;
    if operation == "example" {
        print!("{}", example(kind)?);
        return Ok(());
    }
    let m = method(kind)?;
    if operation == "check" {
        let data = match a.opt("input").ok_or(HELP)? {
            "-" => checked_input(std::io::stdin().lock())?,
            file => checked_input(std::fs::File::open(file).map_err(|e| format!("{file}: {e}"))?)?,
        };
        println!("{}", evaluate(kind, &data)?);
        return Ok(());
    }

    let path = super::store_path(&a)?;
    let project = a.opt("project").unwrap_or("");
    let installed = if operation == "learn" {
        if a.opt("store").is_none()
            && std::env::var_os("INSTINCT_STORE").map_or(true, |v| v.is_empty())
        {
            super::ensure_default_dir(&path)?;
        }
        Some(op_bank(&path, m.lesson(project))?)
    } else {
        None
    };
    let expected = bank_discovery(m.lesson(project), &eligibility::env_scope())?;
    let entries = load(&path)?;
    let entry = entries.iter().find(|d| d.id == expected.id);
    // Historical bank IDs cover only the title, finding and scope. Check the actual
    // method before attributing a previous writer's observations to this revision.
    if let Some(d) = entry {
        if d.title != expected.title
            || d.when != expected.when
            || d.found != expected.found
            || d.how != expected.how
            || d.evidence != expected.evidence
            || d.reconsider != expected.reconsider
            || d.tags != expected.tags
            || super::scope_identity(&d.meta) != super::scope_identity(&expected.meta)
        {
            return Err(format!("banked lesson {} has different content; select a separate project or bank for this research method", d.id));
        }
    }
    if let Some(message) = installed {
        println!("{message}");
    } else {
        let (hits, misses) = entry.map_or((0, 0), |d| (d.hits, d.misses));
        println!(
            "{}",
            json_out(&Json::Obj(vec![
                ("kind".into(), string(kind)),
                ("lesson_id".into(), string(&expected.id)),
                ("banked".into(), Json::Bool(entry.is_some())),
                ("hits".into(), Json::Num(hits.into())),
                ("misses".into(), Json::Num(misses.into())),
                ("checker".into(), string(m.revision)),
            ]))
        );
    }
    Ok(())
}
