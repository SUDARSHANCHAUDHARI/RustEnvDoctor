//! EnvDoctor core: check that the dev toolchain is present and report each version.

use std::ffi::OsStr;
use std::io::Read;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use regex::Regex;

pub const G: &str = "\x1b[32m";
pub const Y: &str = "\x1b[33m";
pub const R: &str = "\x1b[31m";
pub const W: &str = "\x1b[0m";
pub const B: &str = "\x1b[1m";
pub const DIM: &str = "\x1b[90m";

pub const ABOUT: &str = "\n  EnvDoctor v1.0\n  Author:  Sudarshan Chaudhari\n  Company: SudarshanTechLabs\n  \u{a9} 2026 SudarshanTechLabs. All rights reserved.\n  sunny.sudarshan@gmail.com\n";

const TOOL_TIMEOUT: Duration = Duration::from_secs(20);

/// A tool to check: label, executable, version args, required?
pub struct Tool {
    pub label: &'static str,
    pub exe: &'static str,
    pub args: &'static [&'static str],
    pub required: bool,
}

const fn tool(
    label: &'static str,
    exe: &'static str,
    args: &'static [&'static str],
    required: bool,
) -> Tool {
    Tool {
        label,
        exe,
        args,
        required,
    }
}

pub const TOOLS: [Tool; 12] = [
    tool("git", "git", &["--version"], true),
    tool("gh CLI", "gh", &["--version"], true),
    tool("Python 3", "python3", &["--version"], true),
    tool("Node", "node", &["--version"], true),
    tool("npm", "npm", &["--version"], true),
    tool("Ruby", "ruby", &["--version"], false),
    tool("Java", "java", &["-version"], false),
    tool("Swift", "swift", &["--version"], false),
    tool("Xcode", "xcodebuild", &["-version"], false),
    tool("CocoaPods", "pod", &["--version"], false),
    tool("adb", "adb", &["version"], false),
    tool("Homebrew", "brew", &["--version"], false),
];

/// Drop control characters (ANSI escapes etc.) from tool output before printing it.
pub fn printable(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect()
}

/// Find an executable on a PATH-style string.
pub fn which_in(exe: &str, path_var: &OsStr) -> Option<PathBuf> {
    if exe.contains('/') {
        return is_executable(Path::new(exe)).then(|| PathBuf::from(exe));
    }
    std::env::split_paths(path_var)
        .map(|dir| dir.join(exe))
        .find(|p| is_executable(p))
}

pub fn which(exe: &str) -> Option<PathBuf> {
    which_in(exe, &std::env::var_os("PATH")?)
}

fn is_executable(p: &Path) -> bool {
    std::fs::metadata(p)
        .map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

/// Turn a finished version command into (works, text). `works` is false on a non-zero
/// exit or when no version number is found (e.g. the macOS java/xcodebuild stubs), and
/// the text is then the first output line, cut to 60 characters.
pub fn interpret(exit_ok: bool, stdout: &str, stderr: &str) -> (bool, String) {
    let out = format!("{stdout}\n{stderr}");
    let first_raw = out
        .trim()
        .lines()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("");
    let first = printable(first_raw);
    let re = Regex::new(r"(\d+\.\d+(?:\.\d+)?)").expect("valid regex");
    match re.captures(&first) {
        Some(m) if exit_ok => (true, m[1].to_string()),
        _ => (false, first.chars().take(60).collect()),
    }
}

/// Run `exe args` with a 20 second limit and interpret the result.
pub fn version_of(exe: &str, args: &[&str]) -> (bool, String) {
    version_within(exe, args, TOOL_TIMEOUT)
}

/// Like `version_of` with an explicit limit. On timeout the child is killed and reaped.
pub fn version_within(exe: &str, args: &[&str], limit: Duration) -> (bool, String) {
    match run_limited(exe, args, limit) {
        Some(o) => interpret(
            o.status.success(),
            &String::from_utf8_lossy(&o.stdout),
            &String::from_utf8_lossy(&o.stderr),
        ),
        None => (false, String::new()),
    }
}

/// Maximum bytes read from each of a tool's output streams.
const MAX_OUTPUT: u64 = 64 * 1024;

/// Spawn with stdin closed, wait up to `limit`, kill the child if it is still running.
fn run_limited(exe: &str, args: &[&str], limit: Duration) -> Option<Output> {
    let mut child = Command::new(exe)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .ok()?;
    let reader = |stream: Option<Box<dyn Read + Send>>| {
        thread::spawn(move || {
            let mut buf = Vec::new();
            if let Some(s) = stream {
                let _ = s.take(MAX_OUTPUT).read_to_end(&mut buf);
            }
            buf
        })
    };
    let out_t = reader(
        child
            .stdout
            .take()
            .map(|s| Box::new(s) as Box<dyn Read + Send>),
    );
    let err_t = reader(
        child
            .stderr
            .take()
            .map(|s| Box::new(s) as Box<dyn Read + Send>),
    );
    let deadline = Instant::now() + limit;
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(10)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    };
    Some(Output {
        status,
        stdout: out_t.join().ok()?,
        stderr: err_t.join().ok()?,
    })
}

/// Outcome of checking one tool.
pub enum Status {
    Missing,
    Broken(String),
    Ok(String),
}

pub fn check(t: &Tool) -> Status {
    if which(t.exe).is_none() {
        return Status::Missing;
    }
    match version_of(t.exe, t.args) {
        (true, v) => Status::Ok(v),
        (false, v) => Status::Broken(v),
    }
}

/// Render one result line, or None when `quiet` hides it. Also reports whether it counts
/// as a missing required tool.
pub fn render(t: &Tool, status: &Status, quiet: bool) -> (Option<String>, bool) {
    match status {
        Status::Missing if t.required => (
            Some(format!(
                "  {R}\u{2717} {:<12} MISSING (required){W}",
                t.label
            )),
            true,
        ),
        Status::Missing => (
            (!quiet).then(|| format!("  {Y}\u{2013} {:<12} not installed{W}", t.label)),
            false,
        ),
        Status::Broken(v) => {
            let why = if v.is_empty() { "no output" } else { v };
            (
                Some(format!(
                    "  {Y}\u{26a0} {:<12} found but not working: {why}{W}",
                    t.label
                )),
                false,
            )
        }
        Status::Ok(v) => (
            (!quiet).then(|| format!("  {G}\u{2713}{W} {:<12} {v}", t.label)),
            false,
        ),
    }
}

/// Run all checks (in parallel), print the report, return the process exit code.
pub fn run(quiet: bool) -> i32 {
    println!("\n{B}  EnvDoctor \u{2014} dev toolchain{W}\n");
    let results: Vec<Status> = thread::scope(|s| {
        let handles: Vec<_> = TOOLS.iter().map(|t| s.spawn(move || check(t))).collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap_or(Status::Broken(String::new())))
            .collect()
    });
    let mut missing_required = 0;
    for (t, status) in TOOLS.iter().zip(&results) {
        let (line, missing) = render(t, status, quiet);
        if let Some(l) = line {
            println!("{l}");
        }
        missing_required += missing as u32;
    }

    // Xcode toolchain sanity (common indie-dev breakage)
    if which("xcode-select").is_some() && !quiet {
        if let Ok(o) = Command::new("xcode-select").arg("-p").output() {
            let p = String::from_utf8_lossy(&o.stdout).trim().to_string();
            let p = printable(&p);
            println!(
                "  {DIM}  xcode-select path: {}{W}",
                if p.is_empty() { "unset" } else { &p }
            );
        }
    }

    println!();
    if missing_required > 0 {
        println!("  {R}{missing_required} required tool(s) missing.{W}\n");
        return 1;
    }
    println!("  {G}All required tools present.{W}\n");
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    fn script(dir: &Path, name: &str, body: &str) -> PathBuf {
        let p = dir.join(name);
        fs::write(&p, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(&p, fs::Permissions::from_mode(0o755)).unwrap();
        p
    }

    #[test]
    fn printable_strips_escapes() {
        assert_eq!(printable("a\x1b[31mb\nc"), "a[31mbc");
    }

    #[test]
    fn interpret_extracts_version() {
        assert_eq!(
            interpret(true, "git version 2.43.0\n", ""),
            (true, "2.43.0".into())
        );
        assert_eq!(
            interpret(true, "", "openjdk version \"21.0.2\" 2024"),
            (true, "21.0.2".into())
        );
        assert_eq!(interpret(true, "v1.2\n", ""), (true, "1.2".into()));
    }

    #[test]
    fn interpret_flags_stub_without_version() {
        let (ok, text) = interpret(true, "", "No Java runtime present, requesting install.");
        assert!(!ok);
        assert_eq!(text, "No Java runtime present, requesting install.");
    }

    #[test]
    fn interpret_flags_nonzero_exit_and_truncates() {
        let long = "x".repeat(100);
        let (ok, text) = interpret(false, &long, "");
        assert!(!ok);
        assert_eq!(text.len(), 60);
        assert!(!interpret(false, "tool 1.2.3", "").0);
    }

    #[test]
    fn which_finds_only_executables() {
        let d = tempdir().unwrap();
        script(d.path(), "mytool", "echo hi");
        fs::write(d.path().join("plain"), "x").unwrap();
        let path = std::env::join_paths([d.path()]).unwrap();
        assert!(which_in("mytool", &path).is_some());
        assert!(which_in("plain", &path).is_none());
        assert!(which_in("absent", &path).is_none());
    }

    #[test]
    fn version_of_runs_a_real_command() {
        let d = tempdir().unwrap();
        let ok = script(d.path(), "good", "echo 'good 9.8.7'");
        let bad = script(d.path(), "bad", "echo 'good 9.8.7'; exit 3");
        assert_eq!(
            version_of(ok.to_str().unwrap(), &["--version"]),
            (true, "9.8.7".into())
        );
        assert!(!version_of(bad.to_str().unwrap(), &[]).0);
        assert_eq!(version_of("/nonexistent/tool", &[]), (false, String::new()));
    }

    #[test]
    fn hung_tool_is_killed_on_timeout() {
        let d = tempdir().unwrap();
        let marker = d.path().join("alive");
        let hang = script(
            d.path(),
            "hang",
            &format!("echo $$ > {}\nexec /bin/sleep 300", marker.display()),
        );
        let started = Instant::now();
        let r = version_within(hang.to_str().unwrap(), &[], Duration::from_millis(500));
        assert_eq!(r, (false, String::new()));
        assert!(started.elapsed() < Duration::from_secs(5));
        let pid: i32 = fs::read_to_string(&marker).unwrap().trim().parse().unwrap();
        // kill -0 fails once the child is gone (it was reaped by run_limited)
        let alive = Command::new("kill")
            .args(["-0", &pid.to_string()])
            .output()
            .unwrap()
            .status
            .success();
        assert!(!alive, "child {pid} still running");
    }

    #[test]
    fn tool_reading_stdin_does_not_block() {
        let d = tempdir().unwrap();
        let t = script(d.path(), "rd", "read x; echo 'rd 1.2.3'");
        assert_eq!(
            version_within(t.to_str().unwrap(), &[], Duration::from_secs(5)),
            (true, "1.2.3".into())
        );
    }

    #[test]
    fn huge_output_is_bounded() {
        let d = tempdir().unwrap();
        let t = script(
            d.path(),
            "big",
            "echo 'big 4.5.6'; yes x | head -c 5000000; exit 0",
        );
        assert_eq!(
            version_within(t.to_str().unwrap(), &[], Duration::from_secs(10)),
            (true, "4.5.6".into())
        );
    }

    #[test]
    fn render_matches_python_report() {
        let git = &TOOLS[0];
        let ruby = &TOOLS[5];
        let (line, missing) = render(git, &Status::Missing, true);
        assert!(line.unwrap().contains("MISSING (required)") && missing);
        assert!(render(ruby, &Status::Missing, true).0.is_none());
        assert!(render(ruby, &Status::Missing, false)
            .0
            .unwrap()
            .contains("not installed"));
        assert!(render(git, &Status::Ok("2.0.0".into()), true).0.is_none());
        assert!(render(git, &Status::Ok("2.0.0".into()), false)
            .0
            .unwrap()
            .contains("2.0.0"));
        let broken = render(git, &Status::Broken(String::new()), true).0.unwrap();
        assert!(broken.contains("found but not working: no output"));
    }
}
