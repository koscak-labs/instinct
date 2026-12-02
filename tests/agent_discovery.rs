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
