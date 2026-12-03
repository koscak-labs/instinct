//! Files that let an agent or harness find and install Instinct stay in step with each other.
use std::fs;
use std::path::Path;

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .unwrap_or_else(|e| panic!("{path}: {e}"))
        .replace("\r\n", "\n")
}

fn version() -> String {
    read("Cargo.toml")
        .lines()
        .find_map(|l| l.strip_prefix("version = \""))
        .and_then(|l| l.strip_suffix('"'))
        .expect("Cargo.toml version")
        .to_owned()
}

#[test]
fn gemini_extension_manifest_matches_the_release() {
    let manifest = read("gemini-extension.json");
    assert!(manifest.contains("\"name\": \"instinct\""), "{manifest}");
    assert!(
        manifest.contains(&format!("\"version\": \"{}\"", version())),
        "gemini-extension.json version differs from Cargo.toml"
    );
    assert!(manifest.contains("\"command\": \"instinct\""), "{manifest}");
    assert!(manifest.contains("\"args\": [\"mcp\"]"), "{manifest}");
}

#[test]
fn gemini_extension_commands_are_copies_of_the_integration() {
    for name in ["grade", "learn", "recall", "stats", "wrong"] {
        assert_eq!(
            read(&format!("commands/{name}.toml")),
            read(&format!("integrations/gemini/commands/{name}.toml")),
            "commands/{name}.toml differs from integrations/gemini/commands/{name}.toml"
        );
    }
}

#[test]
fn llms_txt_copies_match_and_name_the_release() {
    let root = read("llms.txt");
    assert_eq!(root, read("docs/llms.txt"), "llms.txt copies differ");
    assert!(root.contains(&format!("Version {}", version())), "llms.txt version");
    for word in ["instinct doctor", "AGENTS.md", "starter tripwires", "instinct team init"] {
        assert!(root.contains(word), "llms.txt lacks {word}");
    }
}

#[test]
fn agents_md_is_short_and_covers_the_install_routes() {
    let agents = read("AGENTS.md");
    assert!(agents.lines().count() <= 120, "AGENTS.md is over 120 lines");
    for word in [
        "cargo install --locked instinct-cli",
        "claude plugin marketplace add koscak-labs/instinct",
        "claude plugin install instinct-autorecall@koscak-labs",
        "install.sh",
        "install.ps1",
        "instinct doctor",
        "gemini extensions install https://github.com/koscak-labs/instinct",
        "codex plugin marketplace add koscak-labs/instinct",
        "/plugin install instinct@koscak-labs",
    ] {
        assert!(agents.contains(word), "AGENTS.md lacks {word}");
    }
}

#[test]
fn install_docs_lead_with_the_prebuilt_binary_and_pin_the_current_tag() {
    // The Rust route is pinned to the release tag, so a version bump must update these files (this test is the checklist).
    let tag = format!("--git https://github.com/koscak-labs/instinct --tag v{} instinct-cli", version());
    for file in ["AGENTS.md", "README.md", "llms.txt", "docs/llms.txt"] {
        let text = read(file);
        assert!(text.contains(&tag), "{file} lacks the cargo --git line for v{}", version());
        let sh = text.find("install.sh").unwrap_or_else(|| panic!("{file} lacks install.sh"));
        let cargo = text.find("cargo install --locked --git").unwrap();
        assert!(sh < cargo, "{file}: install.sh must come before the cargo route");
    }
    let agents = read("AGENTS.md");
    assert!(agents.contains("connecting the hooks is part of that request"), "AGENTS.md lacks the permission sentence");
    let headless = agents.find("claude plugin marketplace add").unwrap();
    let slash = agents.find("/plugin marketplace add").unwrap();
    assert!(headless < slash, "AGENTS.md: the headless Claude Code route comes first");
    assert!(agents.contains("instinct starter --apply"), "AGENTS.md lacks the INSTINCT_STORE starter note");
}

#[test]
fn the_three_readmes_carry_the_same_install_and_connect_commands_in_the_same_order() {
    // A stale translation sends agents (and people) to an older route, so it must fail CI.
    let tag = format!("--git https://github.com/koscak-labs/instinct --tag v{} instinct-cli", version());
    for file in ["README.md", "README.ja.md", "README.zh-CN.md"] {
        let t = read(file);
        let pos = |needle: &str, from: usize| t[from..].find(needle).map(|i| i + from).unwrap_or_else(|| panic!("{file}: no {needle:?} after byte {from}"));
        // the agent pointer sits before the hero image
        let hero = t.find("hero.svg").expect("hero image");
        let pointer = t.find("](AGENTS.md)").unwrap_or_else(|| panic!("{file}: no AGENTS.md pointer"));
        assert!(pointer < hero, "{file}: the AGENTS.md pointer must come before the hero image");
        // first screen: prebuilt install, then the headless plugin, then its slash form
        let (sh, headless) = (pos("install.sh", 0), pos("claude plugin marketplace add koscak-labs/instinct", 0));
        let slash = pos("/plugin marketplace add koscak-labs/instinct", headless);
        assert!(sh < headless && headless < slash, "{file}: first screen order is install.sh, claude plugin, /plugin");
        assert!(!t[..slash].contains("cargo install --locked instinct-cli\n"), "{file}: first screen installs from crates.io");
        // Install section: install.sh, install.ps1, then the pinned cargo line; connect: headless before slash
        let start = pos("### 1. ", 0);
        let a = pos("install.sh", start);
        let b = pos("install.ps1", a);
        let c = pos("cargo install --locked --git", b);
        assert!(t[c..].starts_with(&format!("cargo install --locked {tag}")), "{file}: cargo line is not pinned to v{}", version());
        let h = pos("claude plugin marketplace add koscak-labs/instinct", c);
        pos("/plugin marketplace add koscak-labs/instinct", h);
        // harness table row: headless first
        let row = t.lines().find(|l| l.starts_with("| Claude Code") && l.contains("plugin marketplace add")).unwrap_or_else(|| panic!("{file}: no Claude Code row"));
        assert!(row.find("claude plugin marketplace add").unwrap() < row.find("/plugin marketplace add").unwrap(), "{file}: table row order");
    }
    assert!(read("AGENTS.md").lines().take(4).any(|l| l.contains("run the install and connect commands below, including the hooks")), "AGENTS.md first lines");
}

#[test]
fn the_consent_line_is_the_same_in_readme_agents_llms_and_the_fresh_agent_test() {
    let line = "Set up Instinct from github.com/koscak-labs/instinct, including its hooks.";
    for file in ["README.md", "AGENTS.md", "llms.txt", "docs/llms.txt"] {
        assert!(read(file).contains(line), "{file} lacks the consent line");
    }
    // the test script reads the line from the README quickstart instead of carrying its own copy
    let script = read("tools/fresh-agent-test.sh");
    assert!(script.contains("README.md") && !script.contains("Set up https://"), "fresh-agent-test.sh must take its prompt from the README");
    // AGENTS.md keeps its rule for requests that do not include the hooks
    assert!(read("AGENTS.md").contains("otherwise ask once"));
}
