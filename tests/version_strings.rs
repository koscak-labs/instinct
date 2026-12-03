//! Every place a release touches carries the Cargo.toml version, and tools/bump-version.sh moves all of them.
//! If you add a file that names the version, add it here and to tools/bump-version.sh.
use std::fs;
use std::path::{Path, PathBuf};

const JSON_FILES: &[&str] = &[
    ".claude-plugin/plugin.json",
    "plugins/instinct-autorecall/.claude-plugin/plugin.json",
    "server.json",
    "gemini-extension.json",
];
const TAG_FILES: &[&str] = &["AGENTS.md", "README.md", "README.ja.md", "README.zh-CN.md", "llms.txt", "docs/llms.txt"];
const COPIED: &[&str] = &[
    "Cargo.toml",
    "Cargo.lock",
    ".claude-plugin/plugin.json",
    "plugins/instinct-autorecall/.claude-plugin/plugin.json",
    "server.json",
    "gemini-extension.json",
    "skills/instinct/SKILL.md",
    ".github/ISSUE_TEMPLATE/bug-report.yml",
    "AGENTS.md",
    "README.md",
    "README.ja.md",
    "README.zh-CN.md",
    "llms.txt",
    "docs/llms.txt",
    "CHANGELOG.md",
    "RELEASE.md",
    "changelog.d/README.md",
];

fn read(root: &Path, path: &str) -> String {
    fs::read_to_string(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}")).replace("\r\n", "\n")
}

fn cargo_version(root: &Path) -> String {
    read(root, "Cargo.toml")
        .lines()
        .find_map(|l| l.strip_prefix("version = \"").and_then(|l| l.strip_suffix('"')))
        .expect("Cargo.toml version")
        .to_owned()
}

/// One line per place that does not carry `v`. Empty means every place agrees.
fn stale(root: &Path, v: &str) -> Vec<String> {
    let mut out = Vec::new();
    let lock = read(root, "Cargo.lock");
    let lock_version = lock
        .split("[[package]]")
        .find(|b| b.contains("\nname = \"instinct-cli\"\n"))
        .and_then(|b| b.lines().find_map(|l| l.strip_prefix("version = \"").and_then(|l| l.strip_suffix('"'))))
        .map(str::to_owned);
    if lock_version.as_deref() != Some(v) {
        out.push(format!("Cargo.lock: instinct-cli is {lock_version:?}, not {v}"));
    }
    for f in JSON_FILES {
        let text = read(root, f);
        let all: Vec<&str> = text.lines().filter(|l| l.contains("\"version\":")).collect();
        if all.is_empty() || !all.iter().all(|l| l.contains(&format!("\"version\": \"{v}\""))) {
            out.push(format!("{f}: not every \"version\" is {v}"));
        }
    }
    if !read(root, "skills/instinct/SKILL.md").lines().any(|l| l == format!("  version: \"{v}\"")) {
        out.push(format!("skills/instinct/SKILL.md: metadata version is not {v}"));
    }
    if !read(root, ".github/ISSUE_TEMPLATE/bug-report.yml").lines().any(|l| l.trim() == format!("placeholder: instinct {v}")) {
        out.push(format!("bug-report.yml: placeholder is not {v}"));
    }
    for f in ["llms.txt", "docs/llms.txt"] {
        if !read(root, f).contains(&format!("Version {v}")) {
            out.push(format!("{f}: \"Version {v}\" missing"));
        }
    }
    let tag = format!("--tag v{v} instinct-cli");
    for f in TAG_FILES {
        let text = read(root, f);
        if !text.contains(&tag) {
            out.push(format!("{f}: cargo line is not pinned to v{v}"));
        }
        for part in text.split("--tag v").skip(1) {
            let pinned: String = part.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
            if pinned != v {
                out.push(format!("{f}: another tag is pinned: v{pinned}"));
            }
        }
    }
    let changelog = read(root, "CHANGELOG.md");
    if !changelog.lines().any(|l| l.starts_with(&format!("## {v} - "))) {
        out.push(format!("CHANGELOG.md: no \"## {v} - DATE\" heading"));
    }
    if changelog.lines().filter(|l| *l == "## Unreleased").count() != 1 {
        out.push("CHANGELOG.md: expected one \"## Unreleased\" heading".into());
    }
    out
}

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn every_release_location_carries_the_cargo_version() {
    let root = repo();
    let v = cargo_version(&root);
    let problems = stale(&root, &v);
    assert!(problems.is_empty(), "version strings left behind (run tools/bump-version.sh --check):\n{}", problems.join("\n"));
    assert!(read(&root, "RELEASE.md").lines().any(|l| l == format!("## {v}")), "RELEASE.md has no ## {v} section");
}

#[test]
fn the_check_notices_a_version_left_behind() {
    // Copy the files, then undo one place at a time and see that it is caught.
    let dir = scratch("left-behind");
    copy_files(&dir);
    let v = cargo_version(&dir);
    assert!(stale(&dir, &v).is_empty());
    let skill = read(&dir, "skills/instinct/SKILL.md").replace(&format!("version: \"{v}\""), "version: \"0.0.1\"");
    fs::write(dir.join("skills/instinct/SKILL.md"), skill).unwrap();
    assert_eq!(stale(&dir, &v).len(), 1);
    let readme = read(&dir, "README.md").replace(&format!("--tag v{v}"), "--tag v0.0.1");
    fs::write(dir.join("README.md"), readme).unwrap();
    assert!(stale(&dir, &v).iter().any(|p| p.starts_with("README.md")));
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(unix)]
#[test]
fn the_bump_script_moves_every_place_and_only_those() {
    let dir = scratch("bump");
    copy_files(&dir);
    let old = cargo_version(&dir);
    let before_lock = read(&dir, "Cargo.lock");
    let run = |args: &[&str]| {
        std::process::Command::new("sh")
            .arg(repo().join("tools/bump-version.sh"))
            .args(args)
            .arg("--root")
            .arg(&dir)
            .output()
            .unwrap()
    };
    // A malformed fragment stops the bump before anything changes.
    fs::write(dir.join("changelog.d/bad.md"), "- no category line\n").unwrap();
    let refused = run(&["99.98.97"]);
    assert!(!refused.status.success());
    assert_eq!(cargo_version(&dir), old, "a refused bump must change nothing");
    fs::remove_file(dir.join("changelog.d/bad.md")).unwrap();
    // Fragments fold in after the bullets already under Unreleased, by category, and are deleted.
    fs::write(dir.join("changelog.d/zeta.md"), "### Fixed\n- zeta fix\n").unwrap();
    fs::write(dir.join("changelog.d/alpha.md"), "### Added\n- alpha feature\n  continued on a second line\n\n- alpha second\n").unwrap();
    let out = run(&["99.98.97", "--date", "2031-02-03"]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(!dir.join("changelog.d/zeta.md").exists() && !dir.join("changelog.d/alpha.md").exists());
    assert!(dir.join("changelog.d/README.md").exists());
    let folded = read(&dir, "CHANGELOG.md");
    let section = folded.split("## 99.98.97 - 2031-02-03\n").nth(1).unwrap().split("\n## ").next().unwrap().to_owned();
    let added = section.find("### Added").unwrap();
    let fixed = section.find("### Fixed").unwrap();
    assert!(added < fixed, "Added comes before Fixed:\n{section}");
    assert!(section[added..].contains("- alpha feature\n  continued on a second line\n- alpha second\n"), "{section}");
    assert!(section[fixed..].contains("- zeta fix"), "{section}");
    assert!(section.find("alpha feature").unwrap() > section.find("### Added").unwrap());
    assert!(!folded.split("## 99.98.97").next().unwrap().contains("alpha"), "fragments belong in the new section only");
    assert_eq!(cargo_version(&dir), "99.98.97");
    let problems = stale(&dir, "99.98.97");
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    let changelog = read(&dir, "CHANGELOG.md");
    assert!(changelog.contains("## Unreleased\n\n## 99.98.97 - 2031-02-03\n"), "heading order");
    // Only the instinct-cli line of the lock file moved.
    let after_lock = read(&dir, "Cargo.lock");
    let changed: Vec<_> = before_lock.lines().zip(after_lock.lines()).filter(|(a, b)| a != b).collect();
    assert_eq!(changed.len(), 1, "{changed:?}");
    assert_eq!(before_lock.lines().count(), after_lock.lines().count());
    // The old version string is gone from every place the script owns.
    for f in JSON_FILES {
        assert!(!read(&dir, f).contains(&format!("\"version\": \"{old}\"")), "{f}");
    }
    // A second bump to the same version, a bad version, and a re-bump all refuse without touching files.
    assert!(!run(&["99.98.97"]).status.success());
    assert!(!run(&["1.2"]).status.success());
    // The script's own --check agrees once RELEASE.md has the new section.
    let release = read(&dir, "RELEASE.md").replacen("## ", "## 99.98.97\n\nnotes\n\n## ", 1);
    fs::write(dir.join("RELEASE.md"), release).unwrap();
    let check = run(&["--check", "--release"]);
    assert!(check.status.success(), "{}", String::from_utf8_lossy(&check.stderr));
    // --release also fails while a fragment is waiting.
    fs::write(dir.join("changelog.d/late.md"), "### Added\n- late\n").unwrap();
    assert!(!run(&["--check", "--release"]).status.success());
    assert!(run(&["--check"]).status.success());
    fs::remove_dir_all(dir).unwrap();
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("instinct-version-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn copy_files(dir: &Path) {
    for f in COPIED {
        let to = dir.join(f);
        fs::create_dir_all(to.parent().unwrap()).unwrap();
        fs::copy(repo().join(f), to).unwrap_or_else(|e| panic!("{f}: {e}"));
    }
}
