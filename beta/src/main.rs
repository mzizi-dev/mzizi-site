//! `mzizi-beta`: beta.mzizi.dev, a native Rust server.
//!
//! ```text
//! mzizi-beta [serve]                         serve on $BETA_LISTEN (default 0.0.0.0:8080)
//! mzizi-beta check                           render every page, print the checks, fail on a page
//! mzizi-beta suites --registry DIR --beta DIR --out DIR
//!                                            run the test suites and record them (image build)
//! mzizi-beta healthcheck                     ask the running server for /healthz (container)
//! ```
//!
//! The server reads the suites' results from `$BETA_DATA` (default `/srv/beta`) when it starts,
//! and refuses to start if a page fails the shell or identity checks.

mod checks;
mod css;
mod icons;
mod server;
mod site;
mod suites;

use std::collections::BTreeMap;
use std::fs;
use std::io::{Read as _, Write as _};
use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use checks::Outcome;
use site::Build;

const DEFAULT_LISTEN: &str = "0.0.0.0:8080";
const DEFAULT_DATA: &str = "/srv/beta";

fn env_or(name: &str, default: &str) -> String {
    std::env::var(name)
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| default.to_owned())
}

fn build_info() -> Build {
    let sha = env_or("GIT_SHA", "");
    Build {
        label: env_or("BETA_BRANCH", "main"),
        sha: if sha.len() >= 7 && sha.chars().all(|c| c.is_ascii_hexdigit()) {
            sha
        } else {
            String::new()
        },
    }
}

/// The suites' results and logs from the data directory, if the image build recorded them.
fn load_data(dir: &str) -> (Vec<checks::Check>, BTreeMap<String, Vec<u8>>) {
    let dir = PathBuf::from(dir);
    let suites = fs::read_to_string(dir.join("results.tsv"))
        .map(|text| checks::suite_results(&text))
        .unwrap_or_default();
    let mut logs = BTreeMap::new();
    if let Ok(entries) = fs::read_dir(dir.join("logs")) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let plain = name.ends_with(".txt")
                && name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c));
            if plain {
                if let Ok(bytes) = fs::read(entry.path()) {
                    logs.insert(format!("/logs/{name}"), bytes);
                }
            }
        }
    }
    (suites, logs)
}

fn serve() -> ExitCode {
    let (suites, logs) = load_data(&env_or("BETA_DATA", DEFAULT_DATA));
    let site = site::render(build_info(), suites);
    if site.pages_failed() {
        report(&site);
        eprintln!("mzizi-beta: a page failed the shell or identity checks; not serving");
        return ExitCode::FAILURE;
    }
    let addr: SocketAddr = match env_or("BETA_LISTEN", DEFAULT_LISTEN).parse() {
        Ok(addr) => addr,
        Err(e) => {
            eprintln!("mzizi-beta: BETA_LISTEN: {e}");
            return ExitCode::FAILURE;
        }
    };
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("mzizi-beta: {e}");
            return ExitCode::FAILURE;
        }
    };
    match runtime.block_on(server::serve(addr, server::Served { site, logs })) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("mzizi-beta: {e}");
            ExitCode::FAILURE
        }
    }
}

fn report(site: &site::Rendered) {
    let fails = site
        .checks
        .iter()
        .filter(|c| c.outcome == Outcome::Fail)
        .count();
    println!(
        "mzizi-beta: {} pages and assets, {} checks, {fails} failing",
        site.files.len(),
        site.checks.len()
    );
    for c in site.checks.iter().filter(|c| c.outcome == Outcome::Fail) {
        println!("  FAIL {} / {}: {}", c.group, c.name, c.detail);
    }
}

fn check() -> ExitCode {
    let (suites, _) = load_data(&env_or("BETA_DATA", DEFAULT_DATA));
    let site = site::render(build_info(), suites);
    report(&site);
    if site.pages_failed() {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

/// Asks the server on this machine for `/healthz`: the container's health check, with no shell
/// or curl in the image.
fn healthcheck() -> ExitCode {
    let listen = env_or("BETA_LISTEN", DEFAULT_LISTEN);
    let port = listen.rsplit(':').next().unwrap_or("8080");
    let ok = (|| -> std::io::Result<bool> {
        let addr: SocketAddr = format!("127.0.0.1:{port}")
            .parse()
            .map_err(std::io::Error::other)?;
        let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(3))?;
        stream.set_read_timeout(Some(Duration::from_secs(3)))?;
        stream.write_all(b"GET /healthz HTTP/1.0\r\nHost: localhost\r\n\r\n")?;
        let mut reply = String::new();
        stream.read_to_string(&mut reply)?;
        Ok(reply.starts_with("HTTP/1.1 200") || reply.starts_with("HTTP/1.0 200"))
    })()
    .unwrap_or(false);
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn main() -> ExitCode {
    // nosemgrep: rust.lang.security.args.args -- reads this server's own subcommand and flags; argv[0] is skipped and nothing security-relevant depends on it.
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None | Some("serve") => serve(),
        Some("check") => check(),
        Some("healthcheck") => healthcheck(),
        Some("suites") => {
            let flag = |name: &str| {
                args.iter()
                    .position(|a| a == name)
                    .and_then(|i| args.get(i + 1))
                    .map(PathBuf::from)
            };
            match (flag("--registry"), flag("--beta"), flag("--out")) {
                (Some(registry), Some(beta), Some(out)) => {
                    match suites::run(&registry, &beta, &out) {
                        Ok(()) => ExitCode::SUCCESS,
                        Err(e) => {
                            eprintln!("mzizi-beta: {e}");
                            ExitCode::FAILURE
                        }
                    }
                }
                _ => {
                    eprintln!("usage: mzizi-beta suites --registry DIR --beta DIR --out DIR");
                    ExitCode::FAILURE
                }
            }
        }
        Some(other) => {
            eprintln!(
                "mzizi-beta: unknown command {other}; use serve, check, suites or healthcheck"
            );
            ExitCode::FAILURE
        }
    }
}
