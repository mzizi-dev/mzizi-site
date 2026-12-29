//! `mzizi-beta`: beta.mzizi.dev, a native Rust server.
//!
//! ```text
//! mzizi-beta [serve]                         serve on $BETA_LISTEN (default 0.0.0.0:8080)
//! mzizi-beta check                           render every page, print the checks, fail on a page
//!                                            or on a difference from mzizi.dev's chrome
//! mzizi-beta suites --registry DIR --beta DIR --out DIR
//!                                            run the test suites and record them (image build)
//! mzizi-beta healthcheck                     ask the running server for /healthz (container)
//! mzizi-beta export DIR                      write every page and file to DIR, for static hosting
//! ```
//!
//! The server reads the suites' results from `$BETA_DATA` (default `/srv/beta`) when it starts,
//! and mzizi.dev's stylesheet and reference pages from `$BETA_DATA/site` (written by
//! `scripts/site-assets.sh`). It refuses to start if a page fails the shell or identity checks.

mod checks;
mod chrome;
mod components_page;
mod css;
mod icons;
mod overview_page;
mod server;
mod site;
mod suites;
mod tokens;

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

/// mzizi.dev's stylesheet and its reference pages, from `$BETA_DATA/site`.
fn load_site_assets(dir: &str) -> site::SiteAssets {
    let dir = PathBuf::from(dir).join("site");
    let css = fs::read_to_string(dir.join("site.css")).unwrap_or_default();
    if css.is_empty() {
        eprintln!(
            "mzizi-beta: no site.css in {}: run scripts/site-assets.sh; pages will be unstyled",
            dir.display()
        );
    }
    let mut reference = Vec::new();
    if let Ok(entries) = fs::read_dir(dir.join("reference")) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if let (Some(stem), Ok(html)) =
                (name.strip_suffix(".html"), fs::read_to_string(entry.path()))
            {
                reference.push((stem.to_owned(), html));
            }
        }
    }
    reference.sort();
    let mut api = Vec::new();
    if let Ok(entries) = fs::read_dir(dir.join("api")) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if let (Some(stem), Ok(json)) =
                (name.strip_suffix(".json"), fs::read_to_string(entry.path()))
            {
                api.push((stem.to_owned(), json));
            }
        }
    }
    api.sort();
    let api_read_at = fs::read_to_string(dir.join("api").join("read-at.txt"))
        .unwrap_or_default()
        .trim()
        .to_owned();
    let pages_css = fs::read_to_string(dir.join("pages.css")).unwrap_or_default();
    site::SiteAssets {
        pages_css,
        css,
        reference,
        api,
        api_read_at,
    }
}

fn render_all() -> (site::Rendered, BTreeMap<String, Vec<u8>>) {
    let data = env_or("BETA_DATA", DEFAULT_DATA);
    let (suites, logs) = load_data(&data);
    let assets = load_site_assets(&data);
    (site::render(build_info(), suites, &assets), logs)
}

/// Writes every page and file to `dir` for static hosting: `/` as `index.html`, a page such as
/// `/components` as `components.html`, the 404 page as `404.html`, and `/search` as the index of
/// every page (a static host cannot answer a query).
fn export(dir: &str) -> ExitCode {
    let (site, logs) = render_all();
    report(&site);
    if site.pages_failed() {
        return ExitCode::FAILURE;
    }
    let root = PathBuf::from(dir);
    let write = |path: &str, body: &[u8]| -> std::io::Result<()> {
        let relative = match path {
            "/" => "index.html".to_owned(),
            p if p.contains('.') || p.starts_with("/_") => p.trim_start_matches('/').to_owned(),
            p => format!("{}.html", p.trim_start_matches('/')),
        };
        let target = root.join(relative);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(target, body)
    };
    let mut result = Ok(());
    for (path, asset) in &site.files {
        // Static files cannot answer the components filter, so the box stays out of them rather
        // than sit there doing nothing. The container serves it.
        if path == "/components" {
            let page = String::from_utf8_lossy(&asset.body);
            if let Some(at) = page.find(components_page::FINDER_OPEN) {
                if let Some(end) = page[at..].find("</form>") {
                    let without = format!("{}{}", &page[..at], &page[at + end + "</form>".len()..]);
                    result = result.and(write(path, without.as_bytes()));
                    continue;
                }
            }
        }
        // Nor can they switch the overview's tabs: every panel shows, as on mzizi.dev with
        // scripts off, and beta.css drops the tab list.
        if path == "/" {
            let page = String::from_utf8_lossy(&asset.body);
            let all = overview_page::every_panel(&page);
            result = result.and(write(path, all.as_bytes()));
            continue;
        }
        result = result.and(write(path, &asset.body));
    }
    for (path, body) in &logs {
        result = result.and(write(path, body));
    }
    // The same headers the server sends, for a static host that reads `_headers`.
    let headers = "/*\n  X-Robots-Tag: noindex, nofollow\n  X-Content-Type-Options: nosniff\n  Referrer-Policy: strict-origin-when-cross-origin\n  Permissions-Policy: camera=(), microphone=(), geolocation=(), payment=()\n  Content-Security-Policy: default-src 'none'; style-src 'self' https://fonts.googleapis.com; style-src-attr 'unsafe-inline'; font-src https://fonts.gstatic.com; img-src 'self' https://mzizi.dev; base-uri 'none'; form-action 'self'; frame-ancestors 'none'\n";
    result = result
        .and(write("/_headers", headers.as_bytes()))
        .and(write("/404.html", &site.not_found.body))
        .and(write("/search", site.search("").as_bytes()));
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("mzizi-beta: export: {e}");
            ExitCode::FAILURE
        }
    }
}

fn serve() -> ExitCode {
    let (site, logs) = render_all();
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
    let (site, _) = render_all();
    report(&site);
    let drifted = site
        .checks
        .iter()
        .any(|c| c.group == "Same as mzizi.dev" && c.outcome == Outcome::Fail);
    if site.pages_failed() || drifted {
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
        Some("export") => match args.get(1) {
            Some(dir) => export(dir),
            None => {
                eprintln!("usage: mzizi-beta export DIR");
                ExitCode::FAILURE
            }
        },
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
                "mzizi-beta: unknown command {other}; use serve, check, export, suites or healthcheck"
            );
            ExitCode::FAILURE
        }
    }
}
