//! `mzizi-beta suites`: runs the test suites the beta reports and records them, for the image
//! build. It writes `results.tsv` (one `name<TAB>pass|fail|skip<TAB>detail<TAB>log` line each)
//! and each suite's full output under `logs/` in the output directory; the server reads both
//! when it starts and links each log from `/checks/`.
//!
//! The suites: the Mzizi Roots tests at the pinned registry commit, this crate's own tests, and
//! `mz floor` (the Mzizi CLI, a Rust binary) over the registry's pattern stylesheets and
//! `beta.css`. A failing suite is shown on the site; it does not fail the image build, because
//! showing it is the beta's job. A page that fails the shell or identity checks does fail it,
//! through this crate's tests.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::process::Command;

struct Suite<'a> {
    slug: &'a str,
    name: &'a str,
    program: &'a str,
    args: Vec<String>,
}

/// Runs the suites and writes `results.tsv` and `logs/` into `out`.
///
/// # Errors
///
/// When `out` cannot be written.
pub fn run(registry: &Path, beta: &Path, out: &Path) -> Result<(), String> {
    let logs = out.join("logs");
    fs::create_dir_all(&logs).map_err(|e| format!("{}: {e}", logs.display()))?;
    let path = |p: &Path| p.display().to_string();
    let suites = [
        Suite {
            slug: "roots-tests",
            name: "Mzizi Roots tests (cargo test -p mzizi-roots)",
            program: "cargo",
            args: vec![
                "test".into(),
                "--manifest-path".into(),
                path(&registry.join("mzizi-rs/Cargo.toml")),
                "-p".into(),
                "mzizi-roots".into(),
                "--no-default-features".into(),
            ],
        },
        Suite {
            slug: "beta-tests",
            name: "The beta's own checks (cargo test)",
            program: "cargo",
            args: vec![
                "test".into(),
                "--release".into(),
                "--manifest-path".into(),
                path(&beta.join("Cargo.toml")),
            ],
        },
        Suite {
            slug: "mz-floor",
            name: "mz floor over the pattern stylesheets and beta.css",
            program: "mz",
            args: vec![
                "floor".into(),
                path(&registry.join("styles/pattern")),
                path(&beta.join("assets")),
            ],
        },
    ];
    let mut results = String::new();
    for suite in suites {
        let log_name = format!("{}.txt", suite.slug);
        let (outcome, detail, log) = match Command::new(suite.program).args(&suite.args).output() {
            Ok(output) => {
                let mut log = String::from_utf8_lossy(&output.stdout).into_owned();
                log.push_str(&String::from_utf8_lossy(&output.stderr));
                let passed: u64 = log
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .windows(2)
                    .filter(|w| w[1].trim_end_matches([';', ',']) == "passed")
                    .filter_map(|w| w[0].parse::<u64>().ok())
                    .sum();
                let last = |n: usize| {
                    let lines: Vec<&str> = log.lines().filter(|l| !l.trim().is_empty()).collect();
                    lines[lines.len().saturating_sub(n)..].join(" ")
                };
                if output.status.success() {
                    let detail = if passed > 0 {
                        format!("{passed} tests passed")
                    } else {
                        last(1)
                    };
                    ("pass", detail, log)
                } else {
                    ("fail", last(3), log)
                }
            }
            Err(e) => (
                "skip",
                format!("{} could not be run here: {e}", suite.program),
                format!("{} could not be run: {e}\n", suite.program),
            ),
        };
        fs::write(logs.join(&log_name), log).map_err(|e| format!("{log_name}: {e}"))?;
        let detail = detail.replace(['\t', '\n'], " ");
        let _ = writeln!(
            results,
            "{}\t{outcome}\t{detail}\tlogs/{log_name}",
            suite.name
        );
    }
    let file = out.join("results.tsv");
    fs::write(&file, results).map_err(|e| format!("{}: {e}", file.display()))
}
