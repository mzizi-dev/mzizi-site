//! mzizi.dev's `/components` body, drawn in Rust from the same API answers.
//!
//! A port of `src/pages/components.astro` and the `RustCrates` component it uses: the same
//! sections in the same order with the same classes. The data is what
//! `scripts/site-assets.sh` saved from `/v1/ui`, `/v1/architecture`, `/v1/rs/<name>` and
//! crates.io when the beta was built. Two things differ by design. The filter box is left out,
//! because mzizi.dev's script shows it and the beta runs no script, so on both sites a reader
//! without that script sees the same page. Links to pages the beta does not draw go to mzizi.dev.

use serde_json::Value;
use std::collections::BTreeMap;

use crate::tokens::{badge, e};

const CANONICAL_BASE: &str = "https://api.mzizi.dev/v1";
const MZIZI_DEV: &str = "https://mzizi.dev";

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

/// A crate's state on crates.io, as the build read it.
fn crate_state(crates: &Value, name: &str) -> (String, String) {
    let c = &crates[name];
    (s(c, "state").to_owned(), s(c, "version").to_owned())
}

/// `RustCrates.astro`: each crate with its components and crates.io state, then the umbrellas.
fn rust_crates(list: &[(String, Vec<String>)], crates: &Value) -> String {
    let mut out = String::from("<ul class=\"crates\">");
    for (name, components) in list {
        let n = components.len();
        let noun = if n == 1 { "component" } else { "components" };
        let (state, version) = crate_state(crates, name);
        let tail = match state.as_str() {
            "published" => format!("on crates.io at <code>{}</code>.", e(&version)),
            "absent" => "not on crates.io yet, so there is no <code>cargo add</code> for it today."
                .to_owned(),
            _ => "crates.io could not be checked when this page was built.".to_owned(),
        };
        out.push_str(&format!(
            "<li><code>{}</code>: {n} {noun}, {tail}</li>",
            e(name)
        ));
    }
    out.push_str("</ul>");
    let (ui_state, ui_v) = crate_state(crates, "mzizi-roots");
    let (sv_state, sv_v) = crate_state(crates, "mzizi-roots-server");
    let (ui, server) = (ui_state == "published", sv_state == "published");
    if ui || server {
        out.push_str("<p class=\"prose\">Or take an umbrella, which re-exports the node crates in one dependency: ");
        if ui {
            out.push_str(&format!(
                "<code>mzizi-roots</code> (<code>{}</code>) for the UI side, the tokens, primitives, brand and shell",
                e(&ui_v)
            ));
        }
        if ui && server {
            out.push_str("; ");
        }
        if server {
            out.push_str(&format!(
                "<code>mzizi-roots-server</code> (<code>{}</code>) for the server side, assurance, fundi, docs and discovery",
                e(&sv_v)
            ));
        }
        out.push_str(".</p>");
    }
    if ui {
        out.push_str("<code class=\"cmd lead\">cargo add mzizi-roots</code>");
    }
    out
}

/// JavaScript's `localeCompare` for registry names: lowercase letters, digits and hyphens,
/// which collate in this order under ICU's root locale as they do byte by byte.
fn by_name(a: &str, b: &str) -> std::cmp::Ordering {
    a.cmp(b)
}

/// What the overview reads from the same answers: the registry's total, how many components
/// have Rust, and the crates list as `RustCrates` draws it.
pub fn summary(ui: &Value, rust: &Value) -> Option<(usize, usize, String)> {
    let items = ui.get("items")?.as_array()?;
    let records = rust.get("rust")?.as_object()?;
    let crates = rust.get("crates")?;
    let total = ui
        .pointer("/meta/registryTotal")
        .and_then(Value::as_u64)
        .unwrap_or(items.len() as u64) as usize;
    let rust_count = items
        .iter()
        .filter(|i| records.get(s(i, "name")).is_some_and(|r| !r.is_null()))
        .count();
    Some((total, rust_count, rust_crates(&crate_list(records), crates)))
}

/// The crates the Rust documents name, largest first, in the API's order of first mention.
fn crate_list(records: &serde_json::Map<String, Value>) -> Vec<(String, Vec<String>)> {
    let mut crate_list: Vec<(String, Vec<String>)> = Vec::new();
    for (name, record) in records {
        let Some(crate_name) = record.pointer("/crate/name").and_then(Value::as_str) else {
            continue;
        };
        match crate_list.iter_mut().find(|(n, _)| n == crate_name) {
            Some((_, list)) => list.push(name.clone()),
            None => crate_list.push((crate_name.to_owned(), vec![name.clone()])),
        }
    }
    crate_list.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then(by_name(&a.0, &b.0)));
    crate_list
}

/// The `/components` body and the page's lede and description, or `None` where the answers
/// are not the shape the page reads.
pub fn body(
    ui: &Value,
    architecture: &Value,
    rust: &Value,
    previews: &Value,
    built_at: &str,
) -> Option<(String, String, String)> {
    let items = ui.get("items")?.as_array()?;
    let total = ui
        .pointer("/meta/registryTotal")
        .and_then(Value::as_u64)
        .unwrap_or(items.len() as u64) as usize;
    if items.len() != total {
        return None;
    }
    let records = rust.get("rust")?.as_object()?;
    let crates = rust.get("crates")?;
    let has_rust = |name: &str| records.get(name).is_some_and(|r| !r.is_null());
    let rust_count = items.iter().filter(|i| has_rust(s(i, "name"))).count();
    let node = |i: &Value| i["node"].as_i64().unwrap_or(0);

    let mut roots: Vec<&Value> = items.iter().filter(|i| has_rust(s(i, "name"))).collect();
    roots.sort_by(|a, b| {
        node(a)
            .cmp(&node(b))
            .then(by_name(s(a, "name"), s(b, "name")))
    });

    let crate_list = crate_list(records);
    let all_published = !crate_list.is_empty()
        && crate_list
            .iter()
            .all(|(n, _)| crate_state(crates, n).0 == "published");

    // Groups by node, in node order; Rust first within each, then by name.
    let mut groups: BTreeMap<i64, (String, Vec<&Value>)> = BTreeMap::new();
    for item in items {
        groups
            .entry(node(item))
            .or_insert_with(|| (s(item, "nodeLabel").to_owned(), Vec::new()))
            .1
            .push(item);
    }
    for (_, list) in groups.values_mut() {
        list.sort_by(|a, b| by_name(s(a, "name"), s(b, "name")));
        list.sort_by_key(|i| !has_rust(s(i, "name")));
    }
    // `/v1/architecture` answers `{ data: { nodes, rungs, strands } }`.
    let architecture = architecture.get("data").unwrap_or(architecture);
    let helix: Vec<&Value> = ["nodes", "rungs"]
        .iter()
        .filter_map(|k| architecture.get(*k).and_then(Value::as_array))
        .flatten()
        .collect();
    let entry = |n: i64| {
        helix
            .iter()
            .rev()
            .find(|h| h["node_number"].as_i64() == Some(n))
            .copied()
    };

    // Types by count, most first; ties keep the order they were first seen.
    let mut type_counts: Vec<(String, usize)> = Vec::new();
    for item in items {
        let t = s(item, "type").trim_start_matches("registry:").to_owned();
        match type_counts.iter_mut().find(|(k, _)| *k == t) {
            Some((_, n)) => *n += 1,
            None => type_counts.push((t, 1)),
        }
    }
    type_counts.sort_by_key(|t| std::cmp::Reverse(t.1));

    let mut b = String::new();
    b.push_str("<section id=\"roots\" class=\"roots split\"><h2>Mzizi Roots: the Rust components</h2><div class=\"split-body\">");
    b.push_str("<p class=\"prose\">Mzizi's own UI and server components for the agentic web, in Rust. Each shares a contract and a token set with its React sibling, not a source file. The Roots components are moving to Mzizi's own <code>render()</code>: twenty-one have it so far (registry 4.87.0). The Roots core no longer depends on Dioxus, and removing it from the rest is ongoing. Nineteen of the components render unstyled from the Roots runtime: alert, app-money, badge, card, chart, docs-shell, map-zoom, markdown-renderer, mzizi-chat-message, mzizi-map-sheet, mzizi-timeline-scrubber, order-summary, payment-method-picker, payment-receipt, payment-status, progress, safe-area-frame, separator and site-icon. They ship structure, state, <code>data-*</code> hooks and ARIA, with no styling: <code>tokens.css</code> holds the values, <code>floor.css</code> the accessibility minimums, and <code>mzizi-theme.css</code> an opt-in look. The button is the first pattern component, in React, Astro and Rust, built with Lightning CSS. They lead here because Rust is where Mzizi's new work goes; the React builds keep working but are deprioritised.</p>");
    let roots_list: String = roots
        .iter()
        .map(|i| {
            format!(
                "<li><a href=\"{MZIZI_DEV}/components/{n}\"><code>{n}</code></a>{}</li>",
                badge(&format!("N{}", node(i)), "outline"),
                n = e(s(i, "name"))
            )
        })
        .collect();
    b.push_str(&format!("<ul class=\"roots-list\">{roots_list}</ul>"));
    b.push_str(&format!(
        "<p class=\"prose\">Each one's source is at <code>{CANONICAL_BASE}/rs/&lt;name&gt;</code> and on its page, and each document names the crate its component ships in:</p>"
    ));
    b.push_str(&rust_crates(&crate_list, crates));
    b.push_str(&format!(
        "<p class=\"prose\"><code>mz add</code>, the installer for every target (React and Rust, and Astro from <code>@nyuchi/mzizi-cli</code> 0.7.0), records the crate instead of copying files{}. See <a href=\"{MZIZI_DEV}/cli#install\">the CLI page</a>.</p></div></section>",
        if all_published { "" } else { ", and refuses while the crate is unpublished" }
    ));

    b.push_str("<section class=\"split\"><h2>Every component</h2><div class=\"split-body\"><p class=\"prose\">One command adds any of them. It writes the Astro or React build that fits your project, or names the crate in a Rust one:</p>");
    b.push_str("<code class=\"cmd lead\">npx @nyuchi/mzizi-cli add <span class=\"flag\">&lt;name&gt;</span></code>");
    let stat = |n: usize, label: &str| {
        format!(
            "<li><span class=\"stat-value\">{n}</span><span class=\"stat-label\">{label}</span></li>"
        )
    };
    let mut stats = stat(total, "Components")
        + &stat(rust_count, "In Rust (Mzizi Roots)")
        + &stat(groups.len(), "Helix positions filled");
    for (t, n) in type_counts.iter().take(3) {
        stats.push_str(&stat(*n, &format!("registry:{}", e(t))));
    }
    b.push_str(&format!("<ul class=\"stats\">{stats}</ul>"));
    b.push_str(&format!(
        "<p class=\"provenance\"><span>Read from <code>{CANONICAL_BASE}/ui</code>, <code>/ui/&lt;name&gt;</code> and <code>/rs/&lt;name&gt;</code> for every component when this page was built, <time datetime=\"{t}\">{t}</time>.</span><a href=\"{CANONICAL_BASE}/ui\">Read the JSON</a></p></div></section>",
        t = e(built_at)
    ));

    let jump: String = groups
        .iter()
        .map(|(n, (label, list))| {
            let title = entry(*n).map_or(label.as_str(), |h| s(h, "title"));
            format!(
                "<li><a href=\"#node-{n}\"><span>N{n} {}</span><b>{}</b></a></li>",
                e(title),
                list.len()
            )
        })
        .collect();
    b.push_str(&finder(total, &type_counts));
    b.push_str(&format!("<ul class=\"jump\">{jump}</ul>"));
    b.push_str(
        "<p class=\"empty\" id=\"empty\" hidden>Nothing matches that. Try a shorter word.</p>",
    );

    for (n, (label, list)) in &groups {
        let h = entry(*n);
        let title = h.map_or(label.as_str(), |h| s(h, "title"));
        b.push_str(&format!(
            "<section class=\"node-block\" id=\"node-{n}\" data-node><div class=\"node-head\"><span class=\"node-n\">N{n}</span><h2>{}</h2>{}<span class=\"count-link\"><a href=\"{MZIZI_DEV}/architecture#n{n}\">what this node is</a></span></div>",
            e(title),
            badge(&format!("{} components", list.len()), "outline"),
        ));
        if let Some(h) = h {
            b.push_str(&format!(
                "<p class=\"node-covenant\"><em>“{}”</em> {}</p>",
                e(s(h, "covenant")),
                e(s(h, "role"))
            ));
        }
        b.push_str("<div class=\"cards\">");
        for item in list {
            let name = s(item, "name");
            let t = s(item, "type").trim_start_matches("registry:");
            let rusty = has_rust(name);
            let preview = if previews
                .pointer("/previews")
                .and_then(|p| p.get(name))
                .and_then(Value::as_bool)
                == Some(true)
                || previews.get(name).and_then(Value::as_bool) == Some(true)
            {
                format!(
                    "<img class=\"component-preview\" src=\"{MZIZI_DEV}/previews/{n}.jpg\" alt=\"{n} rendered in the registry playground\" loading=\"lazy\" width=\"746\" height=\"300\">",
                    n = e(name)
                )
            } else {
                String::new()
            };
            let categories: Vec<String> = item
                .get("categories")
                .and_then(Value::as_array)
                .map(|c| {
                    c.iter()
                        .filter_map(Value::as_str)
                        .map(|c| format!("<li>{}</li>", badge(&e(c), "outline")))
                        .collect()
                })
                .unwrap_or_default();
            let categories = if categories.is_empty() {
                String::new()
            } else {
                format!("<ul class=\"badges\">{}</ul>", categories.concat())
            };
            // The base layer and the theme are a setup, not a component: mz has no installer for them.
            let install = if t == "base" || t == "theme" {
                format!("npx shadcn@latest add {CANONICAL_BASE}/ui/{}", e(name))
            } else {
                format!("npx @nyuchi/mzizi-cli add {}", e(name))
            };
            b.push_str(&format!(
                "<article class=\"component\" data-component data-type=\"{t}\"{}>{preview}<header><h3><a href=\"{MZIZI_DEV}/components/{n}\">{n}</a><span class=\"title\">{}</span></h3>{}{}</header><p>{}</p>{categories}<code class=\"cmd\">{install}</code></article>",
                if rusty { " data-rust=\"1\"" } else { "" },
                e(s(item, "title")),
                if rusty { badge("Rust", "info") } else { String::new() },
                badge(&e(t), "default"),
                e(s(item, "description")),
                t = e(t),
                n = e(name),
            ));
        }
        b.push_str("</div></section>");
    }

    b.push_str("<div data-slot=\"separator\" data-orientation=\"horizontal\" role=\"none\" class=\"shrink-0 bg-border h-px w-full my-12\"></div>");
    b.push_str(&format!(
        "<section class=\"split\"><h2>Reading this as a machine</h2><div class=\"split-body\"><div class=\"prose\"><p>The same components are served as JSON at <code>{CANONICAL_BASE}/ui</code> — one item per component, eleven fields each — and a single component at <code>{CANONICAL_BASE}/ui/&lt;name&gt;</code>. An agent should read that rather than this page. There is also an MCP server at <a href=\"https://mcp.mzizi.dev/mcp\">mcp.mzizi.dev/mcp</a> that returns a component as one whole document instead of several calls, Rust first: where there is a Mzizi Roots implementation, it leads with the crate, the contract and the <code>.rs</code> source, and the React build follows. Each component's Rust implementation, where there is one, is at <code>{CANONICAL_BASE}/rs/&lt;name&gt;</code>.</p></div></div></section>"
    ));

    let lede = format!(
        "Built to support the language, as its UI layer: {rust_count} components in Rust as Mzizi Roots, and {total} in the registry, each with a React reference build. The benchmark's public UI tasks are drawn from them."
    );
    let description = format!(
        "All {total} Mzizi components, Rust (Mzizi Roots) first, grouped by DNA node, each with its own page, source and install path."
    );
    Some((b, lede, description))
}

/// The filter box, as mzizi.dev draws it, but a form: the beta runs no script, so the Rust server
/// filters the page when the form is sent (`/components?q=&type=`), and `filter` below does it.
/// The hidden field keeps the chosen type when the text box is sent with Enter, and the first,
/// visually hidden button is the one Enter presses, so Enter never resets the type to All.
fn finder(total: usize, type_counts: &[(String, usize)]) -> String {
    let button = |value: &str, label: &str, pressed: bool| {
        format!(
            "<li><button type=\"submit\" data-slot=\"button\" name=\"type\" value=\"{}\" aria-pressed=\"{pressed}\">{}</button></li>",
            e(value),
            e(label)
        )
    };
    let mut filters = button("", "All", true) + &button(RUST, "Rust (Roots)", false);
    for (t, _) in type_counts {
        filters.push_str(&button(t, t, false));
    }
    format!(
        "<form class=\"finder\" id=\"finder\" method=\"get\" action=\"/components\"><div class=\"finder-row\"><label class=\"visually-hidden\" for=\"q\">Filter components</label><input id=\"q\" name=\"q\" type=\"search\" autocomplete=\"off\" value=\"\" placeholder=\"Filter {total} components by name, description or category…\"><input type=\"hidden\" name=\"type\" value=\"\"><button type=\"submit\" data-slot=\"button\" class=\"visually-hidden\">Filter</button><ul class=\"filters\" id=\"filters\">{filters}</ul></div><p class=\"finder-count\" id=\"finder-count\" aria-live=\"polite\"></p></form>"
    )
}

/// The type value that picks the components with a Rust implementation.
const RUST: &str = "rust";

/// The filter box's markup, for stripping it where only mzizi.dev's look counts.
pub const FINDER_OPEN: &str = "<form class=\"finder\"";

/// The rendered components page with the cards that do not match `query` and `kind` hidden, as
/// mzizi.dev's script hides them: a card matches when its type is `kind` (or it has Rust, for
/// `rust`, or `kind` is empty) and its text holds `query`, ignoring case. A node with no card
/// left is hidden too, and the box shows what was asked and how many match.
#[must_use]
pub fn filter(page: &str, query: &str, kind: &str) -> String {
    let query = query.trim().to_lowercase();
    if query.is_empty() && kind.is_empty() {
        return page.to_owned();
    }
    const CARD: &str = "<article class=\"component\" data-component";
    let mut out = String::with_capacity(page.len() + 4096);
    let (mut total, mut shown, mut rest) = (0, 0, page);
    while let Some(at) = rest.find(CARD) {
        let end = rest[at..]
            .find("</article>")
            .map_or(rest.len(), |n| at + n + "</article>".len());
        let card = &rest[at..end];
        total += 1;
        let card_type = card
            .split("data-type=\"")
            .nth(1)
            .and_then(|t| t.split('"').next())
            .unwrap_or("");
        let fits = match kind {
            "" => true,
            RUST => card.contains("data-rust=\"1\""),
            k => card_type == e(k),
        } && (query.is_empty() || text_of(card).contains(&query));
        out.push_str(&rest[..at]);
        if fits {
            shown += 1;
            out.push_str(card);
        } else {
            out.push_str("<article hidden");
            out.push_str(&card["<article".len()..]);
        }
        rest = &rest[end..];
    }
    out.push_str(rest);

    // A node whose cards are all hidden goes too.
    const NODE: &str = "<section class=\"node-block\"";
    let mut page = String::with_capacity(out.len());
    let mut rest = out.as_str();
    while let Some(at) = rest.find(NODE) {
        let end = rest[at..]
            .find("</section>")
            .map_or(rest.len(), |n| at + n + "</section>".len());
        let node = &rest[at..end];
        page.push_str(&rest[..at]);
        if node.contains(CARD) {
            page.push_str(node);
        } else {
            page.push_str("<section hidden");
            page.push_str(&node["<section".len()..]);
        }
        rest = &rest[end..];
    }
    page.push_str(rest);

    let count = format!("{shown} of {total} components match");
    let mut page = page
        .replacen(
            "name=\"q\" type=\"search\" autocomplete=\"off\" value=\"\"",
            &format!(
                "name=\"q\" type=\"search\" autocomplete=\"off\" value=\"{}\"",
                e(query.as_str())
            ),
            1,
        )
        .replacen(
            "<input type=\"hidden\" name=\"type\" value=\"\">",
            &format!(
                "<input type=\"hidden\" name=\"type\" value=\"{}\">",
                e(kind)
            ),
            1,
        )
        .replacen(
            "id=\"finder-count\" aria-live=\"polite\"></p>",
            &format!("id=\"finder-count\" aria-live=\"polite\">{count}</p>"),
            1,
        );
    if !kind.is_empty() {
        let pressed = format!("name=\"type\" value=\"{}\" aria-pressed=\"false\"", e(kind));
        if page.contains(&pressed) {
            page = page
                .replacen(
                    "name=\"type\" value=\"\" aria-pressed=\"true\"",
                    "name=\"type\" value=\"\" aria-pressed=\"false\"",
                    1,
                )
                .replacen(
                    &pressed,
                    &format!("name=\"type\" value=\"{}\" aria-pressed=\"true\"", e(kind)),
                    1,
                );
        }
    }
    if shown == 0 {
        page = page.replacen("id=\"empty\" hidden>", "id=\"empty\">", 1);
    }
    page
}

/// A card's text, lower-cased, as `textContent` reads it.
fn text_of(html: &str) -> String {
    let mut text = String::with_capacity(html.len());
    let mut in_tag = false;
    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            c if !in_tag => text.push(c),
            _ => {}
        }
    }
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
        .to_lowercase()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    #[test]
    fn draws_the_page_rust_first() {
        let item = |n: &str, node: i64| json!({"name": n, "type": "registry:ui", "title": n, "description": "D", "categories": ["forms"], "node": node, "nodeLabel": "Primitives"});
        let ui =
            json!({"items": [item("button", 2), item("alert", 2)], "meta": {"registryTotal": 2}});
        let arch = json!({"nodes": [{"node_number": 2, "title": "Primitives", "covenant": "C", "role": "R"}], "rungs": []});
        let rust = json!({"rust": {"alert": null, "button": {"crate": {"name": "mzizi-ui"}}}, "crates": {"mzizi-ui": {"state": "absent"}}});
        let (body, lede, _) = super::body(&ui, &arch, &rust, &json!({}), "t").expect("a page");
        assert!(lede.contains("1 components in Rust"));
        let (b, a) = (
            body.find("data-rust=\"1\"").unwrap(),
            body.find(">alert</a>").unwrap(),
        );
        assert!(b < a, "the Rust component leads its node");
        assert!(body.contains("not on crates.io yet"));
        assert!(body.contains(", and refuses while the crate is unpublished"));

        let rust_only = super::filter(&body, "", "rust");
        assert!(rust_only.contains("<article hidden class=\"component\""));
        assert!(rust_only.contains("1 of 2 components match"));
        assert!(rust_only.contains("value=\"rust\" aria-pressed=\"true\""));
        let none = super::filter(&body, "no such thing", "");
        assert!(none.contains("0 of 2 components match"));
        assert!(none.contains("<section hidden class=\"node-block\""));
        assert!(none.contains("id=\"empty\">"));
        assert_eq!(super::filter(&body, "  ", ""), body);
    }
}
