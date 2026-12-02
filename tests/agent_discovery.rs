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
