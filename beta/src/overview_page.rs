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
        .replace("{{bench-form}}", &format!("{BENCH_FORM}{BENCH_FORM_END}"))
        .replace(
            "{{bench-src}}",
            &format!("{BENCH_SRC}{}{BENCH_SRC_END}", bench_src(&INIT, false)),
        )
        .replace(
            "{{bench-term}}",
            &format!("{BENCH_TERM}{}{BENCH_TERM_END}", bench_term(&INIT)),
        )
        .replace("{{total}}", &total.to_string())
        .replace("{{rust-count}}", &rust_count.to_string())
        .replace("{{cli}}", &cli)
        .replace("{{built-at}}", &e(built_at))
        .replace("{{rust-crates}}", &crates);
    Some(absolute_links(&page, served))
}

// The contract bench. mzizi.dev's script redraws it as a visitor steps a height; the beta's
// server does, from a form: each step button sends the heights and the step, and the server
// answers with the bench redrawn. The page as built (and exported) is mzizi.dev's first paint,
// the unedited file and its real all-pass result, between these markers.
const BENCH_FORM: &str = "<!--bench-form-->";
const BENCH_FORM_END: &str = "<!--/bench-form-->";
const BENCH_SRC: &str = "<!--bench-src-->";
const BENCH_SRC_END: &str = "<!--/bench-src-->";
const BENCH_TERM: &str = "<!--bench-term-->";
const BENCH_TERM_END: &str = "<!--/bench-term-->";

/// `primitives/button.mz`'s sizes, in the file's order, and their heights in it.
pub const SIZES: [&str; 5] = ["default", "sm", "lg", "icon", "icon_sm"];
pub const INIT: [i32; 5] = [56, 48, 56, 56, 48];
/// The height every size is held to: `every button_size height at_least 45`.
const FLOOR: i32 = 45;

/// The contract's clauses that fail for `h`, as `mz contract` reports them: line and message.
/// The same three checks mzizi.dev's script makes, with the messages verbatim.
fn fails(h: &[i32; 5]) -> Vec<(u32, String)> {
    let mut out = Vec::new();
    if let Some(i) = h.iter().position(|v| *v < FLOOR) {
        out.push((
            48,
            format!(
                "`every button_size height at_least 45` does not hold — `{}` is {}, below 45",
                SIZES[i], h[i]
            ),
        ));
    }
    if h[0] != 56 {
        out.push((
            49,
            format!(
                "`button_size.default height is 56` does not hold — it is {}, not 56",
                h[0]
            ),
        ));
    }
    if h[1] != 48 {
        out.push((
            50,
            format!(
                "`button_size.sm height is 48` does not hold — it is {}, not 48",
                h[1]
            ),
        ));
    }
    out
}

fn line(n: &str, html: &str, fail: bool) -> String {
    format!(
        "<div class=\"ln{}\"><b>{n}</b><span>{html}</span></div>",
        if fail { " fail-ln" } else { "" }
    )
}

/// The file view: lines 17 to 23 and 47 to 53. With `interactive`, each height has its step
/// buttons, which send the bench form.
fn bench_src(h: &[i32; 5], interactive: bool) -> String {
    let bad: Vec<u32> = fails(h).iter().map(|(ln, _)| *ln).collect();
    let mut out = line(
        "17",
        "  <span class=\"kw\">enum</span> <span class=\"ty\">button_size</span>",
        false,
    );
    for (i, k) in SIZES.iter().enumerate() {
        let step = |d: i32, sign: &str, label: &str| {
            format!(
                "<button type=\"submit\" form=\"bench-form\" name=\"step\" value=\"{k}:{d}\" aria-label=\"{label} {k} height\">{sign}</button>"
            )
        };
        let (minus, plus) = if interactive {
            (step(-4, "−", "Decrease"), step(4, "+", "Increase"))
        } else {
            (String::new(), String::new())
        };
        out.push_str(&format!(
            "<div class=\"bench-size{}\"><b>{}</b><span>    {:<10}<span class=\"kw\">height</span></span><span class=\"bench-step\">{minus}<output>{}</output>{plus}</span></div>",
            if h[i] < FLOOR { " fail" } else { "" },
            18 + i,
            k,
            h[i]
        ));
    }
    out.push_str(&line("23", "  <span class=\"kw\">end</span>", false));
    out.push_str(&line("&#8942;", "", false));
    out.push_str(&line("47", "  <span class=\"kw\">contract</span>", false));
    for (n, html) in [
        (
            48,
            "    <span class=\"kw\">every</span> <span class=\"ty\">button_size</span> height <span class=\"kw\">at_least</span> <span class=\"num\">45</span>",
        ),
        (
            49,
            "    <span class=\"ty\">button_size</span>.default height <span class=\"kw\">is</span> <span class=\"num\">56</span>",
        ),
        (
            50,
            "    <span class=\"ty\">button_size</span>.sm height <span class=\"kw\">is</span> <span class=\"num\">48</span>",
        ),
        (
            51,
            "    <span class=\"ty\">button_variant</span>.default class <span class=\"kw\">contains</span> \"bg-primary\"",
        ),
        (52, "    slot <span class=\"kw\">is</span> \"button\""),
        (53, "  <span class=\"kw\">end</span>"),
    ] {
        out.push_str(&line(&n.to_string(), html, bad.contains(&n)));
    }
    out
}

/// What `mz contract primitives/button.mz` prints for `h`.
fn bench_term(h: &[i32; 5]) -> String {
    let fails = fails(h);
    let mut out = String::from("<div class=\"cmd\">$ mz contract primitives/button.mz</div>");
    for (ln, msg) in &fails {
        out.push_str(&format!(
            "<div class=\"e\">button.mz:{ln}:5: error [MZ0603] {}</div>",
            msg.replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;")
        ));
    }
    out.push_str(&format!(
        "<div class=\"{}\">mz: {n} errors (0 exact-fixable), 5 contract clauses, {n} failed, 0ms</div>",
        if fails.is_empty() { "ok" } else { "e" },
        n = fails.len()
    ));
    out
}

/// The heights a bench request asks for: each size's height from the query (24 to 80, the
/// file's own where it is missing), then the step, `size:delta` or `reset`, applied.
#[must_use]
pub fn bench_heights(query: &str) -> [i32; 5] {
    let mut h = INIT;
    let mut step = None;
    for pair in query.split('&') {
        let Some((key, value)) = pair.split_once('=') else {
            continue;
        };
        if key == "step" {
            step = Some(value.replace("%3A", ":").replace("%3a", ":"));
        } else if let Some(i) = SIZES.iter().position(|k| *k == key) {
            if let Ok(v) = value.parse::<i32>() {
                h[i] = v.clamp(24, 80);
            }
        }
    }
    match step.as_deref() {
        Some("reset") => h = INIT,
        Some(s) => {
            if let Some((k, d)) = s.split_once(':') {
                if let (Some(i), Ok(d)) = (SIZES.iter().position(|x| *x == k), d.parse::<i32>()) {
                    h[i] = (h[i] + d.clamp(-4, 4)).clamp(24, 80);
                }
            }
        }
        None => {}
    }
    h
}

/// The tab a request asks for: the last `tab=` in the query (a pressed tab comes after the
/// form's own field), as given; the page shows its first tab when it is not one of them.
#[must_use]
pub fn requested_tab(query: &str) -> String {
    query
        .rsplit('&')
        .find_map(|pair| pair.strip_prefix("tab="))
        .unwrap_or("")
        .to_owned()
}

/// The overview as the server sends it: the bench with its step buttons, drawn for `h`, and the
/// tab set showing `tab`. One form carries both, so a step keeps the tab and a tab keeps the
/// heights.
#[must_use]
pub fn with_bench(page: &str, h: &[i32; 5], tab: &str) -> String {
    let page = with_tabs(page, tab);
    let tab = selected_tab(&page);
    let mut form =
        String::from("<form id=\"bench-form\" method=\"get\" action=\"/#bench\" hidden>");
    for (k, v) in SIZES.iter().zip(h) {
        form.push_str(&format!(
            "<input type=\"hidden\" name=\"{k}\" value=\"{v}\">"
        ));
    }
    if !tab.is_empty() {
        form.push_str(&format!(
            "<input type=\"hidden\" name=\"tab\" value=\"{tab}\">"
        ));
    }
    form.push_str("</form>");
    let page = between(&page, BENCH_FORM, BENCH_FORM_END, &form);
    let page = between(&page, BENCH_SRC, BENCH_SRC_END, &bench_src(h, true));
    let page = between(&page, BENCH_TERM, BENCH_TERM_END, &bench_term(h));
    page.replacen(
        "<button class=\"bench-reset\" id=\"bench-reset\" type=\"button\"",
        "<button class=\"bench-reset\" id=\"bench-reset\" type=\"submit\" form=\"bench-form\" name=\"step\" value=\"reset\"",
        1,
    )
}

const TRIGGER: &str = "<button type=\"button\" role=\"tab\" id=\"";
const PANEL: &str = "<div role=\"tabpanel\" id=\"";

/// The tab set with `tab` showing: each tab becomes a button that sends the overview's form,
/// and the panels' `hidden` follows. A tab the page does not have shows the first.
fn with_tabs(page: &str, tab: &str) -> String {
    let values: Vec<&str> = page
        .match_indices(TRIGGER)
        .filter_map(|(i, _)| {
            let rest = &page[i + TRIGGER.len()..];
            let id = &rest[..rest.find('"')?];
            Some(&id[id.find("-tabs-trigger-")? + "-tabs-trigger-".len()..])
        })
        .collect();
    let Some(first) = values.first() else {
        return page.to_owned();
    };
    let tab = if values.contains(&tab) { tab } else { first };
    let (yes, no) = (("true", "0", "active"), ("false", "-1", "inactive"));
    let mut out = String::with_capacity(page.len() + 512);
    let mut rest = page;
    while let Some(start) = [rest.find(TRIGGER), rest.find(PANEL)]
        .into_iter()
        .flatten()
        .min()
    {
        let Some(len) = rest[start..].find('>') else {
            break;
        };
        out.push_str(&rest[..start]);
        let tag = &rest[start..=start + len];
        let on = tag.contains(&format!("-tabs-trigger-{tab}\""))
            || tag.contains(&format!("-tabs-content-{tab}\""));
        let (now, was) = if on { (yes, no) } else { (no, yes) };
        let tag = tag.replace(
            &format!("data-state=\"{}\"", was.2),
            &format!("data-state=\"{}\"", now.2),
        );
        if let Some(id) = tag.strip_prefix(TRIGGER) {
            let id = &id[..id.find('"').unwrap_or(0)];
            let value = id.rsplit("-tabs-trigger-").next().unwrap_or("");
            out.push_str(
                &tag.replacen(
                    "type=\"button\"",
                    &format!(
                        "type=\"submit\" form=\"bench-form\" formaction=\"/#language\" name=\"tab\" value=\"{value}\""
                    ),
                    1,
                )
                .replace(
                    &format!("aria-selected=\"{}\"", was.0),
                    &format!("aria-selected=\"{}\"", now.0),
                )
                .replace(
                    &format!("tabindex=\"{}\"", was.1),
                    &format!("tabindex=\"{}\"", now.1),
                ),
            );
        } else {
            let tag = tag.replace(" hidden=\"\"", "");
            out.push_str(&if on {
                tag
            } else {
                tag.replacen(PANEL, "<div role=\"tabpanel\" hidden=\"\" id=\"", 1)
            });
        }
        rest = &rest[start + len + 1..];
    }
    out.push_str(rest);
    out
}

/// The page with every tab panel shown, for static files, which cannot answer a tab press.
#[must_use]
pub fn every_panel(page: &str) -> String {
    page.replace(
        "data-slot=\"tabs-content\" data-state=\"inactive\"",
        "data-slot=\"tabs-content\" data-state=\"active\"",
    )
    .split(PANEL)
    .enumerate()
    .map(|(i, part)| {
        if i == 0 {
            return part.to_owned();
        }
        let end = part.find('>').unwrap_or(0);
        format!(
            "{PANEL}{}{}",
            part[..end].replace(" hidden=\"\"", ""),
            &part[end..]
        )
    })
    .collect()
}

/// The value of the tab a drawn page shows, or "" where it has no tab set.
fn selected_tab(page: &str) -> String {
    page.match_indices("name=\"tab\" value=\"")
        .find_map(|(i, m)| {
            let tag_end = i + page[i..].find('>')?;
            if !page[i..tag_end].contains("aria-selected=\"true\"") {
                return None;
            }
            let value = &page[i + m.len()..];
            Some(value[..value.find('"')?].to_owned())
        })
        .unwrap_or_default()
}

/// `html` with what lies between `open` and `close` replaced by `inner`.
fn between(html: &str, open: &str, close: &str, inner: &str) -> String {
    match (html.find(open), html.find(close)) {
        (Some(a), Some(b)) if a < b => {
            format!("{}{inner}{}", &html[..a + open.len()], &html[b..])
        }
        _ => html.to_owned(),
    }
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
    fn the_bench_answers_as_mz_contract_does() {
        // The first paint is mzizi.dev's, byte for byte.
        let src = include_str!("../tests/bench-src.html");
        assert_eq!(super::bench_src(&super::INIT, false), src.trim_end());
        assert_eq!(
            super::bench_term(&super::INIT),
            "<div class=\"cmd\">$ mz contract primitives/button.mz</div><div class=\"ok\">mz: 0 errors (0 exact-fixable), 5 contract clauses, 0 failed, 0ms</div>"
        );
        let h = super::bench_heights("default=56&sm=48&lg=56&icon=56&icon_sm=48&step=sm%3A-4");
        assert_eq!(h, [56, 44, 56, 56, 48]);
        let term = super::bench_term(&h);
        assert!(term.contains("button.mz:48:5: error [MZ0603] `every button_size height at_least 45` does not hold — `sm` is 44, below 45"));
        assert!(term.contains("button.mz:50:5: error [MZ0603]"));
        assert!(term.contains("mz: 2 errors (0 exact-fixable), 5 contract clauses, 2 failed, 0ms"));
        assert_eq!(super::bench_heights("step=reset&default=24"), super::INIT);
        assert_eq!(super::bench_heights("default=9999"), [80, 48, 56, 56, 48]);
        let page = super::with_bench(
            "<!--bench-form--><!--/bench-form--><!--bench-src-->x<!--/bench-src--><!--bench-term-->y<!--/bench-term-->",
            &h,
            "",
        );
        assert!(page.contains("value=\"sm:4\""));
        assert!(page.contains("name=\"sm\" value=\"44\""));
        assert!(!page.contains(">x<") && !page.contains(">y<"));
    }

    #[test]
    fn a_tab_press_is_answered_by_the_server() {
        let page = concat!(
            r#"<!--bench-form--><!--/bench-form-->"#,
            r#"<button type="button" role="tab" id="language-tabs-trigger-is" aria-selected="true" tabindex="0" data-slot="tabs-trigger" data-state="active">It is</button>"#,
            r#"<button type="button" role="tab" id="language-tabs-trigger-isnt" aria-selected="false" tabindex="-1" data-slot="tabs-trigger" data-state="inactive">It isn't</button>"#,
            r#"<div role="tabpanel" id="language-tabs-content-is" data-slot="tabs-content" data-state="active">a</div>"#,
            r#"<div role="tabpanel" id="language-tabs-content-isnt" hidden="" data-slot="tabs-content" data-state="inactive">b</div>"#,
        );
        assert_eq!(super::requested_tab("default=56&tab=is&tab=isnt"), "isnt");
        let out = super::with_bench(page, &super::INIT, "isnt");
        assert!(out.contains(r#"<button type="submit" form="bench-form" formaction="/#language" name="tab" value="isnt" role="tab" id="language-tabs-trigger-isnt" aria-selected="true" tabindex="0" data-slot="tabs-trigger" data-state="active">"#), "{out}");
        assert!(out.contains(r#"<div role="tabpanel" hidden="" id="language-tabs-content-is" data-slot="tabs-content" data-state="inactive">"#), "{out}");
        assert!(out.contains(r#"<div role="tabpanel" id="language-tabs-content-isnt" data-slot="tabs-content" data-state="active">"#), "{out}");
        assert!(
            out.contains(r#"<input type="hidden" name="tab" value="isnt">"#),
            "{out}"
        );
        let all = super::every_panel(page);
        assert!(!all.contains("hidden"), "{all}");
        // A tab the page does not have shows the first.
        let out = super::with_bench(page, &super::INIT, "nope");
        assert!(
            out.contains(r#"<input type="hidden" name="tab" value="is">"#),
            "{out}"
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
            "{{bench-src}}",
            "{{bench-term}}",
            "{{bench-form}}",
        ] {
            assert!(super::TEMPLATE.contains(place), "{place}");
        }
    }
}
