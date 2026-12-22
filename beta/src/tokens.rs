//! mzizi.dev's `/tokens` body, drawn in Rust from the same `/v1/brand` answer.
//!
//! A port of `src/pages/tokens.astro`: the same sections, in the same order, with the same
//! classes, so `site.css` styles both alike. The data is what `scripts/site-assets.sh` saved
//! from the API when the beta was built; `mzizi-beta check` holds this page against the one
//! mzizi.dev's own build rendered from that same answer.

use serde_json::Value;

/// The API origin the page names, as mzizi.dev's page does.
const CANONICAL_BASE: &str = "https://api.mzizi.dev/v1";

/// HTML text and attribute escaping.
pub fn e(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn arr<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    v.get(key)
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

/// Black or white, whichever reads on `hex`: WCAG 2.x relative luminance, as mzizi.dev's
/// `readableInk` computes it.
fn readable_ink(hex: &str) -> &'static str {
    let value = hex.trim_start_matches('#');
    let full: String = if value.len() == 3 {
        value.chars().flat_map(|c| [c, c]).collect()
    } else {
        value.to_string()
    };
    let channel = |offset: usize| {
        let srgb = u8::from_str_radix(&full[offset..offset + 2], 16).unwrap_or(0) as f64 / 255.0;
        if srgb <= 0.04045 {
            srgb / 12.92
        } else {
            ((srgb + 0.055) / 1.055).powf(2.4)
        }
    };
    let luminance = 0.2126 * channel(0) + 0.7152 * channel(2) + 0.0722 * channel(4);
    if luminance > 0.179 { "black" } else { "white" }
}

fn is_hex(value: &str) -> bool {
    let h = value.strip_prefix('#').unwrap_or("");
    (h.len() == 3 || h.len() == 6) && h.chars().all(|c| c.is_ascii_hexdigit())
}

/// The ink a swatch's label takes, as the page's `inkFor` decides it.
fn ink_for(value: &str) -> String {
    if is_hex(value) {
        return readable_ink(value).to_string();
    }
    if let Some(inner) = value
        .strip_prefix("rgba(")
        .and_then(|v| v.strip_suffix(')'))
    {
        let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
        if parts.len() == 4 {
            let rgb: Option<Vec<u8>> = parts[..3].iter().map(|p| p.parse().ok()).collect();
            let alpha: Option<f64> = parts[3].parse().ok();
            if let (Some(rgb), Some(alpha)) = (rgb, alpha) {
                if alpha >= 0.5 {
                    let hex = format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]);
                    return readable_ink(&hex).to_string();
                }
            }
        }
    }
    "var(--foreground)".to_string()
}

fn paint(value: &str) -> String {
    e(&format!(
        "--swatch: {value}; --swatch-ink: {}",
        ink_for(value)
    ))
}

fn swatch(label: &str, value: &str) -> String {
    format!(
        "<div class=\"swatch\" style=\"{}\"><b>{label}</b>{}</div>",
        paint(value),
        e(value)
    )
}

fn prose(inner: &str) -> String {
    format!("<div class=\"prose\"><p>{inner}</p></div>")
}

/// A section in mzizi.dev's split layout: the heading in a narrow column, the content beside it.
fn open_split(id: &str, title: &str) -> String {
    format!("<section class=\"split\"><h2 id=\"{id}\">{title}</h2><div class=\"split-body\">")
}

const CLOSE: &str = "</div></section>";

fn separator() -> &'static str {
    "<div data-slot=\"separator\" data-orientation=\"horizontal\" role=\"none\" class=\"shrink-0 bg-border h-px w-full my-12\"></div>"
}

fn family(f: &Value) -> String {
    let mut prose_rows = String::new();
    for (key, label) in [
        ("symbolism", "Means"),
        ("origin", "From"),
        ("usage", "Used for"),
    ] {
        let value = s(f, key);
        if !value.is_empty() {
            prose_rows.push_str(&format!("<dt>{label}</dt><dd>{}</dd>", e(value)));
        }
    }
    let prose_block = if prose_rows.is_empty() {
        "<p class=\"count-link\">No origin or symbolism recorded for this family yet.</p>"
            .to_string()
    } else {
        format!("<dl>{prose_rows}</dl>")
    };
    let (cl, cd) = (s(f, "containerLight"), s(f, "containerDark"));
    let containers = if !cl.is_empty() && !cd.is_empty() {
        format!(
            "<div class=\"pair sub\">{}{}</div>",
            swatch("Container", cl),
            swatch("Container", cd)
        )
    } else {
        String::new()
    };
    format!(
        "<li class=\"family\"><div class=\"pair\">{}{}</div><div class=\"family-body\"><h3>{} <code>{}</code></h3>{prose_block}{containers}</div></li>",
        swatch("Light", s(f, "lightHex")),
        swatch("Dark", s(f, "darkHex")),
        e(s(f, "name")),
        e(s(f, "cssVar")),
    )
}

fn ladder(tokens: &[Value]) -> String {
    let items: String = tokens
        .iter()
        .map(|t| {
            let (light, dark) = (s(t, "light"), s(t, "dark"));
            format!(
                "<li class=\"ladder-item\"><div class=\"pair\"><div style=\"{}\">{}</div><div style=\"{}\">{}</div></div><div class=\"meta\"><strong>{}</strong><span>{}</span></div></li>",
                paint(light),
                e(light),
                paint(dark),
                e(dark),
                e(s(t, "name")),
                e(s(t, "usage"))
            )
        })
        .collect();
    format!("<ul class=\"ladder\">{items}</ul>")
}

/// The size roles the page tabulates, in its order: `[token, label]`.
const SIZE_ROLES: [(&str, &str); 12] = [
    ("target-floor", "Touch floor"),
    ("size-touch", "Touch target"),
    ("size-control", "Control"),
    ("size-control-sm", "Control, small"),
    ("size-control-lg", "Control, large"),
    ("size-control-icon", "Icon button"),
    ("size-field", "Input"),
    ("fs-h1", "Heading 1"),
    ("fs-h2", "Heading 2"),
    ("fs-body", "Body text"),
    ("fs-small", "Small text"),
    ("fs-caption", "Caption"),
];

/// One screen class of the registry's sizes, as mzizi.dev's `parseSizeLayers` reads them.
pub struct SizeLayer {
    pub id: &'static str,
    pub label: &'static str,
    pub query: Option<String>,
    pub px: Vec<(String, f64)>,
}

impl SizeLayer {
    fn get(&self, token: &str) -> Option<f64> {
        self.px.iter().find(|(k, _)| k == token).map(|(_, v)| *v)
    }
}

/// `--name: 1.25rem` and `--name: 20px` declarations in `block`, the size roles only, first wins.
fn declarations(block: &str) -> Vec<(String, f64)> {
    let mut found: Vec<(String, f64)> = Vec::new();
    for line in block.lines() {
        let line = line.trim();
        let Some(rest) = line.strip_prefix("--") else {
            continue;
        };
        let Some((name, value)) = rest.split_once(':') else {
            continue;
        };
        if !SIZE_ROLES.iter().any(|(t, _)| *t == name) || found.iter().any(|(k, _)| k == name) {
            continue;
        }
        let value = value.trim();
        let digits: String = value
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect();
        let unit = &value[digits.len()..];
        let Ok(number) = digits.parse::<f64>() else {
            continue;
        };
        let factor = if unit.starts_with("rem") {
            16.0
        } else if unit.starts_with("px") {
            1.0
        } else {
            continue;
        };
        found.push((name.to_string(), (number * factor * 100.0).round() / 100.0));
    }
    found
}

/// `@media (...) { :root { ... } }` blocks: (query, body).
fn media_roots(css: &str) -> Vec<(String, String, std::ops::Range<usize>)> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(at) = css[from..].find("@media") {
        let start = from + at;
        let Some(open) = css[start..].find('{') else {
            break;
        };
        let query = css[start + 6..start + open].trim().to_string();
        let after = start + open + 1;
        let rest = &css[after..];
        let trimmed = rest.trim_start();
        if let Some(root_body) = trimmed.strip_prefix(":root") {
            let root_body = root_body.trim_start();
            if let Some(inner) = root_body.strip_prefix('{') {
                if let Some(close) = inner.find('}') {
                    let body = inner[..close].to_string();
                    let after_inner = &inner[close + 1..];
                    if let Some(outer) = after_inner.find('}') {
                        if after_inner[..outer].trim().is_empty() {
                            let consumed = css.len() - after_inner.len() + outer + 1;
                            out.push((query, body, start..consumed));
                            from = consumed;
                            continue;
                        }
                    }
                }
            }
        }
        from = after;
    }
    out
}

/// The registry's sizes by screen class, from `mzizi-tokens-globals`' stylesheet.
pub fn size_layers(css: &str) -> Option<Vec<SizeLayer>> {
    let blocks = media_roots(css);
    let mut base = css.to_string();
    for (_, _, range) in blocks.iter().rev() {
        base.replace_range(range.clone(), "");
    }
    // The legacy alias block is not part of the phone layer.
    while let Some(at) = base.find(":root[data-mzizi-sizes=\"legacy\"]") {
        let end = base[at..]
            .find('}')
            .map(|i| at + i + 1)
            .unwrap_or(base.len());
        base.replace_range(at..end, "");
    }
    let phone = declarations(&base);
    if !phone.iter().any(|(k, _)| k == "size-touch") {
        return None;
    }
    let merge = |below: &[(String, f64)], over: Vec<(String, f64)>| {
        let mut merged: Vec<(String, f64)> = below.to_vec();
        for (k, v) in over {
            match merged.iter_mut().find(|(m, _)| *m == k) {
                Some(slot) => slot.1 = v,
                None => merged.push((k, v)),
            }
        }
        merged
    };
    let mut layers = vec![SizeLayer {
        id: "phone",
        label: "Phone",
        query: None,
        px: phone,
    }];
    if let Some((q, body, _)) = blocks
        .iter()
        .find(|(q, _, _)| !q.contains("pointer") && q.replace(' ', "").contains("min-width:48rem"))
    {
        let px = merge(&layers[0].px, declarations(body));
        layers.push(SizeLayer {
            id: "tablet",
            label: "Tablet",
            query: Some(q.clone()),
            px,
        });
    }
    if let Some((q, body, _)) = blocks.iter().find(|(q, _, _)| {
        let q = q.replace(' ', "");
        q.contains("pointer:fine") && q.contains("hover:hover")
    }) {
        let below = &layers[layers.len() - 1].px;
        let px = merge(below, declarations(body));
        layers.push(SizeLayer {
            id: "desktop",
            label: "Desktop",
            query: Some(q.clone()),
            px,
        });
    }
    Some(layers)
}

/// JavaScript's `toFixed(2)`: halves round away from zero, as the reference page rounds them.
fn to_fixed_2(v: f64) -> String {
    format!("{:.2}", (v * 100.0).round() / 100.0)
}

fn fmt_num(v: f64) -> String {
    if v.fract() == 0.0 {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}

fn num(v: &Value) -> String {
    match v {
        Value::Number(n) => n.as_f64().map(fmt_num).unwrap_or_else(|| n.to_string()),
        Value::String(s) => s.clone(),
        _ => String::new(),
    }
}

/// The `/tokens` body, or `None` where the brand answer is not the shape the page reads.
pub fn body(brand: &Value, layers: &[SizeLayer], built_at: &str) -> Option<String> {
    let collections = [
        (
            "minerals",
            "Seven African Minerals",
            "The brand palette. Every mineral is named for something mined on this continent and carries one meaning the design system spends everywhere — cobalt is knowledge, gold is value, terracotta is community.",
        ),
        (
            "heritage",
            "Seven Heritage tones",
            "Atmospheric anchors rather than brand marks. Heritage tones set mood and surface — dusk, dust, river, fire — and are drawn from craft and landscape rather than from geology.",
        ),
        (
            "experimental",
            "Seven Experimental",
            "A seven-point hue wheel under evaluation, served with its container and on-container steps but without the origin-and-symbolism prose the other fourteen carry. They are in the palette; they are not yet spoken for.",
        ),
    ];
    let family_count: usize = collections
        .iter()
        .map(|(id, _, _)| arr(brand, id).len())
        .sum();
    // mzizi.dev's partial-palette guard: twenty-one families or no page.
    if family_count != 21 {
        return None;
    }
    let backgrounds = arr(brand, "backgrounds");
    let semantic = arr(brand, "semanticColors");
    let typography = brand.get("typography")?;
    let scale = arr(typography, "scale");
    let spacing = arr(brand, "spacing");
    let acc = brand.get("accessibility")?;
    let dense = layers.len() > 1;
    let desktop = layers.iter().find(|l| l.id == "desktop");
    let mut b = String::new();

    let stat = |n: usize, label: &str| {
        format!(
            "<li><span class=\"stat-value\">{n}</span><span class=\"stat-label\">{label}</span></li>"
        )
    };
    b.push_str(&format!(
        "<ul class=\"stats\">{}{}{}{}{}</ul>",
        stat(family_count, "Colour families"),
        stat(backgrounds.len(), "Surfaces"),
        stat(semantic.len(), "Semantic roles"),
        stat(scale.len(), "Type steps"),
        stat(spacing.len(), "Spacing steps"),
    ));
    b.push_str(&format!(
        "<p class=\"provenance\"><span>Read from <code>{CANONICAL_BASE}/brand</code> when this page was built, <time datetime=\"{t}\">{t}</time> — brand system v{}, last changed {}.</span><a href=\"{CANONICAL_BASE}/brand\">Read the JSON</a></p>",
        e(s(brand, "version")),
        e(s(brand, "lastUpdated")),
        t = e(built_at),
    ));

    for (id, title, blurb) in collections {
        let families: String = arr(brand, id).iter().map(family).collect();
        b.push_str(&format!(
            "<section class=\"split\"><h2 id=\"{id}\">{title}</h2><div class=\"split-body\">{}<ul class=\"families\">{families}</ul></div></section>",
            prose(&e(blurb))
        ));
    }

    b.push_str(separator());
    b.push_str(&open_split("surfaces", "The surface ladder"));
    b.push_str(&prose(
        "Ambient to elevated: what a page sits on, what a card sits on, what a menu floats above, and what a modal darkens behind it. This page is painted with these exact values — the body is <code>base</code>, every card is <code>surface</code>, every inset is <code>container</code>.",
    ));
    b.push_str(&ladder(backgrounds));
    b.push_str(CLOSE);

    b.push_str(&open_split("semantic", "Semantic roles"));
    b.push_str(&prose(
        "The roles, not the pigments. A component asks for <code>--destructive</code> or <code>--ring</code>; which mineral answers is a decision that lives at node N1 and nowhere else. The ladder below is what <code>/v1/brand</code> publishes, and its <code>--primary</code> is still tanzanite. The registry's default stylesheet, <code>mzizi-tokens-globals.css</code>, resolves <code>--primary</code> per brand, and its default brand is Mzizi, so <code>--primary</code> is <code>var(--heritage-hematite-aa)</code>: hematite, Mzizi's brand mineral by the owner's decision of 30 September 2026. This site wears hematite through <code>@bundu/ui</code>'s <code>brand-mzizi.css</code>, which sets both <code>--primary</code> and <code>--ring</code> to <code>--color-hematite</code>. Cobalt stays reserved for links and information — the palette says so itself.",
    ));
    b.push_str(&ladder(semantic));
    b.push_str(CLOSE);

    b.push_str(separator());
    b.push_str(&open_split("typography", "Typography"));
    b.push_str(&prose(
        "Three families, chosen for language coverage before looks: Noto carries the diacritics African languages need, which a display face picked for its lowercase <em>g</em> does not.",
    ));
    let mut fonts = String::new();
    if let Some(map) = typography.get("fonts").and_then(Value::as_object) {
        for (role, font) in map {
            fonts.push_str(&format!(
                "<li class=\"ladder-item\"><div class=\"meta\"><strong style=\"font-family: var(--font-{r}); font-size: var(--text-h5);\">{}</strong><span>{r} · {}. {}.</span></div></li>",
                e(s(font, "family")),
                e(s(font, "usage")),
                e(s(font, "reason")),
                r = e(role),
            ));
        }
    }
    b.push_str(&format!("<ul class=\"ladder\">{fonts}</ul>"));
    let specimens: String = scale
        .iter()
        .map(|step| {
            format!(
                "<li class=\"specimen\"><span class=\"sample\" style=\"font-family: var(--font-{f}); font-size: min({px}px, 11vw); line-height: {lh}; font-weight: {w};\">{} — Ndiri nekuti tiri</span><span class=\"spec\">{px}px · {} · weight {w} · line-height {lh} · {f} — {}</span></li>",
                e(s(step, "name")),
                e(s(step, "sizeRem")),
                e(s(step, "usage")),
                f = e(s(step, "font")),
                px = num(&step["sizePx"]),
                lh = e(&num(&step["lineHeight"])),
                w = num(&step["weight"]),
            )
        })
        .collect();
    b.push_str(&format!("<ul class=\"specimens\">{specimens}</ul>"));
    b.push_str(CLOSE);

    b.push_str(&open_split("spacing", "Spacing"));
    b.push_str(&prose("Drawn to scale. The bar is the value."));
    let max_space = spacing
        .iter()
        .filter_map(|st| st["px"].as_f64())
        .fold(0.0_f64, f64::max);
    let steps: String = spacing
        .iter()
        .map(|st| {
            let px = st["px"].as_f64().unwrap_or(0.0);
            let w = if max_space > 0.0 { px / max_space * 100.0 } else { 0.0 };
            format!(
                "<li class=\"step\"><span><span class=\"name\">{}</span><span class=\"val\">{}px · {}</span></span><span><span class=\"bar\" style=\"--w: {}%\"></span><span class=\"val\">{}</span></span></li>",
                e(s(st, "name")),
                num(&st["px"]),
                e(s(st, "rem")),
                to_fixed_2(w),
                e(s(st, "usage")),
            )
        })
        .collect();
    b.push_str(&format!("<ul class=\"steps\">{steps}</ul>"));
    b.push_str(CLOSE);

    b.push_str(&open_split("spacing-floor", "Spacing floor"));
    b.push_str(&prose(
        "The minimums no component, brand or density setting may go under, even one that sets no padding at all. They are numbers the registry publishes, and this page prints them as the API serves them.",
    ));
    let floor_rows = [
        (
            "Inset",
            "minInset",
            "px",
            "Padding between text and the edge of its container: a control's label on the inline axis; a card, panel, dialog, alert or popover on both axes.",
        ),
        (
            "Control gap",
            "minControlGap",
            "px",
            "Gap between adjacent interactive controls, visible edge to visible edge. Hit regions may touch, never overlap.",
        ),
        (
            "Label gap",
            "minLabelGap",
            "px",
            "Gap between a label and its field.",
        ),
        (
            "Item gap",
            "minItemGap",
            "px",
            "Gap between sibling items of a list, grid, stack or toolbar.",
        ),
        (
            "Body leading",
            "minBodyLeading",
            "",
            "Body line height, as a multiple of the font size (WCAG 1.4.12).",
        ),
    ];
    let floor: String = floor_rows
        .iter()
        .filter(|(_, key, _, _)| acc.get(*key).is_some_and(Value::is_number))
        .map(|(name, key, unit, usage)| {
            format!(
                "<li class=\"step\"><span><span class=\"name\">{name}</span><span class=\"val\">{}{unit}</span></span><span><span class=\"val\">{}</span></span></li>",
                num(&acc[*key]),
                e(usage)
            )
        })
        .collect();
    if floor.is_empty() {
        b.push_str(&format!(
            "<p class=\"prose\"><code>{CANONICAL_BASE}/brand</code> as read when this page was built, <time datetime=\"{t}\">{t}</time>, does not carry the spacing floor yet: the API serves it once its registry pin reaches 4.24.0. No number is shown here until it does.</p>",
            t = e(built_at)
        ));
    } else {
        b.push_str(&format!(
            "<ul class=\"steps\">{floor}</ul><p class=\"prose\">Read from <code>{CANONICAL_BASE}/brand</code> (<code>accessibility</code>) when this page was built, <time datetime=\"{t}\">{t}</time>. This site is held to them: <code>scripts/audit-ui.mjs --guard</code> measures the gaps, the insets, the line height and a text-spacing stress pass in a browser at 390, 820 and 1440 px.</p>",
            t = e(built_at)
        ));
    }

    b.push_str(CLOSE);
    b.push_str(&open_split("radii", "Radii"));
    let radii = brand.get("radii").and_then(Value::as_object);
    b.push_str(&prose(&e(radii
        .and_then(|r| r.get("system"))
        .and_then(Value::as_str)
        .unwrap_or(""))));
    let radius_items: String = radii
        .map(|r| {
            r.iter()
                .filter_map(|(name, v)| v.as_str().map(|v| (name, v)))
                .filter(|(_, v)| v.starts_with(|c: char| c.is_ascii_digit()))
                .map(|(name, v)| {
                    format!(
                        "<li class=\"radius\"><div class=\"box\" style=\"--r: {v}\"></div><strong>{}</strong> <code>{v}</code></li>",
                        e(name),
                        v = e(v)
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    b.push_str(&format!("<ul class=\"radii\">{radius_items}</ul>"));
    b.push_str(CLOSE);

    b.push_str(separator());
    b.push_str(&open_split("specs", "Component specs, rendered"));
    let dense_note = if dense {
        " On a wide screen with a mouse the same pill steps down; the Sizes by screen table below has every number."
    } else {
        ""
    };
    b.push_str(&prose(&format!(
        "The dimensions every component in the registry is built to. They are not decorative: on a touch screen a button is a pill drawn at {}px, and what a finger can hit is never below {}px, because that is the touch target this system commits to.{dense_note} Everything on this page — the search field on <a href=\"/components\">/components</a>, the badges, the cards, the nav pills — is built to these numbers on a touch screen, read from the same API.",
        arr(brand, "componentSpecs").iter().find(|c| s(c, "name") == "button").map(|c| num(&c["heights"]["default"])).unwrap_or_default(),
        num(&acc["minTouchTarget"]),
    )));
    let specs: String = arr(brand, "componentSpecs").iter().map(spec_card).collect();
    b.push_str(&format!("<ul class=\"specs\">{specs}</ul>"));

    if dense {
        b.push_str("<h2 id=\"sizes\">Sizes by screen</h2>");
        b.push_str(&prose(&format!(
            "Sizes step down as screens grow, by the media query under each column. Size is the only thing that changes: it says nothing about the network. Read from <a href=\"https://api.mzizi.dev/v1/ui/mzizi-tokens-globals\">/v1/ui/mzizi-tokens-globals</a> at {}.",
            e(built_at)
        )));
        let head: String = layers
            .iter()
            .map(|l| {
                let small = l
                    .query
                    .as_ref()
                    .map(|q| format!("<small>{}</small>", e(q)))
                    .unwrap_or_default();
                format!("<th scope=\"col\">{} {small}</th>", l.label)
            })
            .collect();
        let rows: String = SIZE_ROLES
            .iter()
            .map(|(token, label)| {
                let cells: String = layers
                    .iter()
                    .map(|l| {
                        let v = l.get(token);
                        format!(
                            "<td data-size=\"{token}\" data-layer=\"{}\"{}>{}</td>",
                            l.id,
                            v.map(|v| format!(" data-px=\"{}\"", fmt_num(v)))
                                .unwrap_or_default(),
                            v.map(|v| format!("{}px", fmt_num(v)))
                                .unwrap_or_else(|| "—".into())
                        )
                    })
                    .collect();
                format!("<tr><th scope=\"row\">{label} <code>--{token}</code></th>{cells}</tr>")
            })
            .collect();
        b.push_str(&format!(
            "<div class=\"sizes-scroll\" role=\"region\" aria-label=\"Sizes by screen, scrolls sideways on a narrow screen\" tabindex=\"0\"><table class=\"sizes\" id=\"sizes-table\"><thead><tr><th scope=\"col\">Role</th>{head}</tr></thead><tbody>{rows}</tbody></table></div>"
        ));
    }

    b.push_str(CLOSE);
    b.push_str(&open_split(
        "accessibility",
        "What these values are held to",
    ));
    let desktop_touch = desktop
        .and_then(|d| Some((d.get("size-touch")?, d.get("target-floor")?)))
        .map(|(t, f)| {
            format!(
                "; on desktop {}px by default, never below {}px",
                fmt_num(t),
                fmt_num(f)
            )
        })
        .unwrap_or_default();
    b.push_str(&format!(
        "<div class=\"{CARD} flow prose my-6\" data-slot=\"card\"><p><strong>{}.</strong> {}</p><p>Focus: {}. Touch targets: {}px by default, never below {}px{desktop_touch}. {}. {}.</p></div>",
        e(s(acc, "standard")),
        e(s(acc, "contrastDescription")),
        e(s(acc, "focusIndicator")),
        num(&acc["defaultTouchTarget"]),
        num(&acc["minTouchTarget"]),
        e(s(acc, "keyboardNavigation")),
        e(s(acc, "screenReaders")),
    ));

    b.push_str(CLOSE);
    b.push_str(separator());
    b.push_str(
        "<section class=\"split\"><h2>Reading this as a machine</h2><div class=\"split-body\">",
    );
    b.push_str(&prose(&format!(
        "The whole brand system — every family, container step, semantic role, type step, spacing step, radius and component spec — is served as JSON at <code>{CANONICAL_BASE}/brand</code>. Token files are generated from it, and nothing in this ecosystem should be holding its own copy of a hex value. This site does not: it takes every value from <code>@bundu/ui</code>, which is generated from this API, and <code>src/styles/site.css</code> types no colour at all."
    )));
    b.push_str(CLOSE);
    Some(b)
}

/// `@bundu/ui`'s Card classes at its defaults, as the reference page renders them.
const CARD: &str = "card p-6";

/// `@bundu/ui`'s Badge at `size="sm"`, per variant, as the reference page renders it.
pub fn badge(label: &str, variant: &str) -> String {
    let look = match variant {
        "info" | "primary" => "bg-cobalt-container text-cobalt-on-container",
        "outline" => "border border-border text-foreground",
        _ => "bg-muted text-muted-foreground",
    };
    format!(
        "<span class=\"inline-flex items-center rounded-full font-medium {look} px-3.5 py-0.5 text-caption\" data-slot=\"badge\">{label}</span>"
    )
}

fn spec_card(spec: &Value) -> String {
    let demo = match s(spec, "name") {
        "button" => "<span class=\"demo-button\">Install</span><span class=\"demo-button outline sm\">Docs</span>".to_string(),
        "input" => "<span class=\"demo-input\">Search components…</span>".to_string(),
        "avatar" => "<span class=\"demo-avatar\">nz</span>".to_string(),
        "badge" => format!("{}{}{}", badge("ui", "default"), badge("block", "info"), badge("lib", "outline")),
        "card" => "<span class=\"demo-card\">A card is 21px (dense 14px) with a 1px border.</span>".to_string(),
        "dialog" => "<span class=\"demo-dialog\">A container is 28px (dense 21px).</span>".to_string(),
        "toggle" => "<span class=\"demo-toggle\"></span>".to_string(),
        "checkbox" => "<span class=\"demo-checkbox\"></span><span class=\"demo-checkbox off\"></span>".to_string(),
        "tabs" => "<span class=\"demo-tab on\">Preview</span><span class=\"demo-tab\">Code</span>".to_string(),
        _ => String::new(),
    };
    let radius = spec["borderRadius"].as_f64().unwrap_or(0.0);
    let radius = if radius >= 9999.0 {
        "pill".to_string()
    } else {
        format!("{}px", fmt_num(radius))
    };
    let heights: Vec<String> = spec
        .get("heights")
        .and_then(Value::as_object)
        .map(|h| {
            h.iter()
                .filter_map(|(size, v)| {
                    v.as_f64()
                        .filter(|v| *v > 0.0)
                        .map(|v| format!("{size} {}px", fmt_num(v)))
                })
                .collect()
        })
        .unwrap_or_default();
    let heights = if heights.is_empty() {
        "auto".to_string()
    } else {
        heights.join(", ")
    };
    let variants: Vec<&str> = arr(spec, "variants")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let note = s(spec, "note");
    let note = if note.is_empty() {
        String::new()
    } else {
        format!("<p class=\"note\">{}</p>", e(note))
    };
    format!(
        "<li class=\"spec-card\"><h3>{}</h3><div class=\"spec-demo\" data-mzizi-spacing-exempt=\"drawn specimen of a registry component at its spec size, not a container\">{demo}</div><dl><dt>Radius</dt><dd>{radius}</dd><dt>Height</dt><dd>{}</dd><dt>Padding</dt><dd>{}</dd><dt>Variants</dt><dd>{}</dd></dl>{note}</li>",
        e(s(spec, "name")),
        e(&heights),
        e(s(spec, "padding")),
        e(&variants.join(", ")),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_registry_sizes_by_screen() {
        let css =
            include_str!("../registry/components/registry/n1-tokens/mzizi-tokens-globals.css");
        let layers = size_layers(css).expect("a phone layer with --size-touch");
        assert_eq!(layers[0].id, "phone");
        assert!(layers.iter().any(|l| l.id == "desktop"), "a desktop layer");
        let desktop = layers.iter().find(|l| l.id == "desktop").unwrap();
        assert!(desktop.get("size-touch").is_some());
    }

    #[test]
    fn draws_the_page_from_a_brand_answer() {
        let family = |n: &str| serde_json::json!({"name": n, "lightHex": "#0047AB", "darkHex": "#00B0FF", "cssVar": format!("--color-{n}"), "symbolism": "Knowledge"});
        let seven = |p: &str| {
            (0..7)
                .map(|i| family(&format!("{p}{i}")))
                .collect::<Vec<_>>()
        };
        let brand = serde_json::json!({
            "version": "4.0.31", "lastUpdated": "2026-07-13",
            "minerals": seven("m"), "heritage": seven("h"), "experimental": seven("x"),
            "semanticColors": [{"name": "ring", "light": "#0047AB", "dark": "#00B0FF", "usage": "Focus"}],
            "backgrounds": [{"name": "scrim", "light": "rgba(0,0,0,0.40)", "dark": "rgba(0,0,0,0.60)", "usage": "Backdrop"}],
            "typography": {"fonts": {"sans": {"family": "Noto Sans", "usage": "Body", "reason": "Coverage"}}, "scale": [{"name": "Body", "sizePx": 17, "sizeRem": "1.0625rem", "lineHeight": "1.6", "weight": 400, "font": "sans", "usage": "Text"}]},
            "spacing": [{"name": "xs", "px": 4, "rem": "0.25rem", "usage": "Tight"}],
            "radii": {"system": "Seven-based.", "sm": "7px"},
            "componentSpecs": [{"name": "button", "heights": {"md": 42}, "padding": "17px", "variants": ["default"], "borderRadius": 9999, "minTouchTarget": 45}],
            "accessibility": {"standard": "WCAG 2.2 AA", "contrastDescription": "7:1.", "focusIndicator": "2px ring", "minTouchTarget": 45, "defaultTouchTarget": 45, "minInset": 14, "keyboardNavigation": "All", "screenReaders": "Labelled"}
        });
        let body = body(&brand, &[], "2026-12-22T06:00Z").expect("21 families");
        assert!(body.contains("<span class=\"stat-value\">21</span>"));
        assert!(body.contains("--swatch: rgba(0,0,0,0.60); --swatch-ink: white"));
        assert!(body.contains("<span class=\"name\">Inset</span><span class=\"val\">14px</span>"));
        assert!(body.contains("<dd>pill</dd>"));
        let mut short = brand.clone();
        short["minerals"].as_array_mut().unwrap().pop();
        assert!(
            super::body(&short, &[], "x").is_none(),
            "a partial palette draws no page"
        );
    }
}
