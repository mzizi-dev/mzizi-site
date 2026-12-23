//! The beta site: every page of beta.mzizi.dev, rendered with Mzizi Roots inside the Roots docs
//! shell, and the checks held to Mzizi itself and to each page.
//!
//! Everything the pages read is compiled in: the registry's stylesheets, `tokens.css`,
//! `mzizi-theme.css` and `site-icons.ts` at the pinned registry commit (`registry.rev`), and the
//! Mzizi mark from this repository's `public/brand/mzizi-mark.svg`, the mark mzizi.dev shows. The
//! server renders the pages once at start and serves them from memory.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::checks::{self, Check, MINERALS, Outcome};
use crate::chrome;
use crate::components_page;
use crate::css;
use crate::icons;
use crate::overview_page;
use crate::tokens;
use mzizi_roots::components::{
    alert, badge, card, chart, markdown_renderer, progress, safe_area_frame, separator,
};
use mzizi_roots::node::{Node, render_to_string};

/// The registry files the beta reads, at the pinned commit.
pub mod registry {
    /// `styles/pattern/dist/tokens.min.css`.
    pub const TOKENS_MIN: &str = include_str!("../registry/styles/pattern/dist/tokens.min.css");
    /// `styles/pattern/dist/floor.min.css`.
    pub const FLOOR_MIN: &str = include_str!("../registry/styles/pattern/dist/floor.min.css");
    /// `styles/pattern/dist/mzizi-theme.min.css`.
    pub const THEME_MIN: &str = include_str!("../registry/styles/pattern/dist/mzizi-theme.min.css");
    /// `styles/pattern/tokens.css`, read for the token, floor and contrast checks.
    pub const TOKENS: &str = include_str!("../registry/styles/pattern/tokens.css");
    /// `styles/pattern/mzizi-theme.css`, read for the pill check.
    pub const THEME: &str = include_str!("../registry/styles/pattern/mzizi-theme.css");
    /// `components/registry/n2-primitives/site-icons.ts`, the icon set.
    pub const SITE_ICONS: &str =
        include_str!("../registry/components/registry/n2-primitives/site-icons.ts");
    /// The registry commit these files come from.
    pub const REV: &str = include_str!("../registry.rev");
}

/// The Mzizi mark, the one mzizi.dev shows: `public/brand/mzizi-mark.svg` in this repository.
#[cfg(test)]
pub const MARK_SVG: &str = include_str!("../../public/brand/mzizi-mark.svg");

/// The stylesheets in load order, as `(served name, contents)`: tokens, floor, theme, docs shell.
pub const SHEETS: [(&str, &str); 3] = [
    ("tokens.min.css", registry::TOKENS_MIN),
    ("floor.min.css", registry::FLOOR_MIN),
    ("mzizi-theme.min.css", registry::THEME_MIN),
];

/// The files mzizi.dev serves from `public/` that the chrome uses: the icons and the manifest.
const PUBLIC: [(&str, &str, &[u8]); 6] = [
    (
        "/favicon.svg",
        "image/svg+xml",
        include_bytes!("../../public/favicon.svg"),
    ),
    (
        "/favicon.ico",
        "image/x-icon",
        include_bytes!("../../public/favicon.ico"),
    ),
    (
        "/favicon-32.png",
        "image/png",
        include_bytes!("../../public/favicon-32.png"),
    ),
    (
        "/apple-touch-icon.png",
        "image/png",
        include_bytes!("../../public/apple-touch-icon.png"),
    ),
    (
        "/site.webmanifest",
        "application/manifest+json",
        include_bytes!("../../public/site.webmanifest"),
    ),
    (
        "/brand/mzizi-mark.svg",
        "image/svg+xml",
        include_bytes!("../../public/brand/mzizi-mark.svg"),
    ),
];

const SHOWN: [&str; 9] = [
    "button",
    "badge",
    "alert",
    "card",
    "progress",
    "separator",
    "markdown-renderer",
    "safe-area-frame",
    "chart",
];

/// The beta's own layout sheet. Reads only tokens.
const BETA_CSS: &str = include_str!("../assets/beta.css");

/// A text run the shell escapes as itself, replaced with page HTML after rendering.
const SLOT: &str = "MZIZIBETASLOT";

// ── Small builders over the Roots element tree ───────────────────────────────

fn el(tag: &'static str, attrs: &[(&str, &str)], children: Vec<Node>) -> Node {
    Node::element(tag, attrs, children)
}

fn txt(value: &str) -> Node {
    Node::text(value)
}

/// `tag` with `attrs` around HTML that is already rendered (a component's `render` output).
fn wrap(tag: &'static str, attrs: &[(&str, &str)], inner: &str) -> String {
    render_to_string(&[el(tag, attrs, vec![txt(SLOT)])]).replacen(SLOT, inner, 1)
}

fn html(nodes: &[Node]) -> String {
    render_to_string(nodes)
}

fn markdown(content: &str, heading_base: u8) -> String {
    markdown_renderer::render(&markdown_renderer::RenderProps {
        content: content.to_owned(),
        heading_base,
        ..markdown_renderer::RenderProps::default()
    })
}

fn section(id: &str, title: &str, body: &str) -> String {
    let head = html(&[el("h2", &[("id", id)], vec![txt(title)])]);
    wrap(
        "section",
        &[("data-slot", "beta-section"), ("aria-labelledby", id)],
        &format!("{head}{body}"),
    )
}

/// One specimen: a caption and the rendered markup in a frame.
fn specimen(caption: &str, inner: &str) -> String {
    let cap = html(&[el(
        "p",
        &[("data-slot", "beta-caption")],
        vec![txt(caption)],
    )]);
    let frame = wrap("div", &[("data-slot", "beta-frame")], inner);
    wrap(
        "div",
        &[("data-slot", "beta-specimen")],
        &format!("{cap}{frame}"),
    )
}

fn grid(items: &[String]) -> String {
    wrap("div", &[("data-slot", "beta-grid")], &items.concat())
}

fn status_badge(outcome: Outcome) -> String {
    wrap(
        "span",
        &[
            ("data-slot", "beta-status"),
            ("data-outcome", outcome.slug()),
        ],
        &badge::render(&badge::RenderProps {
            variant: match outcome {
                Outcome::Pass => badge::BadgeVariant::Secondary,
                Outcome::Fail => badge::BadgeVariant::Destructive,
                Outcome::Skip | Outcome::Gap => badge::BadgeVariant::Outline,
            },
            text: outcome.label().to_owned(),
            ..badge::RenderProps::default()
        }),
    )
}

fn button(label: &str, variant: &str, size: &str) -> Node {
    el(
        "button",
        &[
            ("type", "button"),
            ("data-slot", "button"),
            ("data-variant", variant),
            ("data-size", size),
        ],
        vec![txt(label)],
    )
}

fn link_button(label: &str, href: &str, variant: &str) -> Node {
    el(
        "a",
        &[
            ("data-slot", "button"),
            ("data-variant", variant),
            ("data-size", "default"),
            ("href", href),
        ],
        vec![txt(label)],
    )
}

// ── The site ─────────────────────────────────────────────────────────────────

/// Where this build came from, shown on every page.
#[derive(Debug, Clone, Default)]
pub struct Build {
    /// The branch or ref the image was built from.
    pub label: String,
    /// The commit of this repository the image was built from.
    pub sha: String,
}

/// Where the beta's own source lives.
const SOURCE_URL: &str = "https://github.com/mzizi-dev/mzizi-site/tree/main/beta";

/// mzizi.dev's own stylesheet and the pages it renders, from `scripts/site-assets.sh`. The
/// server reads them from its data directory when it starts.
#[derive(Debug, Clone, Default)]
pub struct SiteAssets {
    /// The compiled `src/styles/site.css`, the stylesheet mzizi.dev serves.
    pub css: String,
    /// mzizi.dev's own render of some pages, as `(name, html)`, for the alignment check.
    pub reference: Vec<(String, String)>,
    /// What mzizi.dev's API pages read from api.mzizi.dev when the beta was built, as
    /// `(name, json)`, and when it was read. Empty where the build had no network.
    pub api: Vec<(String, String)>,
    pub api_read_at: String,
    /// The styles Astro inlines into mzizi.dev's pages, served as `/assets/pages.css`.
    pub pages_css: String,
}

impl SiteAssets {
    fn api(&self, name: &str) -> Option<serde_json::Value> {
        self.api
            .iter()
            .find(|(n, _)| n == name)
            .and_then(|(_, json)| serde_json::from_str(json).ok())
    }

    /// The attribute mzizi.dev's pages scope the mineral strip's styles with, or empty where no
    /// reference page was built.
    fn strip(&self) -> String {
        self.reference
            .iter()
            .find_map(|(_, html)| chrome::strip_scope(html))
            .unwrap_or_default()
    }
}

struct Site {
    build: Build,
    /// `/v1/brand`, the registry's sizes by screen and when they were read, where the build
    /// read them: the data mzizi.dev's `/tokens` draws from.
    brand: Option<(serde_json::Value, Vec<tokens::SizeLayer>, String)>,
    /// mzizi.dev's `/components` body, lede and description, drawn from the same answers.
    mzizi_components: Option<(String, String, String)>,
    /// mzizi.dev's overview body, drawn from the same answers.
    mzizi_overview: Option<String>,
    css_loaded: String,
    tokens: &'static str,
    theme: &'static str,
    icons: Vec<(String, String)>,
    suites: Vec<Check>,
    /// The attribute mzizi.dev scopes the mineral strip's styles with (`SiteAssets::strip`).
    strip: String,
}

/// A page: its path, its title, the paragraph under the title, its body.
#[derive(Default)]
struct Page {
    path: &'static str,
    title: String,
    lede: &'static str,
    body: String,
    /// Set on a page that is mzizi.dev's own page drawn in Rust: its eyebrow and description
    /// as mzizi.dev gives them. Empty on the beta's own pages, which say "Beta".
    eyebrow: &'static str,
    description: &'static str,
    /// mzizi.dev's `<Site bare>`: the body is the whole of `<main>`.
    bare: bool,
}

/// The paths the beta renders itself. Every other mzizi.dev link goes to mzizi.dev.
pub const SERVED: [&str; 7] = [
    "/",
    "/beta",
    "/components",
    "/identity",
    "/tokens",
    "/checks",
    "/search",
];

/// The stylesheets every page loads: the registry's (for the Roots specimens), then mzizi.dev's
/// own, then the beta's layout for its specimens.
const STYLESHEETS: [&str; 5] = [
    "/assets/tokens.min.css",
    "/assets/floor.min.css",
    "/assets/mzizi-theme.min.css",
    "/assets/site.css",
    "/assets/beta.css",
];

/// The stylesheets of a page that is one of mzizi.dev's own: mzizi.dev's alone, as it loads it,
/// and the beta's few rules for the popover menu and search.
const MZIZI_STYLESHEETS: [&str; 3] = ["/assets/site.css", "/assets/pages.css", "/assets/beta.css"];

fn chrome(strip: &str) -> chrome::Chrome<'_> {
    chrome::Chrome {
        served: &SERVED,
        stylesheets: &STYLESHEETS,
        strip,
    }
}

fn mzizi_chrome(strip: &str) -> chrome::Chrome<'_> {
    chrome::Chrome {
        served: &SERVED,
        stylesheets: &MZIZI_STYLESHEETS,
        strip,
    }
}

impl Site {
    fn shell(&self, page: &Page) -> String {
        let ours = page.eyebrow.is_empty();
        let chrome = if ours {
            chrome(&self.strip)
        } else {
            mzizi_chrome(&self.strip)
        };
        chrome.render(&chrome::Page {
            path: page.path.to_owned(),
            title: page.title.clone(),
            description: if ours { page.lede } else { page.description }.to_owned(),
            eyebrow: Some(if ours { "Beta" } else { page.eyebrow }.to_owned()),
            lede: Some(page.lede.to_owned()),
            crumbs: Vec::new(),
            body: page.body.clone(),
            bare: page.bare,
        })
    }

    /// Where this build came from, at the top of every page body.
    fn build_line(&self) -> String {
        let rev = &registry::REV.trim()[..7];
        let text = if self.build.sha.is_empty() {
            format!(
                "Built from {}, with the registry at {rev}.",
                self.build.label
            )
        } else {
            format!(
                "Built from {} at {}, with the registry at {rev}. Source: ",
                self.build.label,
                &self.build.sha[..self.build.sha.len().min(7)],
            )
        };
        html(&[el(
            "p",
            &[("data-slot", "beta-caption")],
            vec![
                txt(&text),
                el("a", &[("href", SOURCE_URL)], vec![txt("mzizi-site/beta")]),
            ],
        )])
    }

    // ── Pages ──

    fn overview(&self, all: &[Check]) -> Page {
        let count = |o: Outcome| all.iter().filter(|c| c.outcome == o).count();
        let summary = format!(
            "{}{}{}{}",
            card_stat("Passing", count(Outcome::Pass), Outcome::Pass),
            card_stat("Failing", count(Outcome::Fail), Outcome::Fail),
            card_stat("Gaps to close", count(Outcome::Gap), Outcome::Gap),
            card_stat("Not run", count(Outcome::Skip), Outcome::Skip),
        );
        let actions = html(&[el(
            "div",
            &[("data-slot", "beta-actions")],
            vec![
                link_button("See every check", "/checks", "default"),
                link_button("Components", "/components", "outline"),
            ],
        )]);
        let about = markdown(
            "This is where new Mzizi work is tried before it ships. It wears mzizi.dev's own header, menu and footer on mzizi.dev's own stylesheet, and every page is drawn in Rust: the chrome by this server, the specimens by Mzizi Roots.\n\n\
- **Components in Rust** shows each Roots component in its states, and says which ones have the Mzizi look in Rust yet.\n\
- **Identity** shows the mark, the wordmark, the mineral strip and the icon set.\n\
- **Tokens** shows the colours, spacing, type and radii the registry ships.\n\
- **Checks** holds the Bundu floor, contrast, the pill rule and the identity against every page, holds the header, menu and footer against mzizi.dev's own, and lists the test suites the build ran.\n\n\
The pages mzizi.dev has and the beta does not draw yet link to mzizi.dev. No JavaScript runs in the page: the menu and search open without a script.",
            2,
        );
        Page {
            path: "/beta",
            title: "Mzizi beta".to_owned(),
            lede: "A live test bed for new Mzizi components and the visual identity, drawn and served by Rust.",
            body: format!(
                "{}{}{}",
                self.build_line(),
                section(
                    "summary",
                    "Checks on this build",
                    &format!("{}{actions}", grid(&[summary]))
                ),
                section("about", "What is here", &about),
            ),
            ..Page::default()
        }
    }

    fn styled(&self, slot: &str) -> bool {
        self.css_loaded.contains(&format!("[data-slot=\"{slot}\"]"))
            || self.css_loaded.contains(&format!("[data-slot={slot}]"))
    }

    fn look_note(&self, slot: &str) -> String {
        let (outcome, words) = if self.styled(slot) {
            (Outcome::Pass, "Has the Mzizi look in the Rust path")
        } else {
            (
                Outcome::Gap,
                "Unstyled in the Rust path: no Mzizi stylesheet targets it yet",
            )
        };
        let line = html(&[el("p", &[("data-slot", "beta-caption")], vec![txt(words)])]);
        wrap(
            "div",
            &[("data-slot", "beta-look")],
            &format!("{}{line}", status_badge(outcome)),
        )
    }

    /// `/`: mzizi.dev's overview where the build read the API, otherwise the beta's own.
    fn home(&self, all: &[Check]) -> Page {
        match &self.mzizi_overview {
            Some(body) => Page {
                path: "/",
                title: "Mzizi".to_owned(),
                eyebrow: "Mzizi",
                description: "Mzizi is a general-purpose programming language, built to make Rust better, the way TypeScript makes JavaScript better. It has no borrows, lifetimes or ownership in the language you write, and a harness at its core, the layer an agent reads; the aim is that you write Mzizi instead of TypeScript, Python or C++. Phase 0: four pilots have run, and none showed an advantage yet.",
                body: body.clone(),
                bare: true,
                ..Page::default()
            },
            None => Page {
                path: "/",
                ..self.overview(all)
            },
        }
    }

    fn components(&self) -> Page {
        if let Some((body, lede, description)) = &self.mzizi_components {
            return Page {
                path: "/components",
                title: "Components".to_owned(),
                eyebrow: "Components",
                description: Box::leak(description.clone().into_boxed_str()),
                lede: Box::leak(lede.clone().into_boxed_str()),
                body: body.clone(),
                bare: false,
            };
        }
        self.rust_components()
    }

    /// The Mzizi Roots components rendered in Rust in their states: the beta's own page, at
    /// `/components` where the build could not read mzizi.dev's API, and on `/identity` where
    /// it could.
    fn rust_components(&self) -> Page {
        let mut body = self.build_line();

        // Button: the Mzizi look exists (mzizi-theme.css + floor.css).
        let mut buttons = Vec::new();
        for variant in [
            "default",
            "secondary",
            "outline",
            "ghost",
            "destructive",
            "link",
        ] {
            buttons.push(specimen(
                variant,
                &html(&[button(&title_case(variant), variant, "default")]),
            ));
        }
        for size in ["sm", "default", "lg"] {
            buttons.push(specimen(
                &format!("size {size}"),
                &html(&[button("Save", "default", size)]),
            ));
        }
        body.push_str(&section(
            "button",
            "Button",
            &format!("{}{}", self.look_note("button"), grid(&buttons)),
        ));

        let badges: Vec<String> = [
            ("default", badge::BadgeVariant::Default),
            ("secondary", badge::BadgeVariant::Secondary),
            ("destructive", badge::BadgeVariant::Destructive),
            ("outline", badge::BadgeVariant::Outline),
            ("ghost", badge::BadgeVariant::Ghost),
            ("link", badge::BadgeVariant::Link),
        ]
        .into_iter()
        .map(|(name, variant)| {
            specimen(
                name,
                &badge::render(&badge::RenderProps {
                    variant,
                    text: title_case(name),
                    ..badge::RenderProps::default()
                }),
            )
        })
        .collect();
        body.push_str(&section(
            "badge",
            "Badge",
            &format!("{}{}", self.look_note("badge"), grid(&badges)),
        ));

        let alerts: Vec<String> = [
            (
                "default",
                alert::AlertVariant::Default,
                "Heads up",
                "The beta rebuilds on every merge.",
            ),
            (
                "destructive",
                alert::AlertVariant::Destructive,
                "Check failed",
                "A page lost its mineral strip.",
            ),
        ]
        .into_iter()
        .map(|(name, variant, title, text)| {
            let children = vec![
                alert::render_title(&alert::PartProps {
                    children: vec![txt(title)],
                    ..alert::PartProps::default()
                }),
                alert::render_description(&alert::PartProps {
                    children: vec![txt(text)],
                    ..alert::PartProps::default()
                }),
            ];
            specimen(
                name,
                &alert::render(&alert::RenderProps {
                    variant,
                    children,
                    ..alert::RenderProps::default()
                }),
            )
        })
        .collect();
        body.push_str(&section(
            "alert",
            "Alert",
            &format!("{}{}", self.look_note("alert"), grid(&alerts)),
        ));

        let cards: Vec<String> = [
            ("default", card::CardSize::Default, false),
            ("sm", card::CardSize::Sm, false),
            ("loading", card::CardSize::Default, true),
        ]
        .into_iter()
        .map(|(name, size, loading)| {
            let slot = |f: fn(&card::SlotProps) -> Node, text: &str| {
                f(&card::SlotProps {
                    children: vec![txt(text)],
                    ..card::SlotProps::default()
                })
            };
            let header = card::render_header(&card::SlotProps {
                children: vec![
                    slot(card::render_title, "Malachite"),
                    slot(card::render_description, "Growth and progress"),
                ],
                ..card::SlotProps::default()
            });
            specimen(
                name,
                &card::render(&card::RenderProps {
                    size,
                    loading,
                    children: vec![
                        header,
                        slot(card::render_content, "Cards hold one idea each."),
                    ],
                    ..card::RenderProps::default()
                }),
            )
        })
        .collect();
        body.push_str(&section(
            "card",
            "Card",
            &format!("{}{}", self.look_note("card"), grid(&cards)),
        ));

        let bars: Vec<String> = [
            ("0%", Some(0)),
            ("40%", Some(40)),
            ("100%", Some(100)),
            ("indeterminate", None),
        ]
        .into_iter()
        .map(|(name, value)| {
            specimen(
                name,
                &progress::render(&progress::RenderProps {
                    value,
                    max: 100,
                    ..progress::RenderProps::default()
                }),
            )
        })
        .collect();
        body.push_str(&section(
            "progress",
            "Progress",
            &format!("{}{}", self.look_note("progress"), grid(&bars)),
        ));

        let seps = vec![
            specimen(
                "horizontal",
                &separator::render(&separator::RenderProps::default()),
            ),
            specimen(
                "vertical",
                &separator::render(&separator::RenderProps {
                    orientation: separator::SeparatorOrientation::Vertical,
                    ..separator::RenderProps::default()
                }),
            ),
        ];
        body.push_str(&section(
            "separator",
            "Separator",
            &format!("{}{}", self.look_note("separator"), grid(&seps)),
        ));

        let md = markdown(
            "### Ubuntu\n\nI am because we are. **Strong**, *emphasis*, `code` and a [safe link](https://mzizi.dev/).\n\n- One\n- Two\n\n> A quotation.\n\n| Mineral | Meaning |\n| --- | --- |\n| Cobalt | Trust |\n| Gold | Warmth |",
            2,
        );
        body.push_str(&section(
            "markdown-renderer",
            "Markdown renderer",
            &format!(
                "{}{}",
                self.look_note("markdown-renderer"),
                grid(&[specimen("sample", &md)])
            ),
        ));

        let frame = safe_area_frame::render(&safe_area_frame::RenderProps {
            width: 390,
            height: 844,
            safe: [47, 0, 34, 0],
            box_px: 160,
            class: String::new(),
        });
        body.push_str(&section(
            "safe-area-frame",
            "Safe area frame",
            &format!(
                "{}{}",
                self.look_note("safe-area-frame"),
                grid(&[specimen("390 × 844, notch and home bar", &frame)])
            ),
        ));

        let chart = chart::render(&chart::RenderProps {
            loading: true,
            id: "beta-chart".to_owned(),
            ..chart::RenderProps::default()
        });
        body.push_str(&section(
            "chart",
            "Chart",
            &format!(
                "{}{}",
                self.look_note("chart"),
                grid(&[specimen("loading", &chart)])
            ),
        ));

        Page {
            path: "/components",
            title: "Components in Rust".to_owned(),
            lede: "The Mzizi Roots components, rendered in Rust in their states. Roots builds are unstyled by rule; the look comes from the registry's stylesheets.",
            body,
            ..Page::default()
        }
    }

    fn identity(&self) -> Page {
        let mut body = self.build_line();
        let img = html(&[el(
            "img",
            &[
                ("src", "/brand/mzizi-mark.svg"),
                ("alt", "The Mzizi mark"),
                ("width", "160"),
                ("height", "160"),
            ],
            vec![],
        )]);
        let mark = specimen(
            "mark: a tree whose roots mirror its crown, in hematite",
            &wrap("div", &[("data-slot", "beta-surface")], &img),
        );
        let wordmark = specimen(
            "wordmark",
            &html(&[el(
                "p",
                &[("data-slot", "beta-wordmark")],
                vec![txt("Mzizi")],
            )]),
        );
        body.push_str(&section(
            "mark",
            "Mark and wordmark",
            &format!(
                "{}{}",
                markdown(
                    "The mark is `public/brand/mzizi-mark.svg` in mzizi-site, the one mzizi.dev shows. It draws itself in hematite and switches to the dark value in a dark colour scheme.",
                    3
                ),
                grid(&[mark, wordmark])
            ),
        ));

        let light = css::block_vars(self.tokens, ":root");
        let dark = checks::themes(self.tokens)
            .into_iter()
            .find(|(t, _)| *t == "dark")
            .map(|(_, v)| v)
            .unwrap_or_default();
        let swatches: Vec<String> = MINERALS
            .iter()
            .map(|m| {
                let token = format!("--mineral-{m}");
                let l = css::resolve(&format!("var({token})"), &light).unwrap_or_default();
                let d = css::resolve(&format!("var({token})"), &dark).unwrap_or_default();
                let chip = html(&[el(
                    "div",
                    &[("data-slot", "beta-swatch"), ("data-mineral", m)],
                    vec![],
                )]);
                let words = html(&[el(
                    "p",
                    &[("data-slot", "beta-caption")],
                    vec![txt(&format!("{token}: {l} light, {d} dark"))],
                )]);
                specimen(&title_case(m), &format!("{chip}{words}"))
            })
            .collect();
        body.push_str(&section(
            "minerals",
            "The mineral strip",
            &format!(
                "{}{}",
                markdown(
                    "The seven minerals run down the left edge of every page, in this order. The strip is a branding choice and keeps its name.",
                    3
                ),
                grid(&swatches)
            ),
        ));

        let glyphs: Vec<String> = self
            .icons
            .iter()
            .map(|(name, path)| {
                let svg = html(&[el(
                    "svg",
                    &[
                        ("viewBox", "0 0 24 24"),
                        ("width", "28"),
                        ("height", "28"),
                        ("fill", "none"),
                        ("stroke", "currentColor"),
                        ("stroke-width", "1.75"),
                        ("stroke-linecap", "round"),
                        ("stroke-linejoin", "round"),
                        ("aria-hidden", "true"),
                    ],
                    vec![el("path", &[("d", path)], vec![])],
                )]);
                let cap = html(&[el("p", &[("data-slot", "beta-caption")], vec![txt(name)])]);
                wrap("div", &[("data-slot", "beta-icon")], &format!("{svg}{cap}"))
            })
            .collect();
        let count = format!(
            "{} glyphs from site-icons.ts, drawn at 1.75 weight with round caps and joins.",
            self.icons.len()
        );
        body.push_str(&section(
            "icons",
            "Icons",
            &format!(
                "{}{}",
                html(&[el("p", &[], vec![txt(&count)])]),
                wrap("div", &[("data-slot", "beta-icons")], &glyphs.concat())
            ),
        ));
        if self.mzizi_components.is_some() {
            // `/components` is mzizi.dev's page on this build; the Rust specimens move here.
            body.push_str(&section(
                "rust-components",
                "Components in Rust",
                &self.rust_components().body,
            ));
        }
        if self.brand.is_some() {
            // `/tokens` is mzizi.dev's page on this build; the registry's raw values move here.
            body.push_str(&section(
                "token-values",
                "Token values on this build",
                &self.token_values().body,
            ));
        }
        Page {
            path: "/identity",
            title: "Identity".to_owned(),
            lede: "The mark, the wordmark, the mineral strip and the icon set, as the registry ships them on this build.",
            body,
            ..Page::default()
        }
    }

    fn tokens_page(&self) -> Page {
        if let Some(body) = self
            .brand
            .as_ref()
            .and_then(|(brand, layers, at)| tokens::body(brand, layers, at))
        {
            return Page {
                path: "/tokens",
                title: "Colour, type and space".to_owned(),
                eyebrow: "Design tokens",
                description: "The Mzizi design tokens: 21 colour families across minerals, heritage and experimental, plus the surface ladder, semantic roles, typography, spacing, radii and component specs.",
                lede: "The fixed ground every Mzizi component is rendered and contract-tested against. Twenty-one colour families, each with a light value and a dark one, and most with a place they came from — plus the surfaces, type, spacing and dimensions this very page is built out of.",
                body,
                bare: false,
            };
        }
        self.token_values()
    }

    /// The custom properties of the registry's tokens.css on this build: the beta's own page,
    /// shown at `/tokens` where the build could not read mzizi.dev's API, and on `/identity`
    /// where it could.
    fn token_values(&self) -> Page {
        let mut body = self.build_line();
        let vars = css::block_vars(self.tokens, ":root");
        let mut colours = Vec::new();
        let mut rows: Vec<(String, String, String)> = Vec::new();
        for (name, value) in &vars {
            let resolved = css::resolve(value, &vars).unwrap_or_else(|| value.clone());
            if css::hex(&resolved).is_some() && !name.contains("chart") {
                let chip = html(&[el(
                    "div",
                    &[("data-slot", "beta-swatch"), ("data-token", &name[2..])],
                    vec![],
                )]);
                let words = html(&[el(
                    "p",
                    &[("data-slot", "beta-caption")],
                    vec![txt(&format!("{name}: {resolved}"))],
                )]);
                colours.push(wrap(
                    "div",
                    &[("data-slot", "beta-token")],
                    &format!("{chip}{words}"),
                ));
            } else if [
                "--space-",
                "--r-",
                "--fs-",
                "--lh-",
                "--target-",
                "--inset-",
                "--gap-",
            ]
            .iter()
            .any(|p| name.starts_with(p))
            {
                let group = name[2..].split('-').next().unwrap_or_default().to_owned();
                rows.push((group, name.clone(), resolved));
            }
        }
        body.push_str(&section(
            "colours",
            "Colours",
            &wrap("div", &[("data-slot", "beta-tokens")], &colours.concat()),
        ));
        let table_rows: Vec<Node> = rows
            .iter()
            .map(|(_, name, value)| {
                el(
                    "tr",
                    &[],
                    vec![
                        el("td", &[], vec![el("code", &[], vec![txt(name)])]),
                        el("td", &[], vec![txt(value)]),
                    ],
                )
            })
            .collect();
        let table = html(&[el(
            "div",
            &[("data-slot", "beta-table")],
            vec![el(
                "table",
                &[],
                vec![
                    el(
                        "thead",
                        &[],
                        vec![el(
                            "tr",
                            &[],
                            vec![
                                el("th", &[("scope", "col")], vec![txt("Token")]),
                                el("th", &[("scope", "col")], vec![txt("Value")]),
                            ],
                        )],
                    ),
                    el("tbody", &[], table_rows),
                ],
            )],
        )]);
        body.push_str(&section(
            "scales",
            "Spacing, type, radii and floors",
            &table,
        ));
        Page {
            path: "/tokens",
            title: "Tokens".to_owned(),
            lede: "The custom properties in tokens.css on this build, light theme values.",
            body,
            ..Page::default()
        }
    }

    fn checks_page(&self, all: &[Check]) -> Page {
        let mut body = self.build_line();
        let mut groups: Vec<&str> = Vec::new();
        for c in all {
            if !groups.contains(&c.group.as_str()) {
                groups.push(&c.group);
            }
        }
        // Groups with a failure first, then the rest in order.
        groups.sort_by_key(|g| {
            !all.iter()
                .any(|c| c.group == *g && c.outcome == Outcome::Fail)
        });
        for (i, group) in groups.iter().enumerate() {
            let mut rows = String::new();
            let mut items: Vec<&Check> = all.iter().filter(|c| c.group == *group).collect();
            items.sort_by_key(|c| match c.outcome {
                Outcome::Fail => 0,
                Outcome::Gap => 1,
                Outcome::Skip => 2,
                Outcome::Pass => 3,
            });
            for c in items {
                let name = html(&[el("td", &[], vec![txt(&c.name)])]);
                let mut detail_nodes = vec![txt(&c.detail)];
                if let Some(log) = &c.log {
                    detail_nodes.push(txt(" "));
                    detail_nodes.push(el(
                        "a",
                        &[("href", &format!("/{log}"))],
                        vec![txt("Full log")],
                    ));
                }
                let detail = html(&[el("td", &[], detail_nodes)]);
                let status = wrap("td", &[], &status_badge(c.outcome));
                rows.push_str(&wrap("tr", &[], &format!("{status}{name}{detail}")));
            }
            let head = html(&[el(
                "thead",
                &[],
                vec![el(
                    "tr",
                    &[],
                    vec![
                        el("th", &[("scope", "col")], vec![txt("Result")]),
                        el("th", &[("scope", "col")], vec![txt("Check")]),
                        el("th", &[("scope", "col")], vec![txt("Measured")]),
                    ],
                )],
            )]);
            let table = wrap(
                "div",
                &[("data-slot", "beta-table")],
                &wrap(
                    "table",
                    &[],
                    &format!("{head}{}", wrap("tbody", &[], &rows)),
                ),
            );
            body.push_str(&section(&format!("group-{i}"), group, &table));
        }
        Page {
            path: "/checks",
            title: "Checks".to_owned(),
            lede: "The Bundu floor, contrast, the pill rule and the identity, held to this build. Failing checks come first.",
            body,
            ..Page::default()
        }
    }

    fn not_found(&self) -> Page {
        let c = chrome(&self.strip);
        let body = format!(
            "<p>The address may have been typed with a mistake, or the page may have moved. You can look for it with the search button at the top of the page, or go to one of these:</p><ul><li><a href=\"/beta\">About this beta</a></li><li><a href=\"{}\">mzizi.dev's front page</a></li><li><a href=\"/components\">The components in Rust</a></li><li><a href=\"{}\">The language</a></li><li><a href=\"{}\">The command line tools</a></li><li><a href=\"{}\">Agent skills</a></li></ul><p>If you are an agent, <a href=\"{}\"><code>/llms.txt</code></a> lists everything mzizi.dev holds.</p>",
            chrome::MZIZI_DEV,
            c.href("/language"),
            c.href("/cli"),
            c.href("/skills"),
            c.href("/llms.txt"),
        );
        Page {
            path: "/404",
            title: "Not found".to_owned(),
            lede: "There is no page at this address.",
            body,
            ..Page::default()
        }
    }

    /// The beta's own sheet, with one rule per mineral and per colour token for the swatches.
    fn beta_css(&self) -> String {
        // Each sample is painted with the value its caption prints, read from the registry's
        // tokens.css on this build, so a sample cannot disagree with its own label whatever
        // mzizi.dev's stylesheet sets the same custom property to.
        let mut out = BETA_CSS.to_owned();
        let vars = css::block_vars(self.tokens, ":root");
        for m in MINERALS {
            if let Some(hex) = css::resolve(&format!("var(--mineral-{m})"), &vars)
                .filter(|v| css::hex(v).is_some())
            {
                let _ = writeln!(
                    out,
                    "[data-slot=\"beta-swatch\"][data-mineral=\"{m}\"] {{ background: {hex}; }}"
                );
            }
        }
        for (name, value) in &vars {
            let token = &name[2..];
            let resolved = css::resolve(value, &vars).filter(|v| css::hex(v).is_some());
            if let Some(hex) = resolved {
                if token.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
                    let _ = writeln!(
                        out,
                        "[data-slot=\"beta-swatch\"][data-token=\"{token}\"] {{ background: {hex}; }}"
                    );
                }
            }
        }
        out
    }
}

fn card_stat(label: &str, n: usize, outcome: Outcome) -> String {
    let number = html(&[el(
        "p",
        &[("data-slot", "beta-stat")],
        vec![txt(&n.to_string())],
    )]);
    let content = card::render_content(&card::SlotProps {
        children: vec![txt(label)],
        ..card::SlotProps::default()
    });
    wrap(
        "div",
        &[
            ("data-slot", "beta-specimen"),
            ("data-outcome", outcome.slug()),
        ],
        &format!(
            "{number}{}",
            card::render(&card::RenderProps {
                size: card::CardSize::Sm,
                children: vec![content],
                ..card::RenderProps::default()
            })
        ),
    )
}

fn title_case(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map_or_else(String::new, |c| {
        c.to_uppercase().collect::<String>() + chars.as_str()
    })
}

/// One file the server answers with: its content type and its bytes.
#[derive(Debug, Clone)]
pub struct Asset {
    /// The `Content-Type` header.
    pub content_type: &'static str,
    /// The body.
    pub body: Vec<u8>,
}

/// The whole site, rendered: every path it serves, and every check with its result.
#[derive(Debug, Clone)]
pub struct Rendered {
    /// Path (with its leading `/`) to file. Pages are at `/`, `/components/` and so on.
    pub files: BTreeMap<String, Asset>,
    /// The page served for any other path, with status 404.
    pub not_found: Asset,
    /// Every check, in the order the checks page lists its groups.
    pub checks: Vec<Check>,
    /// Each page's path, title and text, for `/search`.
    pub index: Vec<(String, String, String)>,
    /// The attribute the mineral strip's styles are scoped with, for the search page.
    strip: String,
}

impl Rendered {
    /// The search page for `query`: the beta's pages whose title or text holds every word, then
    /// mzizi.dev's pages whose name does. An empty query lists them all.
    #[must_use]
    pub fn search(&self, query: &str) -> String {
        let words: Vec<String> = query
            .split_whitespace()
            .map(str::to_lowercase)
            .filter(|w| !w.is_empty())
            .collect();
        let matches = |hay: &str| {
            let hay = hay.to_lowercase();
            words.iter().all(|w| hay.contains(w.as_str()))
        };
        let mut items = String::new();
        let mut found = 0;
        for (path, title, text) in &self.index {
            if words.is_empty() || matches(title) || matches(text) {
                found += 1;
                let snippet = words
                    .first()
                    .and_then(|w| text.to_lowercase().find(w.as_str()))
                    .map_or_else(
                        || text.chars().take(160).collect::<String>(),
                        |at| {
                            let start = (0..=at.saturating_sub(60))
                                .rev()
                                .find(|i| text.is_char_boundary(*i))
                                .unwrap_or(0);
                            text[start..].chars().take(160).collect()
                        },
                    );
                let _ = write!(
                    items,
                    "<li><a href=\"{}\">{}</a> <span data-slot=\"beta-caption\">on the beta</span><p>{}…</p></li>",
                    mzizi_roots::escape(path),
                    mzizi_roots::escape(title),
                    mzizi_roots::escape(snippet.trim())
                );
            }
        }
        for (path, label) in chrome::NAV {
            if SERVED.contains(&path) {
                continue;
            }
            if words.is_empty() || matches(label) || matches(path) {
                found += 1;
                let _ = write!(
                    items,
                    "<li><a href=\"{}{path}\">{label}</a> <span data-slot=\"beta-caption\">on mzizi.dev</span></li>",
                    chrome::MZIZI_DEV
                );
            }
        }
        let shown = mzizi_roots::escape(query);
        let lead = if words.is_empty() {
            "Every page on the beta, and the mzizi.dev pages the beta does not draw yet.".to_owned()
        } else if found == 0 {
            format!("Nothing on the beta matches \u{201c}{shown}\u{201d}.")
        } else {
            format!("{found} pages match \u{201c}{shown}\u{201d}.")
        };
        let body = format!(
            "<form action=\"/search\" method=\"get\" role=\"search\" data-slot=\"beta-search\"><label for=\"q\">Search the beta</label><input id=\"q\" name=\"q\" type=\"search\" value=\"{shown}\"><button type=\"submit\" data-slot=\"button\" data-variant=\"default\" data-size=\"default\">Search</button></form><p>{lead}</p><ul data-slot=\"beta-results\">{items}</ul>"
        );
        chrome(&self.strip).render(&chrome::Page {
            path: "/search".to_owned(),
            title: "Search".to_owned(),
            description: "Search the beta.".to_owned(),
            eyebrow: Some("Beta".to_owned()),
            lede: Some("Searched on the server, in Rust. No script runs in the page.".to_owned()),
            crumbs: Vec::new(),
            body,
            bare: false,
        })
    }

    /// Whether any page failed the shell or identity checks.
    #[must_use]
    pub fn pages_failed(&self) -> bool {
        self.checks
            .iter()
            .any(|c| c.group.starts_with("Page ") && c.outcome == Outcome::Fail)
    }
}

const HTML: &str = "text/html; charset=utf-8";

/// Renders every page and runs every check. `suites` are the test suite results the image build
/// recorded, if any.
#[must_use]
pub fn render(build: Build, suites: Vec<Check>, assets: &SiteAssets) -> Rendered {
    let brand = assets.api("brand").and_then(|brand| {
        let globals = assets.api("mzizi-tokens-globals")?;
        // The registry item carries its stylesheet as a file; mzizi.dev reads the one named
        // globals.css.
        let css = globals
            .get("files")?
            .as_array()?
            .iter()
            .find(|f| {
                f.get("path")
                    .and_then(|p| p.as_str())
                    .is_some_and(|p| p.ends_with("globals.css"))
            })?
            .get("content")?
            .as_str()?
            .to_owned();
        let layers = tokens::size_layers(&css)?;
        Some((brand, layers, assets.api_read_at.clone()))
    });
    let mzizi_components = (|| {
        components_page::body(
            &assets.api("ui")?,
            &assets.api("architecture")?,
            &assets.api("rust")?,
            &assets.api("previews").unwrap_or_default(),
            &assets.api_read_at,
        )
    })();
    let mzizi_overview = (|| {
        overview_page::body(
            &assets.api("ui")?,
            &assets.api("rust")?,
            assets.api("cli").as_ref(),
            &assets.api_read_at,
            &SERVED,
        )
    })();
    let site = Site {
        brand,
        mzizi_components,
        mzizi_overview,
        build,
        css_loaded: SHEETS.iter().map(|(_, css)| *css).collect(),
        tokens: registry::TOKENS,
        theme: registry::THEME,
        icons: icons::parse(registry::SITE_ICONS),
        suites,
        strip: assets.strip(),
    };

    let mut base_checks = Vec::new();
    base_checks.extend(checks::floor_checks(site.tokens));
    base_checks.extend(checks::contrast_checks(site.tokens));
    base_checks.extend(checks::pill_checks(site.tokens, site.theme));
    if site.icons.is_empty() {
        base_checks.push(Check {
            group: "Identity".to_owned(),
            name: "Icon set read".to_owned(),
            outcome: Outcome::Fail,
            detail: "No glyphs found in site-icons.ts".to_owned(),
            log: None,
        });
    }
    for slot in SHOWN {
        let styled = site.styled(slot);
        base_checks.push(Check {
            group: "Mzizi look in the Rust path".to_owned(),
            name: slot.to_owned(),
            outcome: if styled { Outcome::Pass } else { Outcome::Gap },
            detail: if styled {
                format!("A registry stylesheet targets [data-slot=\"{slot}\"]")
            } else {
                format!("No registry stylesheet targets [data-slot=\"{slot}\"] yet")
            },
            log: None,
        });
    }
    base_checks.extend(site.suites.iter().cloned());
    base_checks.extend(alignment_checks(assets));

    // Pass 1: every page, to check them. The overview and checks pages change only in their
    // counts and rows between passes, not in their structure.
    let draft = |checks: &[Check]| {
        vec![
            site.home(checks),
            site.overview(checks),
            site.components(),
            site.identity(),
            site.tokens_page(),
            site.checks_page(checks),
            site.not_found(),
        ]
    };
    let mut page_checks = Vec::new();
    for page in draft(&base_checks) {
        let shell = site.shell(&page);
        page_checks.extend(body_alignment(&page, &shell, assets));
        page_checks.extend(checks::page_checks(page.path, &shell));
    }
    let mut all = base_checks;
    all.extend(page_checks);

    // Pass 2: the pages as served.
    let mut files = BTreeMap::new();
    let mut not_found = None;
    let mut index = Vec::new();
    for page in draft(&all) {
        if page.path != "/404" {
            index.push((
                page.path.to_owned(),
                page.title.clone(),
                plain_text(&page.body),
            ));
        }
        let asset = Asset {
            content_type: HTML,
            body: site.shell(&page).into_bytes(),
        };
        if page.path == "/404" {
            not_found = Some(asset);
        } else {
            files.insert(page.path.to_owned(), asset);
        }
    }
    for (name, css) in SHEETS {
        files.insert(
            format!("/assets/{name}"),
            Asset {
                content_type: "text/css; charset=utf-8",
                body: css.as_bytes().to_vec(),
            },
        );
    }
    files.insert(
        "/assets/site.css".to_owned(),
        Asset {
            content_type: "text/css; charset=utf-8",
            body: assets.css.as_bytes().to_vec(),
        },
    );
    files.insert(
        "/assets/pages.css".to_owned(),
        Asset {
            content_type: "text/css; charset=utf-8",
            body: assets.pages_css.as_bytes().to_vec(),
        },
    );
    for (path, content_type, body) in PUBLIC {
        files.insert(
            path.to_owned(),
            Asset {
                content_type,
                body: body.to_vec(),
            },
        );
    }
    files.insert(
        "/assets/beta.css".to_owned(),
        Asset {
            content_type: "text/css; charset=utf-8",
            body: site.beta_css().into_bytes(),
        },
    );
    files.insert(
        "/robots.txt".to_owned(),
        Asset {
            content_type: "text/plain; charset=utf-8",
            body: b"User-agent: *\nDisallow: /\n".to_vec(),
        },
    );
    let mut report = String::from("group\tcheck\tresult\tdetail\n");
    for c in &all {
        let _ = writeln!(
            report,
            "{}\t{}\t{}\t{}",
            c.group,
            c.name,
            c.outcome.slug(),
            c.detail
        );
    }
    files.insert(
        "/checks.tsv".to_owned(),
        Asset {
            content_type: "text/tab-separated-values; charset=utf-8",
            body: report.into_bytes(),
        },
    );
    Rendered {
        files,
        not_found: not_found.unwrap_or(Asset {
            content_type: HTML,
            body: b"Not found".to_vec(),
        }),
        checks: all,
        index,
        strip: assets.strip(),
    }
}

/// A page that is one of mzizi.dev's, drawn in Rust, held against mzizi.dev's own render of it:
/// the page head and the whole body.
fn body_alignment(page: &Page, ours: &str, assets: &SiteAssets) -> Vec<Check> {
    if page.eyebrow.is_empty() {
        return Vec::new();
    }
    let name = match page.path {
        "/" => "index",
        p => &p[1..],
    };
    let Some((_, theirs)) = assets.reference.iter().find(|(n, _)| n == name) else {
        return vec![Check {
            group: "Same as mzizi.dev".to_owned(),
            name: format!("Page body of {}", page.path),
            outcome: Outcome::Fail,
            detail: format!("No render of mzizi.dev's {} to hold it against", page.path),
            log: None,
        }];
    };
    let mut out = Vec::new();
    let regions = if page.bare {
        vec![("Page body", chrome::alignment::BARE_BODY, true)]
    } else {
        vec![
            (
                "Page head",
                ("<section class=\"section-tight", "</section>"),
                false,
            ),
            ("Page body", chrome::alignment::BODY, true),
        ]
    };
    for (region, (open, close), body) in regions {
        let norm = |html: &str| {
            chrome::alignment::region(html, open, close).map(|r| {
                // mzizi.dev's filter box shows only once its script runs; the beta runs none.
                // The beta draws its own as a form the server answers; both are left out here.
                let r = &match (
                    r.find("<div class=\"finder\"")
                        .or_else(|| r.find(crate::components_page::FINDER_OPEN)),
                    r.find("<ul class=\"jump\""),
                ) {
                    (Some(a), Some(b)) if a < b => format!("{}{}", &r[..a], &r[b..]),
                    _ => r.to_owned(),
                };
                if body {
                    chrome::alignment::normalise_body(r)
                } else {
                    chrome::alignment::normalise(r)
                }
            })
        };
        let (outcome, detail) = match (norm(ours), norm(theirs)) {
            (Some(a), Some(b)) => match chrome::alignment::first_difference(&a, &b) {
                None => (
                    Outcome::Pass,
                    format!("Same markup as mzizi.dev's {}", page.path),
                ),
                Some(diff) => (Outcome::Fail, diff),
            },
            (None, _) => (Outcome::Fail, "Missing from the beta".to_owned()),
            (_, None) => (
                Outcome::Fail,
                format!("Not found in mzizi.dev's {}", page.path),
            ),
        };
        out.push(Check {
            group: "Same as mzizi.dev".to_owned(),
            name: format!("{region} of {}", page.path),
            outcome,
            detail,
            log: None,
        });
    }
    out
}

/// The text of some HTML: tags dropped, entities left as written, spaces collapsed.
fn plain_text(html: &str) -> String {
    let mut out = String::with_capacity(html.len() / 2);
    let mut in_tag = false;
    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                out.push(' ');
            }
            c if !in_tag => out.push(c),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The Rust header, menu, page head and footer held against mzizi.dev's own pages, region by
/// region. A difference fails the check, with where it starts.
fn alignment_checks(assets: &SiteAssets) -> Vec<Check> {
    let group = "Same as mzizi.dev";
    if assets.reference.is_empty() {
        return vec![Check {
            group: group.to_owned(),
            name: "mzizi.dev's pages to compare with".to_owned(),
            outcome: Outcome::Skip,
            detail: "No reference pages: run scripts/site-assets.sh first".to_owned(),
            log: None,
        }];
    }
    let strip = assets.strip();
    let mut out = Vec::new();
    for (name, theirs) in &assets.reference {
        // The same page in the Rust chrome, with the props mzizi.dev gives it.
        let ours = chrome(&strip).render(&chrome::Page {
            path: format!("/{name}"),
            title: "Not found".to_owned(),
            lede: Some("There is no page at this address.".to_owned()),
            ..chrome::Page::default()
        });
        for (region, open, close) in chrome::alignment::REGIONS {
            if region == "Page head" && name != "404" {
                continue;
            }
            let pair = (
                chrome::alignment::region(&ours, open, close),
                chrome::alignment::region(theirs, open, close),
            );
            let (outcome, detail) = match pair {
                (Some(a), Some(b)) => {
                    let (a, b) = (
                        chrome::alignment::normalise(a),
                        chrome::alignment::normalise(b),
                    );
                    match chrome::alignment::first_difference(&a, &b) {
                        None => (Outcome::Pass, format!("Same markup as mzizi.dev's /{name}")),
                        Some(diff) => (Outcome::Fail, diff),
                    }
                }
                (None, _) => (Outcome::Fail, "Missing from the beta".to_owned()),
                (_, None) => (Outcome::Fail, format!("Not found in mzizi.dev's /{name}")),
            };
            out.push(Check {
                group: group.to_owned(),
                name: format!("{region}, against /{name}"),
                outcome,
                detail,
                log: None,
            });
        }
    }
    let same = !strip.is_empty()
        && assets
            .reference
            .iter()
            .all(|(_, html)| chrome::strip_scope(html).as_deref() == Some(strip.as_str()));
    out.push(Check {
        group: group.to_owned(),
        name: "Mineral strip styling hook".to_owned(),
        outcome: if same { Outcome::Pass } else { Outcome::Fail },
        detail: if same {
            format!("The strip carries mzizi.dev's {strip}")
        } else {
            "mzizi.dev's pages do not all scope the mineral strip's styles the same way".to_owned()
        },
        log: None,
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_passes_the_shell_and_identity_checks() {
        let site = render(Build::default(), Vec::new(), &SiteAssets::default());
        let failed: Vec<_> = site
            .checks
            .iter()
            .filter(|c| c.group.starts_with("Page ") && c.outcome == Outcome::Fail)
            .map(|c| format!("{} / {}: {}", c.group, c.name, c.detail))
            .collect();
        assert!(failed.is_empty(), "{failed:#?}");
        for path in ["/", "/components", "/identity", "/tokens", "/checks"] {
            assert!(site.files.contains_key(path), "{path} is not rendered");
        }
    }

    #[test]
    fn the_mark_is_the_tree_mzizi_dev_shows() {
        assert!(MARK_SVG.contains("a tree whose roots"));
        let site = render(Build::default(), Vec::new(), &SiteAssets::default());
        let page = String::from_utf8(site.files["/identity"].body.clone()).unwrap();
        assert!(page.contains("/brand/mzizi-mark.svg"));
        assert!(!page.contains("mzizi-mark-light"));
    }

    #[test]
    fn the_registry_tokens_hold_the_floor_and_contrast() {
        let site = render(Build::default(), Vec::new(), &SiteAssets::default());
        let failed: Vec<_> = site
            .checks
            .iter()
            .filter(|c| {
                (c.group.starts_with("Bundu floor") || c.group.starts_with("Contrast"))
                    && c.outcome == Outcome::Fail
            })
            .map(|c| format!("{} / {}: {}", c.group, c.name, c.detail))
            .collect();
        assert!(failed.is_empty(), "{failed:#?}");
    }
}
