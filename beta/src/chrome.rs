//! mzizi.dev's chrome, in Rust: the head, the mineral strip, the header, the search panel, the
//! menu drawer, the page head (breadcrumb and title) and the footer.
//!
//! It is the markup `src/layouts/Site.astro` renders, class for class, so mzizi.dev's own
//! stylesheet (`scripts/site-assets.sh`) draws it the same. Three things differ on purpose, and
//! none of them is drawn differently:
//!
//! - **No JavaScript.** The menu and the search panel open with the HTML popover attribute
//!   instead of mzizi.dev's script, and search is a form the Rust server answers at `/search`.
//! - **The beta's own links.** The drawer and the footer carry a Beta section, marked with
//!   `<!--beta-->` comments so the alignment check can set it aside.
//! - **Where a link goes.** A page the beta does not render yet links to mzizi.dev.
//!
//! `alignment` holds the output against mzizi.dev's own pages (the reference pages
//! `scripts/site-assets.sh` builds) and reports every difference.

use std::fmt::Write as _;

use mzizi_roots::escape;

/// mzizi.dev, where every page the beta does not render yet lives.
pub const MZIZI_DEV: &str = "https://mzizi.dev";

/// The beta's own origin, for canonical links and the breadcrumb's structured data.
pub const BETA_ORIGIN: &str = "https://beta.mzizi.dev";

/// The attribute Astro scopes `@bundu/ui`'s `MineralStrip` styles with, read from one of
/// mzizi.dev's own pages: it changes with every version of the package. `None` where the page
/// has no strip, or an unscoped one.
#[must_use]
pub fn strip_scope(html: &str) -> Option<String> {
    let slot = html.find("data-slot=\"mineral-strip\"")?;
    let open = html[..slot].rfind('<')?;
    let tag = &html[open..slot + html[slot..].find('>')?];
    let start = tag.find("data-astro-cid-")?;
    let scope: String = tag[start..]
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
        .collect();
    Some(scope)
}

/// mzizi.dev's navigation, in its order (`nav` in `Site.astro`).
pub const NAV: [(&str, &str); 13] = [
    ("/", "Overview"),
    ("/language", "The language"),
    ("/cli", "CLI"),
    ("/components", "Components"),
    ("/playground", "Playground"),
    ("/architecture", "Architecture"),
    ("/tokens", "Tokens"),
    ("/identity", "Identity"),
    ("/bundu-floor", "Bundu floor"),
    ("/spacing", "Spacing"),
    ("/skills", "Skills"),
    ("/observability", "Observability"),
    ("/ecosystem", "Ecosystem"),
];

/// The three routes the header shows (`fastNav` in `Site.astro`).
const FAST_NAV: [&str; 3] = ["/language", "/cli", "/components"];

/// The beta's own pages, listed in the drawer and the footer under Beta.
pub const BETA_NAV: [(&str, &str); 5] = [
    ("/beta", "Beta overview"),
    ("/components", "Components in Rust"),
    ("/identity", "Identity"),
    ("/tokens", "Tokens"),
    ("/checks", "Checks"),
];

const MINERALS: [&str; 7] = [
    "cobalt",
    "tanzanite",
    "malachite",
    "gold",
    "terracotta",
    "sodalite",
    "copper",
];

const CONTACT_EMAIL: &str = "support@bundu.org";
const SECURITY_EMAIL: &str = "security@nyuchi.com";

const SEARCH_ICON: &str = r#"<svg class="inline-block h-[1em] w-[1em]" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" data-slot="icon" data-icon="search" aria-hidden="true"><path d="M10.5 17.5a7 7 0 1 0 0-14 7 7 0 0 0 0 14zM15.6 15.6l5 5"></path></svg>"#;
const SEARCH_BOX_ICON: &str = r#"<svg class="inline-block h-[1em] w-[1em] search-box-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" data-slot="icon" data-icon="search" aria-hidden="true"><path d="M10.5 17.5a7 7 0 1 0 0-14 7 7 0 0 0 0 14zM15.6 15.6l5 5"></path></svg>"#;
const CODE_ICON: &str = r#"<svg class="inline-block h-[1em] w-[1em]" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" data-slot="icon" data-icon="code" aria-hidden="true"><path d="M8.5 7l-5 5 5 5M15.5 7l5 5-5 5"></path></svg>"#;
const GITHUB_PATH: &str = "M12 0c-6.626 0-12 5.373-12 12 0 5.302 3.438 9.8 8.207 11.387.599.111.793-.261.793-.577v-2.234c-3.338.726-4.033-1.416-4.033-1.416-.546-1.387-1.333-1.756-1.333-1.756-1.089-.745.083-.729.083-.729 1.205.084 1.839 1.237 1.839 1.237 1.07 1.834 2.807 1.304 3.492.997.107-.775.418-1.305.762-1.604-2.665-.305-5.467-1.334-5.467-5.931 0-1.311.469-2.381 1.236-3.221-.124-.303-.535-1.524.117-3.176 0 0 1.008-.322 3.301 1.23.957-.266 1.983-.399 3.003-.404 1.02.005 2.047.138 3.006.404 2.291-1.552 3.297-1.23 3.297-1.23.653 1.653.242 2.874.118 3.176.77.84 1.235 1.911 1.235 3.221 0 4.609-2.807 5.624-5.479 5.921.43.372.823 1.102.823 2.222v3.293c0 .319.192.694.801.576 4.765-1.589 8.199-6.086 8.199-11.386 0-6.627-5.373-12-12-12z";
const TOOLTIP_CLASS: &str = "pointer-events-none absolute z-50 w-max max-w-xs rounded-md bg-foreground px-3.5 py-1.5 text-caption font-medium text-background shadow-md top-full left-1/2 -translate-x-1/2 mt-2";
const SOCIAL_CLASS: &str = "inline-flex items-center justify-center w-9 h-9 rounded-full text-muted-foreground hover:text-foreground hover:bg-muted transition-colors pointer-coarse:h-touch-min pointer-coarse:w-touch-min";

/// One page in mzizi.dev's chrome: the props `Site.astro` takes, and the body.
#[derive(Debug, Clone, Default)]
pub struct Page {
    /// The path the page is served at, such as `/components`.
    pub path: String,
    /// The title, in the page head and the document title.
    pub title: String,
    /// The meta description.
    pub description: String,
    /// The small caps label above the title.
    pub eyebrow: Option<String>,
    /// The paragraph under the title.
    pub lede: Option<String>,
    /// The breadcrumb's middle crumbs, as `(label, path)`. The first (Mzizi) and the last (the
    /// title) are added.
    pub crumbs: Vec<(String, String)>,
    /// The page body, already rendered.
    pub body: String,
    /// A page that composes its own sections, as mzizi.dev's overview does (`<Site bare>`): no
    /// page head and no body frame.
    pub bare: bool,
}

/// Which paths the beta renders itself. Every other mzizi.dev path links to mzizi.dev.
pub struct Chrome<'a> {
    /// The paths the beta serves, such as `/components`.
    pub served: &'a [&'a str],
    /// The stylesheets every page loads, in order, by path.
    pub stylesheets: &'a [&'a str],
    /// The attribute the mineral strip's styles are scoped with (`strip_scope`), or empty.
    pub strip: &'a str,
}

impl Chrome<'_> {
    /// Where a link to `path` goes: the beta's own page, or mzizi.dev's.
    #[must_use]
    pub fn href(&self, path: &str) -> String {
        if self.served.contains(&path) || path.starts_with("http") || path.starts_with("mailto:") {
            path.to_owned()
        } else {
            format!("{MZIZI_DEV}{path}")
        }
    }

    fn current(here: &str, path: &str) -> &'static str {
        if here == path {
            " aria-current=\"page\""
        } else {
            ""
        }
    }

    fn wordmark(class: &str) -> String {
        format!(
            "<a class=\"{class}\" href=\"/\"><img class=\"mark\" src=\"/favicon.svg\" alt=\"\" width=\"24\" height=\"24\">Mzizi</a>"
        )
    }

    fn tooltip(inner: &str, label: &str) -> String {
        format!(
            "<span class=\"relative inline-flex\" data-slot=\"tooltip\"><span class=\"inline-flex\">{inner}</span><span role=\"tooltip\" data-slot=\"tooltip-content\" data-state=\"closed\" class=\"{TOOLTIP_CLASS}\">{}</span></span>",
            escape(label)
        )
    }

    fn github(label: &str, size: u8) -> String {
        format!(
            "<a href=\"https://github.com/mzizi-dev\" data-slot=\"social-icon\" target=\"_blank\" rel=\"me noopener noreferrer\" aria-label=\"{label}\" title=\"{label}\" class=\"{SOCIAL_CLASS}\" data-social-platform=\"github\"><svg width=\"{size}\" height=\"{size}\" viewBox=\"0 0 24 24\" fill=\"currentColor\" aria-hidden=\"true\"><path d=\"{GITHUB_PATH}\"></path></svg></a>"
        )
    }

    fn head(&self, page: &Page) -> String {
        let title = if page.title == "Mzizi" || page.title == "Mzizi beta" {
            "Mzizi beta".to_owned()
        } else {
            format!("{} · Mzizi beta", page.title)
        };
        let canonical = format!("{BETA_ORIGIN}{}", page.path);
        let mut out = String::new();
        let _ = write!(
            out,
            "<!doctype html><html lang=\"en\" data-mzizi-headings=\"site\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><meta name=\"color-scheme\" content=\"light dark\"><meta name=\"text-scale\" content=\"scale\"><meta name=\"robots\" content=\"noindex, nofollow\"><title>{}</title><meta name=\"description\" content=\"{}\"><link rel=\"canonical\" href=\"{}\"><link rel=\"icon\" href=\"/favicon.ico\" sizes=\"16x16 32x32 48x48\"><link rel=\"icon\" href=\"/favicon.svg\" type=\"image/svg+xml\"><link rel=\"icon\" href=\"/favicon-32.png\" type=\"image/png\" sizes=\"32x32\"><link rel=\"apple-touch-icon\" href=\"/apple-touch-icon.png\"><meta name=\"theme-color\" content=\"#F3F3F1\" media=\"(prefers-color-scheme: light)\"><meta name=\"theme-color\" content=\"#0E0D0C\" media=\"(prefers-color-scheme: dark)\"><link rel=\"preconnect\" href=\"https://fonts.googleapis.com\"><link rel=\"preconnect\" href=\"https://fonts.gstatic.com\" crossorigin><link rel=\"stylesheet\" href=\"https://fonts.googleapis.com/css2?family=JetBrains+Mono:wght@400;600&amp;family=Noto+Sans:wght@400;500;600;700&amp;family=Noto+Serif:wght@600;700&amp;display=swap\">",
            escape(&title),
            escape(&page.description),
            escape(&canonical),
        );
        for sheet in self.stylesheets {
            let _ = write!(out, "<link rel=\"stylesheet\" href=\"{sheet}\">");
        }
        out.push_str("</head>");
        out
    }

    fn header(&self, here: &str) -> String {
        let mut fast = String::new();
        for path in FAST_NAV {
            let label = NAV.iter().find(|(p, _)| *p == path).map_or("", |(_, l)| l);
            let _ = write!(
                fast,
                "<a href=\"{}\"{}>{label}</a>",
                self.href(path),
                Self::current(here, path)
            );
        }
        let search = format!(
            "<button type=\"button\" id=\"search-trigger\" aria-label=\"Search\" popovertarget=\"search-dialog\">{SEARCH_ICON}</button>"
        );
        let api = format!(
            "<a href=\"https://api.mzizi.dev/v1/ui\" aria-label=\"Registry API\">{CODE_ICON}</a>"
        );
        format!(
            "<header class=\"site-nav\">{}<nav class=\"site-nav-fast\" aria-label=\"Primary\">{fast}</nav><div class=\"site-nav-actions\"><button class=\"nav-toggle\" id=\"nav-toggle\" type=\"button\" aria-controls=\"mobile-drawer\" popovertarget=\"mobile-drawer\"><span class=\"sr-only\">Menu</span><span class=\"bar\" aria-hidden=\"true\"></span><span class=\"bar\" aria-hidden=\"true\"></span><span class=\"bar\" aria-hidden=\"true\"></span></button><div class=\"icon-group\">{}{}{}</div></div></header>",
            Self::wordmark("wordmark wordmark-lg"),
            Self::tooltip(&search, "Search"),
            Self::tooltip(&Self::github("GitHub", 20), "github.com/mzizi-dev"),
            Self::tooltip(&api, "Registry API"),
        )
    }

    fn search_panel() -> String {
        format!(
            "<div class=\"search-dialog\" id=\"search-dialog\" role=\"dialog\" aria-label=\"Search\" popover><form class=\"search-box\" action=\"/search\" method=\"get\" role=\"search\">{SEARCH_BOX_ICON}<input id=\"search-input\" name=\"q\" type=\"search\" placeholder=\"Search the beta…\" aria-label=\"Search the beta\" autocomplete=\"off\"><button class=\"search-close\" id=\"search-close\" type=\"button\" popovertarget=\"search-dialog\" popovertargetaction=\"hide\"><span class=\"sr-only\">Close search</span><span aria-hidden=\"true\">&times;</span></button></form></div>"
        )
    }

    fn drawer(&self, here: &str) -> String {
        let mut explore = String::new();
        for (path, label) in NAV {
            let _ = write!(
                explore,
                "<a href=\"{}\"{}>{label}</a>",
                self.href(path),
                Self::current(here, path)
            );
        }
        let mut beta = String::new();
        for (path, label) in BETA_NAV {
            let _ = write!(
                beta,
                "<a href=\"{path}\"{}>{label}</a>",
                Self::current(here, path)
            );
        }
        format!(
            "<div class=\"mobile-drawer\" id=\"mobile-drawer\" role=\"dialog\" aria-label=\"Menu\" popover><div class=\"drawer-head\">{}<button class=\"drawer-close\" id=\"drawer-close\" type=\"button\" popovertarget=\"mobile-drawer\" popovertargetaction=\"hide\"><span class=\"sr-only\">Close menu</span><span aria-hidden=\"true\">&times;</span></button></div><nav class=\"drawer-nav\" aria-label=\"Mobile\"><!--beta--><div class=\"drawer-section\"><span class=\"drawer-eyebrow\">Beta</span>{beta}</div><!--/beta--><div class=\"drawer-section\"><span class=\"drawer-eyebrow\">Explore</span>{explore}</div><div class=\"drawer-section\"><span class=\"drawer-eyebrow\">For agents</span><a href=\"{}\">llms.txt</a><a href=\"https://mcp.mzizi.dev/mcp\">MCP server</a><a href=\"https://api.mzizi.dev/v1/ui\">Registry API</a></div></nav><a class=\"drawer-cta\" href=\"{}\">Browse components</a></div>",
            Self::wordmark("wordmark"),
            self.href("/llms.txt"),
            self.href("/components"),
        )
    }

    fn page_head(&self, page: &Page) -> String {
        let mut trail = vec![("Mzizi".to_owned(), "/".to_owned())];
        trail.extend(page.crumbs.iter().cloned());
        let mut items = String::new();
        let mut ld = String::new();
        for (i, (label, path)) in trail.iter().enumerate() {
            let _ = write!(
                items,
                "<li><a href=\"{}\" class=\"hover:text-foreground transition-colors\">{}</a></li><li aria-hidden=\"true\">/</li>",
                escape(path),
                escape(label)
            );
            let _ = write!(
                ld,
                "{{\"@type\":\"ListItem\",\"position\":{},\"name\":{},\"item\":{}}},",
                i + 1,
                json(label),
                json(&format!("{BETA_ORIGIN}{path}"))
            );
        }
        let _ = write!(
            items,
            "<li class=\"text-foreground truncate\"><span aria-current=\"page\">{}</span></li>",
            escape(&page.title)
        );
        let _ = write!(
            ld,
            "{{\"@type\":\"ListItem\",\"position\":{},\"name\":{},\"item\":{}}}",
            trail.len() + 1,
            json(&page.title),
            json(&format!("{BETA_ORIGIN}{}", page.path))
        );
        let eyebrow = page
            .eyebrow
            .as_deref()
            .map(|e| format!("<p class=\"eyebrow\">{}</p>", escape(e)))
            .unwrap_or_default();
        let lede = page
            .lede
            .as_deref()
            .map(|l| {
                format!(
                    "<p class=\"mt-4 text-body text-muted-foreground text-pretty\">{}</p>",
                    escape(l)
                )
            })
            .unwrap_or_default();
        format!(
            "<section class=\"section-tight bg-canvas border-b border-border page-head\" data-slot=\"section\"><div class=\"frame\"><nav aria-label=\"Breadcrumb\" data-slot=\"breadcrumb\" class=\"text-body-sm text-muted-foreground mb-6\"><ol class=\"flex flex-wrap items-center gap-2\">{items}</ol></nav><script type=\"application/ld+json\">{{\"@context\":\"https://schema.org\",\"@type\":\"BreadcrumbList\",\"itemListElement\":[{ld}]}}</script><div class=\"max-w-3xl\" data-slot=\"section-header\">{eyebrow}<h1 class=\"font-serif text-h1 text-foreground text-balance\">{}</h1>{lede}</div></div></section>",
            escape(&page.title)
        )
    }

    fn footer(&self, here: &str) -> String {
        let section = |label: &str, links: &[(String, String)]| {
            let mut out = format!(
                "<div class=\"footer-section\"><span class=\"footer-heading\">{label}</span><ul>"
            );
            for (href, text) in links {
                let _ = write!(out, "<li><a href=\"{href}\">{text}</a></li>");
            }
            out.push_str("</ul></div>");
            out
        };
        let explore: Vec<(String, String)> = NAV
            .iter()
            .map(|(p, l)| (self.href(p), (*l).to_owned()))
            .collect();
        let agents = vec![
            (self.href("/llms.txt"), "llms.txt".to_owned()),
            (
                "https://mcp.mzizi.dev/mcp".to_owned(),
                "MCP server".to_owned(),
            ),
            (
                "https://api.mzizi.dev/v1/ui".to_owned(),
                "Registry API".to_owned(),
            ),
        ];
        let org = vec![
            (
                "https://github.com/mzizi-dev".to_owned(),
                "github.com/mzizi-dev".to_owned(),
            ),
            (
                "https://github.com/mzizi-dev/mzizi".to_owned(),
                "mzizi (the language)".to_owned(),
            ),
            (
                "https://github.com/mzizi-dev/mzizi-registry".to_owned(),
                "mzizi-registry".to_owned(),
            ),
            (self.href("/legal/privacy"), "Privacy".to_owned()),
            (self.href("/legal/terms"), "Terms of use".to_owned()),
        ];
        let beta: Vec<(String, String)> = BETA_NAV
            .iter()
            .map(|(p, l)| ((*p).to_owned(), (*l).to_owned()))
            .collect();
        let dots: String = MINERALS
            .iter()
            .map(|m| format!("<span class=\"m-{m}\"></span>"))
            .collect();
        let _ = here;
        let year = year_of(unix_now());
        format!(
            "<footer><div class=\"footer-inner\"><div class=\"footer-grid\"><div class=\"footer-brand\">{}<p><strong>Mzizi</strong> is a programming language and a Bundu Foundation project, built by Nyuchi, which also runs its cyber section. Everything public is Apache-2.0.</p><p class=\"footer-contact\">Contact: <a href=\"mailto:{CONTACT_EMAIL}\">{CONTACT_EMAIL}</a>. Security reports: <a href=\"mailto:{SECURITY_EMAIL}\">{SECURITY_EMAIL}</a>.</p><div class=\"mineral-dots\" aria-hidden=\"true\">{dots}</div></div>{}{}{}<!--beta-->{}<!--/beta--></div><div class=\"footer-bottom\"><span>© {year} Bundu Foundation</span><div class=\"footer-social\">{}<div class=\"mineral-dots\" aria-hidden=\"true\">{dots}</div></div></div></div></footer>",
            Self::wordmark("wordmark"),
            section("Explore", &explore),
            section("For agents", &agents),
            section("The org", &org),
            section("Beta", &beta),
            Self::github("Mzizi on GitHub", 18),
        )
    }

    /// The whole document for `page`.
    #[must_use]
    pub fn render(&self, page: &Page) -> String {
        let scope = self.strip;
        let strip: String = MINERALS
            .iter()
            .map(|m| format!("<span data-mineral=\"{m}\" {scope}></span>"))
            .collect();
        format!(
            "{}<body><a class=\"skip\" href=\"#main\">Skip to content</a><div class=\"mineral-strip\" aria-hidden=\"true\" data-slot=\"mineral-strip\" {scope}>{strip}</div>{}{}{}<main id=\"main\">{}</main>{}</body></html>\n",
            self.head(page),
            self.header(&page.path),
            Self::search_panel(),
            self.drawer(&page.path),
            if page.bare {
                page.body.clone()
            } else {
                format!(
                    "{}<div class=\"frame flow page-body\">{}</div>",
                    self.page_head(page),
                    page.body
                )
            },
            self.footer(&page.path),
        )
    }
}

/// A JSON string literal.
fn json(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '<' => out.push_str("\\u003c"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Holding the Rust chrome against mzizi.dev's own pages.
pub mod alignment {
    use super::{BETA_ORIGIN, MZIZI_DEV};

    /// The regions compared, by their opening tag.
    pub const REGIONS: [(&str, &str, &str); 4] = [
        ("Header", "<header class=\"site-nav\"", "</header>"),
        (
            "Menu",
            "<div class=\"mobile-drawer\"",
            "Browse components</a></div>",
        ),
        ("Page head", "<section class=\"section-tight", "</section>"),
        ("Footer", "<footer", "</footer>"),
    ];

    /// One region of a page with the differences that do not change what is drawn taken out:
    /// the beta's own section, Astro's scoping and search attributes, the popover attributes,
    /// tooltip ids and states, the origins of links, and the search label.
    #[must_use]
    pub fn normalise(html: &str) -> String {
        let mut s = html.to_owned();
        while let (Some(a), Some(b)) = (s.find("<!--beta-->"), s.find("<!--/beta-->")) {
            if b < a {
                break;
            }
            s.replace_range(a..b + "<!--/beta-->".len(), "");
        }
        for (from, to) in [
            (" data-pagefind-ignore", ""),
            (" aria-expanded=\"false\"", ""),
            (" hidden=\"\"", ""),
            (" aria-modal=\"true\"", ""),
            (" popover>", ">"),
            (" hidden>", ">"),
            ("Search (⌘K)", "Search"),
            ("<!--wordmark-->", ""),
            (BETA_ORIGIN, ""),
            (MZIZI_DEV, ""),
            (".html\"", "\""),
        ] {
            s = s.replace(from, to);
        }
        s = strip_attr(&s, " popovertarget=\"");
        s = strip_attr(&s, " popovertargetaction=\"");
        s = strip_attr(&s, " id=\"_r");
        s = strip_attr(&s, " aria-current=\"page\"");
        s
    }

    fn strip_attr(s: &str, start: &str) -> String {
        let mut out = String::with_capacity(s.len());
        let mut rest = s;
        while let Some(i) = rest.find(start) {
            out.push_str(&rest[..i]);
            let after = &rest[i + start.len()..];
            if start.ends_with("-") {
                // An attribute named by its prefix: drop the rest of the name and any value.
                let name_end = after.find(['=', ' ', '>', '/']).unwrap_or(after.len());
                let tail = &after[name_end..];
                rest = match tail.strip_prefix("=\"") {
                    Some(v) => v.find('"').map_or("", |j| &v[j + 1..]),
                    None => tail,
                };
            } else if start.contains("=\"") {
                rest = after.find('"').map_or("", |j| &after[j + 1..]);
            } else {
                rest = after;
            }
        }
        out.push_str(rest);
        out
    }

    /// The page body region: what follows the page head inside `<main>`.
    pub const BODY: (&str, &str) = ("<div class=\"frame flow page-body\"", "</main>");
    /// The same, on a page with no page head: all of `<main>`.
    pub const BARE_BODY: (&str, &str) = ("<main id=\"main\">", "</main>");

    /// A page body with what does not change the drawing taken out: Astro's scoping attributes
    /// and comments, whitespace between tags and runs of it, and the time the API was read.
    #[must_use]
    pub fn normalise_body(html: &str) -> String {
        let mut s = normalise(html);
        // Astro's comments and scoping attributes.
        while let Some(a) = s.find("<!--") {
            let Some(b) = s[a..].find("-->") else { break };
            s.replace_range(a..a + b + 3, "");
        }
        s = strip_attr(&s, " data-astro-cid-");
        // Whitespace: runs collapse, and none between tags.
        let mut out = String::with_capacity(s.len());
        let mut space = false;
        for c in s.chars() {
            if c.is_whitespace() {
                space = true;
                continue;
            }
            if space && !(c == '<' && out.ends_with('>')) && !out.is_empty() {
                out.push(' ');
            }
            space = false;
            out.push(c);
        }
        let out = out.replace("> <", "><");
        // The minute the API was read: `<time datetime="…">…</time>` and the bare form.
        let mut s = String::with_capacity(out.len());
        let mut rest = out.as_str();
        while let Some(i) = rest.find("<time datetime=\"") {
            s.push_str(&rest[..i]);
            let after = &rest[i..];
            let end = after.find("</time>").map_or(after.len(), |j| j + 7);
            s.push_str("<time/>");
            rest = &after[end..];
        }
        s.push_str(rest);
        // And the same minute written out in text: `2026-12-22T06:13Z`.
        let b = s.as_bytes();
        let mut out = String::with_capacity(s.len());
        let mut i = 0;
        while i < s.len() {
            let stamp = i + 17 <= b.len()
                && b[i..i + 17].iter().enumerate().all(|(k, c)| match k {
                    4 | 7 => *c == b'-',
                    10 => *c == b'T',
                    13 => *c == b':',
                    16 => *c == b'Z',
                    _ => c.is_ascii_digit(),
                });
            if stamp {
                out.push_str("<time/>");
                i += 17;
            } else {
                let ch = s[i..].chars().next().unwrap_or(' ');
                out.push(ch);
                i += ch.len_utf8();
            }
        }
        out
    }

    /// The region `open`..`close` of `html`, if it is there.
    #[must_use]
    pub fn region<'a>(html: &'a str, open: &str, close: &str) -> Option<&'a str> {
        let a = html.find(open)?;
        let b = html[a..].find(close)? + a + close.len();
        Some(&html[a..b])
    }

    /// The first place two strings differ, with some context from each.
    #[must_use]
    pub fn first_difference(ours: &str, theirs: &str) -> Option<String> {
        let at = ours
            .char_indices()
            .zip(theirs.chars())
            .find(|((_, a), b)| a != b)
            .map(|((i, _), _)| i)
            .or_else(|| (ours.len() != theirs.len()).then(|| ours.len().min(theirs.len())))?;
        let at = (0..=at)
            .rev()
            .find(|i| ours.is_char_boundary(*i) && theirs.is_char_boundary(*i))
            .unwrap_or(0);
        let start = (0..=at.saturating_sub(60))
            .rev()
            .find(|i| ours.is_char_boundary(*i) && theirs.is_char_boundary(*i))
            .unwrap_or(0);
        let cut = |s: &str| -> String { s[start..].chars().take(140).collect() };
        Some(format!(
            "beta: …{} | mzizi.dev: …{}",
            cut(ours),
            cut(theirs)
        ))
    }
}

/// Seconds since 1970, or 0 on a clock set before it.
fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// The year, in UTC, `secs` seconds after 1970. mzizi.dev's footer shows the year it was built in,
/// so a year typed here was wrong from the first of January.
fn year_of(secs: u64) -> u64 {
    let mut days = secs / 86_400;
    let mut year = 1970;
    loop {
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let length = if leap { 366 } else { 365 };
        if days < length {
            return year;
        }
        days -= length;
        year += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::{strip_scope, year_of};

    #[test]
    fn the_footer_year_turns_over_at_midnight_utc() {
        assert_eq!(year_of(0), 1970);
        assert_eq!(year_of(1_709_164_800), 2024); // 29 February 2024
        assert_eq!(year_of(1_798_761_599), 2026); // 31 December 2026, 23:59:59
        assert_eq!(year_of(1_798_761_600), 2027); // 1 January 2027, 00:00:00
    }

    #[test]
    fn the_strip_scope_is_read_from_the_page() {
        let page = "<body data-astro-cid-other><div class=\"mineral-strip\" data-slot=\"mineral-strip\" data-astro-cid-ab12cd34><span data-astro-cid-ab12cd34></span></div></body>";
        assert_eq!(
            strip_scope(page).as_deref(),
            Some("data-astro-cid-ab12cd34")
        );
        assert_eq!(strip_scope("<div data-slot=\"mineral-strip\"></div>"), None);
        assert_eq!(strip_scope("<p data-astro-cid-ab12cd34></p>"), None);
    }
}
