//! Narrowing for tripwires that fire on a command shape whose risk depends on where it runs.
//!
//! `sed -i edits files in place with no backup` is the case: it is a real risk when the files are not safely in git, and
//! noise when every file it touches is tracked and unmodified (`git restore` undoes a wrong regex). The decision is
//! made from the command text and the working directory's git state. Whenever anything is uncertain the tripwire stays
//! on: this module only ever turns a warning off for a command it fully understands.
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// True when the community `sed -i` tripwire should stay quiet for this command in this directory.
pub fn quiet_sed_in_place(command: &str, cwd: Option<&str>) -> bool {
    let Some(cwd) = cwd.map(Path::new).filter(|c| c.is_absolute() && c.is_dir()) else { return false };
    let Some(files) = sed_files(command) else { return false };
    if files.is_empty() {
        return false;
    }
    // files this very command made as a scratch copy are not the project's files
    let (scratch, real): (Vec<_>, Vec<_>) = files.into_iter().partition(|f| f.scratch);
    let _ = scratch;
    if real.is_empty() {
        return true;
    }
    let Some(top) = git_top(cwd) else { return false };
    let mut rel = Vec::new();
    for f in &real {
        match inside(&top, cwd, &f.path) {
            Some(p) => rel.push(p),
            None => return false,
        }
    }
    all_tracked_and_clean(&top, &rel)
}

/// True when the community `git branch -D` tripwire should stay quiet: every branch it deletes is absent or still
/// reachable from another ref (a local or remote branch, a tag), so no commit is lost.
pub fn quiet_branch_delete(command: &str, cwd: Option<&str>) -> bool {
    let Some(cwd) = cwd.map(Path::new).filter(|c| c.is_absolute() && c.is_dir()) else { return false };
    let Some(names) = branch_names(command) else { return false };
    if names.is_empty() {
        return false;
    }
    names.iter().all(|n| branch_is_safe_to_delete(cwd, n))
}

/// The branch names of every `git branch -D` (or `-d --force`, `--delete --force`) in the command; `None` when the
/// command is not understood or deletes remote-tracking branches.
fn branch_names(command: &str) -> Option<Vec<String>> {
    let segs = understood(command)?;
    let mut names = Vec::new();
    let mut any = false;
    for seg in &segs {
        let mut words: &[String] = seg;
        while words.first().is_some_and(|w| matches!(w.as_str(), "sudo" | "command" | "time") || is_assignment(w)) {
            words = &words[1..];
        }
        if words.first().map(String::as_str) != Some("git") {
            continue;
        }
        // global options before the subcommand: -C dir, -c k=v
        let mut i = 1;
        while i < words.len() && words[i].starts_with('-') {
            i += if matches!(words[i].as_str(), "-C" | "-c" | "--git-dir" | "--work-tree") { 2 } else { 1 };
        }
        if words.get(i).map(String::as_str) != Some("branch") {
            continue;
        }
        let (mut delete, mut force) = (false, false);
        let mut these = Vec::new();
        for w in &words[i + 1..] {
            if let Some(long) = w.strip_prefix("--") {
                match long {
                    "delete" => delete = true,
                    "force" => force = true,
                    _ => return None, // --remotes, --all and the like
                }
            } else if let Some(short) = w.strip_prefix('-').filter(|s| !s.is_empty()) {
                for c in short.chars() {
                    match c {
                        'D' => {
                            delete = true;
                            force = true;
                        }
                        'd' => delete = true,
                        'f' => force = true,
                        _ => return None, // -r, -a, -m, -u ...
                    }
                }
            } else {
                these.push(w.clone());
            }
        }
        if delete && force {
            any = true;
            names.extend(these);
        }
    }
    any.then_some(names)
}

fn branch_is_safe_to_delete(cwd: &Path, name: &str) -> bool {
    if name.is_empty() || name.starts_with('-') || name.contains(['*', '?', '[', '$']) {
        return false;
    }
    let full = format!("refs/heads/{name}");
    let Some((exists, tip)) = git(cwd, &["rev-parse", "--verify", "-q", &full]) else { return false };
    if !exists {
        // no such local branch: nothing is lost (git reports an error and deletes nothing)
        return git_top(cwd).is_some();
    }
    let Some((ok, refs)) = git(cwd, &["for-each-ref", "--contains", &tip, "--format=%(refname)"]) else { return false };
    ok && refs.lines().any(|r| r != full)
}

struct Operand {
    path: String,
    scratch: bool,
}

/// The file operands of every in-place `sed` in the command, or `None` when the command is not fully understood
/// (a heredoc, a backtick, an unbalanced quote, fan-out through find, xargs or a loop, a glob or a variable operand,
/// `sed` inside a string for another shell).
fn sed_files(command: &str) -> Option<Vec<Operand>> {
    let segs = understood(command)?;
    let mut out: Vec<Operand> = Vec::new();
    let mut copies: Vec<String> = Vec::new();
    let mut any = false;
    for seg in &segs {
        let mut words: &[String] = seg;
        while let Some(w) = words.first() {
            if matches!(w.as_str(), "sudo" | "command" | "time" | "nohup" | "env") || is_assignment(w) {
                words = &words[1..];
            } else {
                break;
            }
        }
        let Some(head) = words.first() else { continue };
        match head.as_str() {
            "cp" | "mv" | "tee" | "install" => {
                if let Some(last) = words.iter().skip(1).rfind(|w| !w.starts_with('-')) {
                    copies.push(last.clone());
                }
            }
            "sed" => {
                if let Some(ops) = in_place_operands(&words[1..]) {
                    any = true;
                    for p in ops {
                        out.push(Operand { scratch: copies.contains(&p), path: p });
                    }
                }
            }
            _ => {}
        }
        // an in-place sed that is not the command word (an argument of another command) is not understood
        if head != "sed" && words.windows(2).any(|w| w[0] == "sed") {
            return None;
        }
    }
    any.then_some(out)
}

/// The command split into segments of decoded words, or `None` when it is not fully understood: a heredoc, a backtick or
/// `$(`, an unbalanced quote, fan-out through find, xargs or a loop, or another shell or `eval` given a string to run.
fn understood(command: &str) -> Option<Vec<Vec<String>>> {
    if command.contains("<<") || command.contains('`') {
        return None;
    }
    let segs = segments(command)?;
    for seg in &segs {
        let mut words: &[String] = seg;
        while let Some(w) = words.first() {
            if matches!(w.as_str(), "sudo" | "command" | "time" | "nohup" | "env") || is_assignment(w) {
                words = &words[1..];
            } else {
                break;
            }
        }
        match words.first().map(String::as_str) {
            Some("find" | "xargs" | "for" | "while" | "until" | "parallel" | "eval" | "ssh" | "do" | "done") => return None,
            Some("bash" | "sh" | "zsh" | "dash") if words.iter().skip(1).any(|w| w.contains(' ') || w.contains(';')) => return None,
            _ => {}
        }
    }
    Some(segs)
}

fn is_assignment(w: &str) -> bool {
    w.split_once('=').is_some_and(|(k, _)| !k.is_empty() && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
}

/// The file operands of one `sed` invocation when it edits in place without a backup; `None` otherwise (and for any
/// operand that is a glob, a variable, `~`-relative or empty).
fn in_place_operands(args: &[String]) -> Option<Vec<String>> {
    let mut in_place = false;
    let mut script_given = false;
    let mut positional: Vec<&String> = Vec::new();
    let mut i = 0;
    let mut opts_done = false;
    while i < args.len() {
        let a = &args[i];
        i += 1;
        if opts_done || !a.starts_with('-') || a == "-" {
            positional.push(a);
            continue;
        }
        if a == "--" {
            opts_done = true;
            continue;
        }
        if a == "--in-place" {
            in_place = true;
        } else if a.starts_with("--in-place=") {
            return None; // a backup suffix: not this tripwire's case
        } else if a == "--expression" || a == "--file" {
            script_given = true;
            i += 1;
        } else if a.starts_with("--expression=") || a.starts_with("--file=") {
            script_given = true;
        } else if a.starts_with("--") {
            // other long options (--regexp-extended, --quiet, --separate): no value
        } else {
            // a cluster of short options: -i, -ni, -Ei, -e, -f, -i.bak
            let body = &a[1..];
            for (k, c) in body.char_indices() {
                match c {
                    'e' | 'f' => {
                        script_given = true;
                        if k + 1 == body.len() {
                            i += 1; // the script or file is the next word
                        }
                        break;
                    }
                    'i' => {
                        if k + 1 == body.len() {
                            in_place = true;
                            // BSD: -i '' is an empty suffix, still no backup
                            if args.get(i).is_some_and(|n| n.is_empty()) {
                                i += 1;
                            }
                        } else {
                            return None; // -i<suffix>: a backup is kept
                        }
                        break;
                    }
                    'l' => {
                        i += 1;
                        break;
                    }
                    _ => {}
                }
            }
        }
    }
    if !in_place {
        return None;
    }
    if !script_given {
        if positional.is_empty() {
            return None;
        }
        positional.remove(0);
    }
    let files: Vec<String> = positional.into_iter().cloned().collect();
    if files.iter().any(|f| f.is_empty() || f.contains(['*', '?', '[', '{', '$', '~', '\n'])) {
        return None;
    }
    Some(files)
}

/// Splits a command into segments of decoded words at `; | & ( )` and newlines outside quotes.
fn segments(cmd: &str) -> Option<Vec<Vec<String>>> {
    let mut segs: Vec<Vec<String>> = vec![vec![]];
    let mut cur = String::new();
    let mut has = false;
    let mut chars = cmd.chars().peekable();
    macro_rules! flush {
        () => {
            if has {
                segs.last_mut().unwrap().push(std::mem::take(&mut cur));
                has = false;
            }
        };
    }
    while let Some(c) = chars.next() {
        match c {
            '\'' => {
                has = true;
                loop {
                    match chars.next()? {
                        '\'' => break,
                        ch => cur.push(ch),
                    }
                }
            }
            '"' => {
                has = true;
                loop {
                    match chars.next()? {
                        '"' => break,
                        '\\' => {
                            let n = chars.next()?;
                            if !matches!(n, '"' | '\\' | '$' | '`') {
                                cur.push('\\');
                            }
                            cur.push(n);
                        }
                        '$' if chars.peek() == Some(&'(') => return None,
                        ch => cur.push(ch),
                    }
                }
            }
            '\\' => {
                has = true;
                cur.push(chars.next()?);
            }
            '$' if chars.peek() == Some(&'(') => return None,
            ';' | '|' | '&' | '(' | ')' | '\n' => {
                flush!();
                if !segs.last().is_some_and(Vec::is_empty) {
                    segs.push(vec![]);
                }
            }
            c if c.is_whitespace() => flush!(),
            c => {
                has = true;
                cur.push(c);
            }
        }
    }
    if has {
        segs.last_mut().unwrap().push(cur);
    }
    Some(segs.into_iter().filter(|s| !s.is_empty()).collect())
}

fn git(cwd: &Path, args: &[&str]) -> Option<(bool, String)> {
    let o = Command::new("git").arg("-C").arg(cwd).args(args).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    Some((o.status.success(), String::from_utf8_lossy(&o.stdout).trim().to_string()))
}

fn git_top(cwd: &Path) -> Option<PathBuf> {
    let (ok, out) = git(cwd, &["rev-parse", "--show-toplevel"])?;
    (ok && !out.is_empty()).then(|| PathBuf::from(out))
}

/// The path relative to the repository root, if it stays inside it (no `..` escape, an absolute path under the root).
fn inside(top: &Path, cwd: &Path, file: &str) -> Option<String> {
    let joined = if Path::new(file).is_absolute() { PathBuf::from(file) } else { cwd.join(file) };
    let mut parts: Vec<std::ffi::OsString> = Vec::new();
    for c in joined.components() {
        use std::path::Component::*;
        match c {
            Prefix(_) | RootDir => parts.clear(),
            CurDir => {}
            ParentDir => {
                parts.pop()?;
            }
            Normal(p) => parts.push(p.to_owned()),
        }
    }
    let abs: PathBuf = std::iter::once(std::ffi::OsString::from("/")).chain(parts).collect();
    // the repository root as git reports it, resolved the same way
    let top_real = top.canonicalize().unwrap_or_else(|_| top.to_path_buf());
    let abs_real = abs.canonicalize().unwrap_or(abs);
    abs_real.strip_prefix(&top_real).ok().map(|p| p.to_string_lossy().into_owned()).filter(|p| !p.is_empty())
}

/// Every path is tracked by git and has no change against HEAD (staged or not).
fn all_tracked_and_clean(top: &Path, rel: &[String]) -> bool {
    let mut args: Vec<&str> = vec!["ls-files", "--error-unmatch", "--"];
    args.extend(rel.iter().map(String::as_str));
    if !git(top, &args).is_some_and(|r| r.0) {
        return false;
    }
    let mut args: Vec<&str> = vec!["diff", "--quiet", "HEAD", "--"];
    args.extend(rel.iter().map(String::as_str));
    git(top, &args).is_some_and(|r| r.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files(c: &str) -> Option<Vec<String>> {
        sed_files(c).map(|v| v.into_iter().filter(|o| !o.scratch).map(|o| o.path).collect())
    }

    #[test]
    fn reads_the_file_operands_of_an_in_place_sed() {
        assert_eq!(files("sed -i 's/a/b/' src/main.rs"), Some(vec!["src/main.rs".into()]));
        assert_eq!(files("sed -i -e 's/a/b/' -e 's/c/d/' a.txt b.txt"), Some(vec!["a.txt".into(), "b.txt".into()]));
        assert_eq!(files("sed -ri 's/a|b/c/' x.conf"), Some(vec!["x.conf".into()]));
        assert_eq!(files("sed --in-place 's/a/b/' x"), Some(vec!["x".into()]));
        assert_eq!(files("sed -i '' 's/a/b/' x"), Some(vec!["x".into()]));
        assert_eq!(files("sed -i -f fix.sed file.txt"), Some(vec!["file.txt".into()]));
        assert_eq!(files("cd app && sed -i 's/a/b/' x.yaml && git diff"), Some(vec!["x.yaml".into()]));
    }

    #[test]
    fn not_understood_or_not_in_place_gives_none() {
        // a backup suffix, no -i, and any fan-out or unknown operand
        for c in [
            "sed -i.bak 's/a/b/' x",
            "sed --in-place=.bak 's/a/b/' x",
            "sed -n 's/a/b/p' x",
            "sed 's/a/b/' x",
            "sed -i 's/a/b/' src/*.rs",
            "sed -i 's/a/b/' $FILE",
            "sed -i 's/a/b/' ~/.bashrc",
            "find . -name '*.rs' | xargs sed -i 's/a/b/'",
            "for f in a b; do sed -i 's/x/y/' $f; done",
            "bash -c \"sed -i 's/a/b/' x\"",
            "sed -i 's/a/b/' $(git ls-files)",
            "cat <<EOF > x\nsed -i s/a/b/ y\nEOF",
            "echo sed -i 's/a/b/' x",
        ] {
            assert_eq!(files(c), None, "{c}");
        }
    }

    #[test]
    fn a_file_the_command_just_copied_is_scratch() {
        let v = sed_files("cp config.yaml /tmp/x.yaml && sed -i 's/a/b/' /tmp/x.yaml").unwrap();
        assert!(v.iter().all(|o| o.scratch));
    }

    fn repo(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("instinct-narrow-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("src")).unwrap();
        let run = |args: &[&str]| {
            assert!(Command::new("git")
                .args(["-c", "user.name=t", "-c", "user.email=t@t"])
                .args(args)
                .current_dir(&d)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .unwrap()
                .success());
        };
        run(&["init", "-q"]);
        std::fs::write(d.join("src/a.rs"), "a\n").unwrap();
        std::fs::write(d.join("src/b.rs"), "b\n").unwrap();
        run(&["add", "-A"]);
        run(&["commit", "-q", "-m", "x"]);
        d
    }

    #[test]
    fn quiet_only_for_tracked_unmodified_files_in_the_repo() {
        let d = repo("quiet");
        let at = d.to_str();
        assert!(quiet_sed_in_place("sed -i 's/a/b/' src/a.rs", at));
        assert!(quiet_sed_in_place("sed -i 's/a/b/' src/a.rs src/b.rs", at));
        assert!(quiet_sed_in_place(&format!("sed -i 's/a/b/' {}/src/a.rs", d.display()), at));
        // untracked, missing, outside the repo, escaping with .., fan-out
        std::fs::write(d.join("src/new.rs"), "n\n").unwrap();
        assert!(!quiet_sed_in_place("sed -i 's/a/b/' src/new.rs", at));
        assert!(!quiet_sed_in_place("sed -i 's/a/b/' src/none.rs", at));
        assert!(!quiet_sed_in_place("sed -i 's/a/b/' ../other", at));
        assert!(!quiet_sed_in_place("sed -i 's/a/b/' /etc/hosts", at));
        assert!(!quiet_sed_in_place("sed -i 's/a/b/' src/*.rs", at));
        // a tracked file with uncommitted changes is not quiet, and neither is a missing or relative cwd
        std::fs::write(d.join("src/b.rs"), "changed\n").unwrap();
        assert!(!quiet_sed_in_place("sed -i 's/a/b/' src/b.rs", at));
        assert!(quiet_sed_in_place("sed -i 's/a/b/' src/a.rs", at));
        assert!(!quiet_sed_in_place("sed -i 's/a/b/' src/a.rs", None));
        assert!(!quiet_sed_in_place("sed -i 's/a/b/' src/a.rs", Some("relative/dir")));
        // outside any repository
        let plain = std::env::temp_dir().join(format!("instinct-narrow-{}-plain", std::process::id()));
        std::fs::create_dir_all(&plain).unwrap();
        std::fs::write(plain.join("f"), "x\n").unwrap();
        assert!(!quiet_sed_in_place("sed -i 's/a/b/' f", plain.to_str()));
        let _ = std::fs::remove_dir_all(&d);
        let _ = std::fs::remove_dir_all(&plain);
    }
}
