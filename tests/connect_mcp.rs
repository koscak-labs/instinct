//! `instinct connect cursor|vscode|gemini|windsurf`: merge into existing config, back up, idempotent, dry run, exact report.
//! Every test runs in its own temp HOME and project folder; fake `gemini` executables record their arguments (Unix only).
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct Box_ {
    root: PathBuf,
}

impl Box_ {
    fn new(name: &str) -> Box_ {
        let root = std::env::temp_dir().join(format!("instinct-connect-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("home")).unwrap();
        std::fs::create_dir_all(root.join("proj")).unwrap();
        std::fs::create_dir_all(root.join("nobin")).unwrap();
        Box_ { root }
    }
    fn home(&self) -> PathBuf {
        self.root.join("home")
    }
    fn proj(&self) -> PathBuf {
        self.root.join("proj")
    }
    fn put(&self, base: &Path, rel: &str, text: &str) -> PathBuf {
        let p = base.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, text).unwrap();
        p
    }
    /// Run `instinct connect ...` in the project folder with PATH holding only `path_dirs`.
    fn run_with(&self, path_dirs: &[PathBuf], args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_instinct"))
            .arg("connect")
            .args(args)
            .env("HOME", self.home())
            .env("USERPROFILE", self.home())
            .env("PATH", std::env::join_paths(path_dirs).unwrap())
            .current_dir(self.proj())
            .output()
            .unwrap()
    }
    fn run(&self, args: &[&str]) -> Output {
        self.run_with(&[self.root.join("nobin")], args)
    }
}

impl Drop for Box_ {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn out(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}
fn err(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}
fn read(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap()
}
fn names(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    v.sort();
    v
}

const EXISTING: &str = "{\n  \"theme\": \"dark\",\n  \"mcpServers\": {\n    \"other\": { \"command\": \"other-mcp\", \"args\": [\"--x\"], \"env\": { \"KEY\": \"v\" } }\n  },\n  \"limit\": 5\n}\n";

#[test]
fn cursor_merges_keeps_other_servers_backs_up_and_is_idempotent() {
    let b = Box_::new("cursor");
    let file = b.put(&b.proj(), ".cursor/mcp.json", EXISTING);
    let o = b.run(&["cursor"]);
    assert!(o.status.success(), "{}", err(&o));
    let report = out(&o);
    assert!(report.contains("cursor: add the instinct server to "), "{report}");
    assert!(report.contains("+ {\"command\": \"instinct\", \"args\": [\"mcp\"]}"), "{report}");
    assert!(report.contains("back up the old file to "), "{report}");
    let now = read(&file);
    // Everything that was there is still there, in order, and the new server follows.
    for keep in ["\"theme\": \"dark\"", "\"other\": {", "\"command\": \"other-mcp\"", "\"KEY\": \"v\"", "\"limit\": 5"] {
        assert!(now.contains(keep), "lost {keep}: {now}");
    }
    assert!(now.contains("\"instinct\": {\n      \"command\": \"instinct\",\n      \"args\": [\"mcp\"]\n    }"), "{now}");
    assert!(now.find("\"other\"").unwrap() < now.find("\"instinct\"").unwrap());
    let bak = b.proj().join(".cursor").join("mcp.json.bak-instinct");
    assert_eq!(read(&bak), EXISTING, "the backup is the old file, byte for byte");

    // Second run: nothing changes, no new backup, and it says so.
    let o2 = b.run(&["cursor"]);
    assert!(o2.status.success());
    assert!(out(&o2).contains("cursor: already connected, no change: "), "{}", out(&o2));
    assert_eq!(read(&file), now);
    assert_eq!(names(&b.proj().join(".cursor")), ["mcp.json", "mcp.json.bak-instinct"]);
}

#[test]
fn cursor_user_creates_the_home_file_without_a_backup() {
    let b = Box_::new("cursoruser");
    let o = b.run(&["cursor", "--user"]);
    assert!(o.status.success(), "{}", err(&o));
    let file = b.home().join(".cursor").join("mcp.json");
    assert!(out(&o).contains(&format!("cursor: create {}", file.display())), "{}", out(&o));
    assert!(read(&file).contains("\"mcpServers\": {\n    \"instinct\": {"), "{}", read(&file));
    assert_eq!(names(&b.home().join(".cursor")), ["mcp.json"], "a new file has nothing to back up");
    assert!(!b.proj().join(".cursor").exists(), "--user must not touch the project");
}

#[test]
fn dry_run_reports_and_writes_nothing() {
    let b = Box_::new("dry");
    let file = b.put(&b.proj(), ".cursor/mcp.json", EXISTING);
    let o = b.run(&["cursor", "--dry-run"]);
    assert!(o.status.success());
    let r = out(&o);
    assert!(r.contains("cursor: would add the instinct server to "), "{r}");
    assert!(r.contains("would back up the old file to "), "{r}");
    assert!(r.contains("dry run: nothing was written"), "{r}");
    assert_eq!(read(&file), EXISTING);
    assert_eq!(names(&b.proj().join(".cursor")), ["mcp.json"]);
    let o = b.run(&["windsurf", "--dry-run"]);
    assert!(out(&o).contains("windsurf: would create "), "{}", out(&o));
    assert!(!b.home().join(".codeium").exists());
}

#[test]
fn vscode_uses_the_servers_key_with_a_stdio_type() {
    let b = Box_::new("vscode");
    let file = b.put(&b.proj(), ".vscode/mcp.json", "{\n  \"servers\": { \"keep\": { \"type\": \"http\", \"url\": \"https://x.test/mcp\" } },\n  \"inputs\": []\n}\n");
    let o = b.run(&["vscode"]);
    assert!(o.status.success(), "{}", err(&o));
    let now = read(&file);
    assert!(now.contains("\"url\": \"https://x.test/mcp\"") && now.contains("\"inputs\": []"), "{now}");
    assert!(now.contains("\"instinct\": {\n      \"type\": \"stdio\",\n      \"command\": \"instinct\",\n      \"args\": [\"mcp\"]\n    }"), "{now}");
    assert!(!now.contains("mcpServers"), "{now}");
    let again = b.run(&["vscode"]);
    assert!(out(&again).contains("already connected, no change"), "{}", out(&again));
    assert_eq!(read(&file), now);
}

#[test]
fn windsurf_writes_the_codeium_file_in_home() {
    let b = Box_::new("windsurf");
    let o = b.run(&["windsurf"]);
    assert!(o.status.success(), "{}", err(&o));
    let file = b.home().join(".codeium").join("windsurf").join("mcp_config.json");
    assert!(read(&file).contains("\"mcpServers\": {\n    \"instinct\": {\n      \"command\": \"instinct\""), "{}", read(&file));
    assert!(out(&b.run(&["windsurf"])).contains("already connected"));
}

#[test]
fn an_existing_instinct_entry_keeps_its_env_and_gets_our_command() {
    let b = Box_::new("update");
    let file = b.put(&b.proj(), ".cursor/mcp.json", "{\"mcpServers\":{\"instinct\":{\"command\":\"/old/instinct\",\"args\":[\"serve\"],\"env\":{\"INSTINCT_STORE\":\"/b.hxdb\"}}}}");
    let o = b.run(&["cursor"]);
    assert!(o.status.success(), "{}", err(&o));
    let r = out(&o);
    assert!(r.contains("cursor: update the instinct server in "), "{r}");
    assert!(r.contains("- {\"command\": \"/old/instinct\", \"args\": [\"serve\"], \"env\": {\"INSTINCT_STORE\": \"/b.hxdb\"}}"), "{r}");
    let now = read(&file);
    assert!(now.contains("\"command\": \"instinct\"") && now.contains("\"args\": [\"mcp\"]"), "{now}");
    assert!(now.contains("\"INSTINCT_STORE\": \"/b.hxdb\""), "env stays: {now}");
    assert!(!now.contains("/old/instinct"));
}

#[test]
fn a_config_that_is_not_plain_json_is_left_untouched() {
    let b = Box_::new("jsonc");
    let text = "{\n  // my servers\n  \"mcpServers\": {},\n}\n";
    let file = b.put(&b.proj(), ".vscode/mcp.json", text);
    let o = b.run(&["vscode"]);
    assert!(!o.status.success());
    assert!(err(&o).contains("not plain JSON") && err(&o).contains("left untouched"), "{}", err(&o));
    assert_eq!(read(&file), text);
    assert_eq!(names(&b.proj().join(".vscode")), ["mcp.json"], "no backup, no temp file");
    let arr = b.put(&b.proj(), ".cursor/mcp.json", "[1,2]");
    assert!(!b.run(&["cursor"]).status.success());
    assert_eq!(read(&arr), "[1,2]");
}

#[test]
fn gemini_without_the_cli_merges_into_its_settings_file() {
    let b = Box_::new("geminifile");
    let file = b.put(&b.home(), ".gemini/settings.json", "{\"theme\":\"x\",\"mcpServers\":{\"a\":{\"command\":\"a\"}}}");
    let o = b.run(&["gemini"]);
    assert!(o.status.success(), "{}", err(&o));
    assert!(out(&o).contains("the gemini CLI was not found on PATH, so the settings file was used"), "{}", out(&o));
    let now = read(&file);
    assert!(now.contains("\"theme\": \"x\"") && now.contains("\"a\": {") && now.contains("\"instinct\": {"), "{now}");
    assert!(b.home().join(".gemini").join("settings.json.bak-instinct").exists());
    assert!(out(&b.run(&["gemini"])).contains("already connected, no change"));
}

/// A fake `gemini` that appends its arguments to a log and answers `extensions list` with `listing`.
#[cfg(unix)]
fn fake_gemini(b: &Box_, listing: &str) -> (PathBuf, PathBuf) {
    use std::os::unix::fs::PermissionsExt;
    let d = b.root.join("fakebin");
    std::fs::create_dir_all(&d).unwrap();
    let log = b.root.join("gemini.log");
    let f = d.join("gemini");
    let body = format!("#!/bin/sh\necho \"$@\" >> {}\nif [ \"$1 $2\" = \"extensions list\" ]; then echo '{listing}'; fi\n", log.display());
    std::fs::write(&f, body).unwrap();
    std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o755)).unwrap();
    (d, log)
}

#[cfg(unix)]
#[test]
fn gemini_with_the_cli_installs_the_extension_once() {
    let b = Box_::new("geminicli");
    let (d, log) = fake_gemini(&b, "other-extension 1.0");
    let o = b.run_with(&[d.clone()], &["gemini"]);
    assert!(o.status.success(), "{}", err(&o));
    assert!(out(&o).contains("gemini: ran: gemini extensions install https://github.com/koscak-labs/instinct"), "{}", out(&o));
    let calls = read(&log);
    assert_eq!(calls.lines().collect::<Vec<_>>(), ["extensions list", "extensions install https://github.com/koscak-labs/instinct"]);
    assert!(!b.home().join(".gemini").exists(), "the CLI route does not write the settings file");

    // Dry run lists but never installs.
    let b2 = Box_::new("geminicli2");
    let (d2, log2) = fake_gemini(&b2, "other-extension 1.0");
    let o = b.run_with(&[d2], &["gemini", "--dry-run"]);
    assert!(out(&o).contains("gemini: would run: gemini extensions install"), "{}", out(&o));
    assert!(!log2.exists() || !read(&log2).contains("install"));
}

#[cfg(unix)]
#[test]
fn gemini_with_the_extension_already_listed_does_nothing() {
    let b = Box_::new("geminidone");
    let (d, log) = fake_gemini(&b, "instinct (v0.3.6)");
    let o = b.run_with(&[d], &["gemini"]);
    assert!(o.status.success(), "{}", err(&o));
    assert!(out(&o).contains("gemini: already connected, no change: the instinct extension is installed"), "{}", out(&o));
    assert_eq!(read(&log).lines().collect::<Vec<_>>(), ["extensions list"]);
}

#[test]
fn bad_arguments_print_usage_and_touch_nothing() {
    let b = Box_::new("usage");
    for args in [&[][..], &["nope"], &["cursor", "--bogus"], &["cursor", "vscode"]] {
        let o = b.run(args);
        assert!(!o.status.success(), "{args:?}");
        assert!(err(&o).contains("instinct connect cursor|vscode|gemini|windsurf [--user] [--dry-run]"), "{args:?}: {}", err(&o));
    }
    for t in ["vscode", "gemini", "windsurf"] {
        let o = b.run(&[t, "--user"]);
        assert!(!o.status.success());
        assert!(err(&o).contains(&format!("`instinct connect {t}` has no --user form")), "{}", err(&o));
    }
    assert_eq!(names(&b.proj()), Vec::<String>::new());
    assert_eq!(names(&b.home()), Vec::<String>::new());
}
