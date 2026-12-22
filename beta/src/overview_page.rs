//! mzizi.dev's overview, `/`, served by the beta.
//!
//! The page is mostly fixed prose, so it is held as mzizi.dev renders it (`overview.html`, taken
//! from `src/pages/index.astro` with its data left as places to fill), and this module fills in
//! what mzizi.dev reads at build time: the component counts and the crates from api.mzizi.dev,
//! each crate's state on crates.io, the CLI's version on npm and when they were read. Links to
//! pages the beta does not draw go to mzizi.dev. The body check holds the result against
//! mzizi.dev's own render, so a change to mzizi.dev's page shows up there as a difference.
//!
//! What mzizi.dev's script adds (the contract bench's +/- controls) is left out: the beta runs no
//! script, and the bench without it shows the real file and its real all-pass result.

use serde_json::Value;

use crate::chrome::MZIZI_DEV;
use crate::tokens::e;

const TEMPLATE: &str = include_str!("overview.html");

/// The overview body, or `None` where the API answers are not the shape the page reads.
pub fn body(
    ui: &Value,
    rust: &Value,
    cli: Option<&Value>,
    built_at: &str,
    served: &[&str],
) -> Option<String> {
    let (total, rust_count, crates) = crate::components_page::summary(ui, rust)?;
    let cli = match cli {
        Some(c) if c["state"].as_str() == Some("published") => {
            format!(" {}", e(c["version"].as_str().unwrap_or_default()))
        }
        _ => String::new(),
    };
    let page = TEMPLATE
        .replace("{{total}}", &total.to_string())
        .replace("{{rust-count}}", &rust_count.to_string())
        .replace("{{cli}}", &cli)
        .replace("{{built-at}}", &e(built_at))
        .replace("{{rust-crates}}", &crates);
    Some(absolute_links(&page, served))
}

/// `href="/path"` to mzizi.dev's page where the beta does not serve `/path`.
fn absolute_links(html: &str, served: &[&str]) -> String {
    let mut out = String::with_capacity(html.len() + 2048);
    let mut rest = html;
    while let Some(at) = rest.find("href=\"/") {
        let start = at + "href=\"".len();
        out.push_str(&rest[..start]);
        let end = rest[start..].find('"').map_or(rest.len(), |n| start + n);
        let target = &rest[start..end];
        let path = target.split(['#', '?']).next().unwrap_or(target);
        if !served.contains(&path) {
            out.push_str(MZIZI_DEV);
        }
        out.push_str(target);
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn links_go_to_mzizi_dev_where_the_beta_has_no_page() {
        let html = r#"<a href="/components#roots">a</a><a href="/language">b</a><a href="https://x.dev/">c</a>"#;
        let out = super::absolute_links(html, &["/", "/components"]);
        assert_eq!(
            out,
            r#"<a href="/components#roots">a</a><a href="https://mzizi.dev/language">b</a><a href="https://x.dev/">c</a>"#
        );
    }

    #[test]
    fn the_template_has_every_place_to_fill() {
        for place in [
            "{{total}}",
            "{{rust-count}}",
            "{{cli}}",
            "{{built-at}}",
            "{{rust-crates}}",
        ] {
            assert!(super::TEMPLATE.contains(place), "{place}");
        }
    }
}
