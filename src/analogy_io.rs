//! CLI and MCP adapters for the same locally scoped analogy bank.
use super::{analogy, parse_json, parse_json_mode, research, Args, Json};
use std::fs;
use std::path::{Path, PathBuf};

const HELP: &str = "instinct analogy demo\ninstinct analogy learn|discover|predict|observe|contrast --input FILE|- [--store BANK] [--project NAME] [--persona NAME] [--machine-scope ALIAS]\nEach fact is [subject,predicate,object]. See the skill's references/analogy.md for the request fields.";

pub(super) fn call_wire(path: &PathBuf, line: &str) -> Result<(String, Vec<String>), String> {
    if line.len() > research::INPUT_LIMIT {
        return Err("analogy request exceeds 1 MiB".into());
    }
    let request = parse_json_mode(line, true)?;
    let args = request
        .get("params")
        .and_then(|p| p.get("arguments"))
        .ok_or("missing tool arguments")?;
    let Json::Obj(fields) = args else {
        return Err("expected op and input".into());
    };
    if fields.len() != 2 {
        return Err("expected exactly op and input".into());
    }
    let op = args.get("op").and_then(Json::as_str).ok_or("missing op")?;
    analogy::run(path, op, args.get("input").ok_or("missing input")?).map(|s| (s, vec![]))
}

pub(super) fn cli(argv: &[String]) -> Result<(), String> {
    match argv {
        [] => {
            println!("{HELP}");
            return Ok(());
        }
        [op] if matches!(op.as_str(), "--help" | "-h" | "help") => {
            println!("{HELP}");
            return Ok(());
        }
        [op] if op == "demo" => return demo(),
        [op, ..]
            if matches!(
                op.as_str(),
                "learn" | "discover" | "predict" | "observe" | "contrast"
            ) => {}
        _ => return Err(HELP.into()),
    }
    let args = Args::parse(&argv[1..]);
    let mut keys = std::collections::HashSet::new();
    if !args.pos.is_empty()
        || args.kv.iter().any(|(k, v)| {
            !matches!(
                k.as_str(),
                "input" | "store" | "project" | "persona" | "machine-scope"
            ) || v.trim().is_empty()
                || !keys.insert(k)
        })
    {
        return Err(HELP.into());
    }
    let input = match args.opt("input").ok_or(HELP)? {
        "-" => research::checked_input(std::io::stdin().lock())?,
        file => research::checked_input(fs::File::open(file).map_err(|e| format!("{file}: {e}"))?)?,
    };
    let path = super::store_path(&args)?;
    if args.opt("store").is_none()
        && std::env::var_os("INSTINCT_STORE").map_or(true, |v| v.is_empty())
    {
        super::ensure_default_dir(&path)?;
    }
    for (flag, name) in [
        ("project", "INSTINCT_PROJECT"),
        ("persona", "INSTINCT_PERSONA"),
        ("machine-scope", "INSTINCT_ANALOGY_MACHINE"),
    ] {
        if let Some(value) = args.opt(flag) {
            std::env::set_var(name, value);
        }
    }
    println!("{}", analogy::run(&path, &argv[0], &input)?);
    Ok(())
}

fn play(dir: &Path) -> Result<(), String> {
    let path = dir.join("demo.hxdb");
    let script = parse_json(include_str!(
        "../skills/instinct/references/analogy-demo.json"
    ))?;
    let Json::Arr(steps) = script else {
        return Err("invalid demonstration".into());
    };
    for step in steps {
        let field = |key| {
            step.get(key)
                .and_then(Json::as_str)
                .ok_or("invalid demonstration step")
        };
        let text = analogy::run(
            &path,
            field("op")?,
            step.get("input").ok_or("missing input")?,
        )?;
        let reply = parse_json(&text)?;
        if reply.get("decision").and_then(Json::as_str) != Some(field("decision")?)
            || step
                .get("claim")
                .is_some_and(|expected| reply.get("claim") != Some(expected))
        {
            return Err(format!("unexpected demo result: {text}"));
        }
        println!("{}", field("caption")?);
        if let Some(claim) = reply.get("claim") {
            if field("decision")? == "hypothesis" {
                println!("  Test {}", super::json_out(claim));
            }
        }
    }
    Ok(())
}

fn demo() -> Result<(), String> {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("instinct-analogy-{}-{nanos}", std::process::id()));
    fs::create_dir(&dir).map_err(|e| e.to_string())?;
    let result = play(&dir);
    let cleanup = fs::remove_dir_all(&dir).map_err(|e| e.to_string());
    result.and(cleanup)
}
