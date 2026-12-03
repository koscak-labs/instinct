//! Agents find features through `--help`, so every flag a subcommand accepts must appear in that subcommand's help.
//! The accepted flags are read from the argument parsers' own source (`.opt("x")`, `.flag("x")` and `"--x" =>` arms),
//! so a new flag that is not documented in the usage text fails here.
use std::collections::BTreeSet;
use std::process::Command;

const SRC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/");

/// (subcommands whose help is read together, source files whose parsers define their flags)
const COMMANDS: &[(&[&str], &[&str])] = &[
    (&["doctor"], &["doctor.rs", "waits.rs", "leftovers.rs"]),
    (&["codex-trust"], &["codex_trust.rs"]),
    (&["speed"], &["speed.rs", "speed_import.rs"]),
    (&["scan"], &["scan.rs"]),
    (&["mine"], &["mine.rs"]),
    (&["starter"], &["starter.rs"]),
    (&["eval"], &["eval.rs"]),
    (&["outcomes"], &["outcomes.rs"]),
    (&["serve"], &["serve.rs", "serve_http.rs"]),
    (&["audit", "import"], &["audit.rs"]),
    (&["connect"], &["connect.rs"]),
];

/// Flags that are internal switches of the parser rather than options a user passes.
const IGNORED: &[&str] = &["help"];

fn flags_in(file: &str) -> BTreeSet<String> {
    let text = std::fs::read_to_string(format!("{SRC}{file}")).unwrap_or_default();
    let mut out = BTreeSet::new();
    for (pat, close) in [(".opt(\"", '"'), (".flag(\"", '"')] {
        let mut rest = text.as_str();
        while let Some(i) = rest.find(pat) {
            rest = &rest[i + pat.len()..];
            if let Some(j) = rest.find(close) {
                out.insert(rest[..j].to_string());
            }
        }
    }
    for line in text.lines() {
        let t = line.trim_start();
        if !t.starts_with("\"--") {
            continue;
        }
        // `"--a" | "--b" =>` : only the arm's own patterns, before the `=>`.
        let Some(arrow) = t.find("=>") else { continue };
        for part in t[..arrow].split('|') {
            let p = part.trim().trim_matches('"');
            if let Some(name) = p.strip_prefix("--") {
                if !name.is_empty() && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
                    out.insert(name.to_string());
                }
            }
        }
    }
    out.retain(|f| !IGNORED.contains(&f.as_str()));
    out
}

fn help(cmd: &str) -> String {
    let o = Command::new(env!("CARGO_BIN_EXE_instinct")).args([cmd, "--help"]).output().unwrap();
    assert!(o.status.success(), "`instinct {cmd} --help` must succeed: {}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr)
}

#[test]
fn every_accepted_flag_is_in_the_subcommands_help() {
    let mut missing = Vec::new();
    for (cmd, files) in COMMANDS {
        // A command whose source is not in this tree yet (an open PR) is covered as soon as it lands.
        if !files.iter().any(|f| std::path::Path::new(&format!("{SRC}{f}")).exists()) {
            continue;
        }
        let h = cmd.iter().map(|c| help(c)).collect::<Vec<_>>().join("\n");
        for f in files.iter().flat_map(|f| flags_in(f)) {
            if !h.contains(&format!("--{f}")) {
                missing.push(format!("instinct {} --help does not mention --{f}", cmd.join("/")));
            }
        }
    }
    assert!(missing.is_empty(), "undocumented flags:\n{}", missing.join("\n"));
}

#[test]
fn the_flag_reader_finds_the_flags_it_is_meant_to() {
    let d = flags_in("doctor.rs");
    assert!(d.contains("json") && d.contains("store"), "{d:?}");
    assert!(flags_in("waits.rs").contains("min-age"));
    assert!(flags_in("serve.rs").contains("port"));
}

#[test]
fn help_for_one_command_is_not_the_whole_manual() {
    let h = help("doctor");
    assert!(h.contains("doctor") && !h.contains("instinct bank"), "{h}");
}
