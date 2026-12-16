//! plant: would your tests notice a small mistake?
//!
//! Usage: plant [--timeout SECONDS] FILE -- COMMAND [ARGS...]
//!
//! For each operator in FILE that has a space on both sides (`<`, `<=`, `>`, `>=`, `==`, `!=`,
//! `&&`, `||`, `+`, `-`), plant swaps it for a near neighbour, runs COMMAND, then puts the
//! file back. COMMAND failing means the planted error was caught. COMMAND passing means it
//! was missed: either the tests have a gap or the change cannot alter behaviour (say why).
//!
//! Before planting, COMMAND must pass on the untouched file. The original is copied to
//! FILE.plant-orig first; if that copy already exists, plant stops so that nothing is lost.
//! Lines whose first non-space characters are `//` or `#` are skipped. Work on a disposable
//! copy of your project.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::{Duration, Instant};

const SWAPS: &[(&str, &str)] = &[
    (" <= ", " < "),
    (" >= ", " > "),
    (" == ", " != "),
    (" != ", " == "),
    (" && ", " || "),
    (" || ", " && "),
    (" < ", " <= "),
    (" > ", " >= "),
    (" + ", " - "),
    (" - ", " + "),
];

#[derive(Debug, PartialEq)]
pub struct Site {
    pub line: usize,
    pub offset: usize,
    pub from: &'static str,
    pub to: &'static str,
}

/// Every place an operator can be swapped, in file order.
pub fn sites(text: &str) -> Vec<Site> {
    let mut out = Vec::new();
    let mut start = 0;
    for (i, line) in text.split_inclusive('\n').enumerate() {
        let t = line.trim_start();
        if !(t.starts_with("//") || t.starts_with('#')) {
            let mut taken = vec![false; line.len()];
            for &(from, to) in SWAPS {
                let mut k = 0;
                while let Some(p) = line[k..].find(from) {
                    let at = k + p;
                    // The operator itself sits between the spaces; skip it if a longer one owns it.
                    if !taken[at + 1] {
                        for flag in &mut taken[at + 1..at + from.len() - 1] {
                            *flag = true;
                        }
                        out.push(Site { line: i + 1, offset: start + at, from, to });
                    }
                    k = at + 1;
                }
            }
        }
        start += line.len();
    }
    out.sort_by_key(|s| s.offset);
    out
}

pub fn apply(text: &str, s: &Site) -> String {
    format!("{}{}{}", &text[..s.offset], s.to, &text[s.offset + s.from.len()..])
}

enum Outcome {
    Passed,
    Failed,
    TimedOut,
}

fn run(cmd: &[String], timeout: Duration) -> std::io::Result<Outcome> {
    let mut child = Command::new(&cmd[0])
        .args(&cmd[1..])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(if status.success() { Outcome::Passed } else { Outcome::Failed });
        }
        if start.elapsed() > timeout {
            let _ = child.kill();
            let _ = child.wait();
            return Ok(Outcome::TimedOut);
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn backup_path(file: &Path) -> PathBuf {
    let mut p = file.as_os_str().to_owned();
    p.push(".plant-orig");
    PathBuf::from(p)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut timeout = Duration::from_secs(60);
    let mut i = 0;
    if args.first().map(String::as_str) == Some("--timeout") {
        match args.get(1).and_then(|s| s.parse().ok()) {
            Some(secs) => timeout = Duration::from_secs(secs),
            None => {
                eprintln!("--timeout needs a whole number of seconds");
                return ExitCode::from(2);
            }
        }
        i = 2;
    }
    let (Some(file), Some("--")) = (args.get(i), args.get(i + 1).map(String::as_str)) else {
        eprintln!("usage: plant [--timeout SECONDS] FILE -- COMMAND [ARGS...]");
        return ExitCode::from(2);
    };
    let cmd = &args[i + 2..];
    if cmd.is_empty() {
        eprintln!("no command given after --");
        return ExitCode::from(2);
    }
    let file = Path::new(file);
    let backup = backup_path(file);
    if backup.exists() {
        eprintln!("{} exists: an earlier run was interrupted. Restore the file from it, delete it, then run again.", backup.display());
        return ExitCode::from(2);
    }
    let original = match std::fs::read_to_string(file) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{}: {e}", file.display());
            return ExitCode::from(2);
        }
    };
    match run(cmd, timeout) {
        Ok(Outcome::Passed) => {}
        Ok(_) => {
            eprintln!("the command must pass on the untouched file before anything is planted");
            return ExitCode::from(2);
        }
        Err(e) => {
            eprintln!("could not run {}: {e}", cmd[0]);
            return ExitCode::from(2);
        }
    }
    if let Err(e) = std::fs::copy(file, &backup) {
        eprintln!("could not write {}: {e}", backup.display());
        return ExitCode::from(2);
    }
    let all = sites(&original);
    let (mut caught, mut missed, mut hung) = (0, 0, 0);
    for s in &all {
        let planted = apply(&original, s);
        let outcome = std::fs::write(file, &planted).and_then(|_| run(cmd, timeout));
        if let Err(e) = std::fs::write(file, &original) {
            eprintln!("could not restore {}: {e}. Copy it back from {}.", file.display(), backup.display());
            return ExitCode::from(2);
        }
        let label = match outcome {
            Ok(Outcome::Failed) => {
                caught += 1;
                "caught"
            }
            Ok(Outcome::Passed) => {
                missed += 1;
                "MISSED"
            }
            Ok(Outcome::TimedOut) => {
                hung += 1;
                "hung"
            }
            Err(e) => {
                eprintln!("could not run {}: {e}", cmd[0]);
                return ExitCode::from(2);
            }
        };
        println!("{label:6} line {:4}: '{}' -> '{}'", s.line, s.from.trim(), s.to.trim());
    }
    let _ = std::fs::remove_file(&backup);
    println!("{} planted: {caught} caught, {missed} missed, {hung} hung", all.len());
    if missed > 0 { ExitCode::from(1) } else { ExitCode::SUCCESS }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_each_operator_once() {
        let s = sites("if a <= b && c < d {\n");
        let found: Vec<_> = s.iter().map(|s| (s.from.trim(), s.to.trim())).collect();
        assert_eq!(found, vec![("<=", "<"), ("&&", "||"), ("<", "<=")]);
    }

    #[test]
    fn skips_comment_lines() {
        assert!(sites("// a < b\n    # c > d\n").is_empty());
    }

    #[test]
    fn ignores_operators_without_spaces() {
        assert!(sites("let v: Vec<u8> = x->y;\n").is_empty());
    }

    #[test]
    fn apply_changes_only_the_site() {
        let text = "x = a + b + c;\n";
        let s = sites(text);
        assert_eq!(s.len(), 2);
        assert_eq!(apply(text, &s[1]), "x = a + b - c;\n");
    }

    #[test]
    fn offsets_count_earlier_lines() {
        let text = "a\nb == c\n";
        let s = sites(text);
        assert_eq!(s[0].line, 2);
        assert_eq!(apply(text, &s[0]), "a\nb != c\n");
    }
}
