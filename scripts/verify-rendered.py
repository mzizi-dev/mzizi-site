#!/usr/bin/env python3
"""Prove the built pages actually rendered, with every <script> removed.

This exists because of a specific failure. `mzizi-console` shipped a page that
was blank in a browser: the bundle loaded, the fetch returned 200, nothing
threw, and CI was green — because nothing in the pipeline ever asked whether
anything had been RENDERED. A 200 and a passing build are both compatible with
an empty page.

So this script does not check status codes or file sizes. It strips every
<script> element out of the built HTML and then looks for the actual content a
reader came for: named components, node titles, covenants, hex values, and the
counts. If the data source were to disappear, or a loop were to render nothing,
or a page were to move to a client-side fetch, these assertions fail.

Usage:  python3 scripts/verify-rendered.py [dist-dir]
"""

from __future__ import annotations

import html
import pathlib
import re
import sys

DIST = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "dist")

# The registry's own numbers. Kept here deliberately rather than read from the
# API: if the corpus really grows, that is a change someone should make on
# purpose, in a commit, with the number in the diff.
EXPECTED_COMPONENTS = 741
EXPECTED_NODES = 8
EXPECTED_RUNGS = 5
EXPECTED_STRANDS = 6
EXPECTED_FAMILIES = 21

failures: list[str] = []
notes: list[str] = []


def text_without_scripts(page: str, quiet: bool = False) -> str:
    """The page as a reader with JavaScript switched off would receive it."""
    raw = (DIST / page).read_text(encoding="utf-8")
    if "<script" in raw and not quiet:
        notes.append(f"{page}: contains <script>; stripping it before every check")
    stripped = re.sub(r"<script\b.*?</script\b[^>]*>", "", raw, flags=re.S | re.I)
    return stripped


def check(page: str, label: str, condition: bool, detail: str = "") -> None:
    status = "ok  " if condition else "FAIL"
    line = f"  [{status}] {label}"
    if detail:
        line += f" — {detail}"
    print(line)
    if not condition:
        failures.append(f"{page}: {label} {detail}".strip())


def count(pattern: str, body: str) -> int:
    return len(re.findall(pattern, body, flags=re.I))


# --- /components ---------------------------------------------------------
print("components.html")
body = text_without_scripts("components.html")
plain = html.unescape(re.sub(r"<[^>]+>", " ", body))

cards = count(r"<article class=\"component\"", body)
check("components.html", f"{EXPECTED_COMPONENTS} component cards in the HTML",
      cards == EXPECTED_COMPONENTS, f"found {cards}")

installs = count(r"npx (?:@nyuchi/mzizi-cli add|shadcn@latest add https://api\.mzizi\.dev/v1/ui/)", body)
check("components.html", "one install command per component",
      installs >= EXPECTED_COMPONENTS, f"found {installs}")

# The page may NAME the retired form in prose ("…is retired"); what it must
# never do is tell somebody to install from it.
check("components.html", "no retired mzizi.dev/api/v1 install form",
      not re.search(r"add\s+(https://)?mzizi\.dev/api/v1", body))

# Named components from opposite ends of the corpus, and one from a rung.
for name in ("accessibility-audit", "accordion", "date-picker", "ai-chat",
             "circuit-breaker", "webhook-card"):
    check("components.html", f"component “{name}” is named on the page",
          f">{name}<" in body or f"/v1/ui/{name}" in body)

for node_title in ("Primitives", "Brand components", "Safety rails",
                   "Resilience patterns", "Pages", "Shell", "Assurance"):
    check("components.html", f"node “{node_title}” heading rendered",
          node_title in plain)

check("components.html", "the corpus total is printed", str(EXPECTED_COMPONENTS) in plain)

check("components.html", "the Mzizi Roots section leads the page",
      0 <= plain.find("Mzizi Roots: the Rust components") < plain.find("Every component"))
roots = count(r'<ul class="roots-list">', body)
check("components.html", "the Roots list is rendered", roots == 1)
rust_cards = count(r"data-rust=\"1\"", body)
check("components.html", "Rust components carry a Rust flag", rust_cards >= 1, f"found {rust_cards}")
check("components.html", "every card links to its own page",
      count(r'<h3> ?<a href="/components/', body) >= EXPECTED_COMPONENTS)

# --- /components/<name> --------------------------------------------------
print("\ncomponents/<name>.html")
detail_pages = sorted((DIST / "components").glob("*.html"))
check("components/", f"{EXPECTED_COMPONENTS} component pages built",
      len(detail_pages) == EXPECTED_COMPONENTS, f"found {len(detail_pages)}")
rust_pages = 0
failures_before = len(failures)
for page in detail_pages:
    rel = f"components/{page.name}"
    body = text_without_scripts(rel, quiet=True)
    if "<pre><code>" not in body and "ships no source file" not in body:
        check(rel, "renders its source, or says it has none", False)
    # mz add, or the shadcn line for the base layer and the theme, which mz has no installer for.
    name = page.name.removesuffix(".html")
    if f"npx @nyuchi/mzizi-cli add {name}" not in body and f"npx shadcn@latest add https://api.mzizi.dev/v1/ui/{name}" not in body:
        check(rel, "prints its install command", False)
    rust_at = body.find("Mzizi Roots: the Rust implementation")
    if rust_at >= 0:
        rust_pages += 1
        if not 0 <= rust_at < body.find('id="react"'):
            check(rel, "the Rust implementation comes before the React build", False)
check("components/", "every page renders its source (or says it has none) and its install command",
      len(failures) == failures_before)
check("components/", "some pages lead with a Rust implementation", rust_pages > 0, f"{rust_pages} Rust pages")

body = text_without_scripts("components/button.html")
plain = html.unescape(re.sub(r"<[^>]+>", " ", body))
check("components/button.html", "button leads with its Rust source",
      "Mzizi Roots: the Rust implementation" in plain and "button.rs" in plain)
check("components/button.html", "button shows its React source too",
      'import { Slot } from "radix-ui"' in plain and "React build" in plain)
for fact in ("Owner", "Collection", "npm dependencies", "Registry dependencies"):
    check("components/button.html", f"“{fact}” is shown", fact in plain)
body = text_without_scripts("components/accordion.html")
check("components/accordion.html", "a React-only component says it has no Rust yet",
      "No Rust implementation yet." in body)

# --- /skills -------------------------------------------------------------
print("\nskills")
body = text_without_scripts("skills.html")
skill_cards = count(r'<a href="/skills/', body)
skill_pages = sorted((DIST / "skills").glob("*.html"))
check("skills.html", "one card per skill page", skill_cards == len(skill_pages) > 0,
      f"{skill_cards} cards, {len(skill_pages)} pages")
# Any skill page, not a named one: the set is whatever /v1/skills serves at the
# gateway's pin, and skills are renamed and removed between releases (0.8.0
# consolidates them to five).
if skill_pages:
    first = str(skill_pages[0].relative_to(DIST))
    body = text_without_scripts(first)
    check(first, "the skill body is rendered as HTML", "<h1" in body or "<h2" in body)

# --- /cli, /playground, /observability -----------------------------------
print("\ncli, playground, observability")
body = html.unescape(re.sub(r"<[^>]+>", " ", text_without_scripts("cli.html")))
check("cli.html", "mz add comes before the shadcn path",
      0 <= body.find("npx @nyuchi/mzizi-cli add") < body.find("npx shadcn@latest add https://api.mzizi.dev/v1/ui/"))
check("cli.html", "the Rust path", "/v1/rs/<name>" in body)
check("cli.html", "mz add names the release it ships in",
      "mz add" in body and "@nyuchi/mzizi-cli" in body and "0.6.0" in body)
check("cli.html", "the MCP gate is named as the Fundi tools only",
      "mzizi_execute" in body and "mzizi_feedback" in body and re.search(r"fundi\s+operation", body))
check("cli.html", "mz check --agent", "mz check --agent" in body)

# --- /ecosystem: the seven engineering constraints, in canonical order -----
eco = html.unescape(re.sub(r"<[^>]+>", " ", text_without_scripts("ecosystem.html")))
eco = re.sub(r"\s+", " ", eco)
CONSTRAINTS = ["Outdoor readability", "Connectivity-gradient design", "Multilingual parity",
               "Shared-device awareness", "Personal data sovereignty",
               "No surveillance business model", "The Bundu floor"]
start = eco.find("Seven engineering constraints")
positions = [eco.find(t, start) for t in CONSTRAINTS] if start >= 0 else [-1]
check("ecosystem.html", "the seven engineering constraints, in canonical order",
      start >= 0 and all(p >= 0 for p in positions) and positions == sorted(positions))
body = html.unescape(re.sub(r"<[^>]+>", " ", text_without_scripts("playground.html")))
check("playground.html", "says plainly it is not interactive", "Not interactive." in body)
body = html.unescape(re.sub(r"<[^>]+>", " ", text_without_scripts("observability.html")))
check("observability.html", "links the console", "app.mzizi.dev" in body)
check("observability.html", "shows the file-backed N2 count", "N2" in body and "422" in body)

# --- /architecture -------------------------------------------------------
print("\narchitecture.html")
body = text_without_scripts("architecture.html")
plain = html.unescape(re.sub(r"<[^>]+>", " ", body))

node_sections = count(r"<section class=\"helix-entry\"", body)
check("architecture.html", f"{EXPECTED_NODES + EXPECTED_RUNGS} helix positions rendered",
      node_sections == EXPECTED_NODES + EXPECTED_RUNGS, f"found {node_sections}")

strand_cards = count(r"<li class=\"strand\"", body)
check("architecture.html", f"{EXPECTED_STRANDS} strands rendered",
      strand_cards == EXPECTED_STRANDS, f"found {strand_cards}")

for title in ("Design tokens", "Primitives", "Brand components", "Safety rails",
              "Resilience patterns", "Pages", "Shell", "Assurance"):
    check("architecture.html", f"node “{title}” rendered", title in plain)

for title in ("Fundi", "Documentation", "Discovery", "Skills", "Identity"):
    check("architecture.html", f"rung “{title}” rendered", title in plain)

for strand in ("Core guarantee", "Shipped", "Swappable", "Spine",
               "Genetic code", "Transcription"):
    check("architecture.html", f"strand “{strand}” rendered", strand in plain)

# Real component counts, not placeholders: N2 holds 422, N6 holds 109.
check("architecture.html", "N2 shows its live count of 422", "422 components" in plain)
check("architecture.html", "N6 shows its live count of 109", "109 components" in plain)
check("architecture.html", f"the {EXPECTED_COMPONENTS} total is printed", str(EXPECTED_COMPONENTS) in plain)

# The diagram is in the HTML, not drawn by a script.
check("architecture.html", "the helix is inline SVG", "<svg" in body and "backbone" in body)
dots = count(r"class=\"node-dot\"", body)
check("architecture.html", "every helix position has a plotted dot",
      dots == EXPECTED_NODES + EXPECTED_RUNGS, f"found {dots}")

# A covenant is the sentence that makes a node mean something.
check("architecture.html", "covenants rendered",
      "A primitive does one thing well." in plain)

# --- /tokens -------------------------------------------------------------
print("\ntokens.html")
body = text_without_scripts("tokens.html")
plain = html.unescape(re.sub(r"<[^>]+>", " ", body))

families = count(r"<li class=\"family\"", body)
check("tokens.html", f"{EXPECTED_FAMILIES} colour families rendered",
      families == EXPECTED_FAMILIES, f"found {families}")

# All 21 by name. The classic defect here is shipping only the seven minerals.
minerals = ["cobalt", "tanzanite", "malachite", "gold", "terracotta", "sodalite", "copper"]
heritage = ["indigo", "savanna", "baobab", "sunset", "river", "hematite", "kalahari"]
experimental = ["ember", "acacia", "fern", "lagoon", "storm", "dusk", "protea"]
for name in minerals + heritage + experimental:
    check("tokens.html", f"family “{name}” rendered", f"--color-{name}" in body)

# Real hex values, light and dark, painted and printed.
for hexcode in ("#0047AB", "#00B0FF", "#B388FF", "#7986CB", "#DA8766", "#FFD740"):
    check("tokens.html", f"hex {hexcode} is in the HTML", hexcode in body)

hexes = set(re.findall(r"#[0-9A-Fa-f]{6}", body))
check("tokens.html", "a full palette's worth of distinct hex values",
      len(hexes) >= 60, f"found {len(hexes)}")

check("tokens.html", "both themes shown per family",
      count(r">Light<", body) >= EXPECTED_FAMILIES and count(r">Dark<", body) >= EXPECTED_FAMILIES)

for prose in ("Katanga (DRC) and Zambian Copperbelt",
              "Indigofera, West Africa textile tradition",
              "Digital future, trust, knowledge"):
    check("tokens.html", f"origin/symbolism prose rendered: “{prose[:32]}…”", prose in plain)

check("tokens.html", "typography rendered", "Noto Serif" in plain and "JetBrains Mono" in plain)
# 17 spacing steps from /v1/brand's spacing scale, plus the five spacing-floor rows
# (minInset, minControlGap, minLabelGap, minItemGap, minBodyLeading) once the API serves them.
SPACING_STEPS = 17
FLOOR_ROWS = 5
steps = count(r"<li class=\"step\"", body)
check("tokens.html", "spacing steps rendered", steps in (SPACING_STEPS, SPACING_STEPS + FLOOR_ROWS),
      f"found {steps}, expected {SPACING_STEPS} (API without the floor) or {SPACING_STEPS + FLOOR_ROWS}")
check("tokens.html", "radii rendered", "9999px" in body)

# --- /identity ----------------------------------------------------------
# The mark, the wordmark, the strip's seven minerals in its own order, and the
# whole icon set. It came from beta.mzizi.dev (mzizi-registry#985).
print("\nidentity.html")
body = text_without_scripts("identity.html")
check("identity.html", "the mark and the badge are shown",
      "/brand/mzizi-mark.svg" in body and "/brand/mzizi-badge.svg" in body)
STRIP = ["cobalt", "tanzanite", "malachite", "gold", "terracotta", "sodalite", "copper"]
rows = re.findall(r'data-mineral-row="([a-z]+)"', body)
check("identity.html", "seven minerals, in the strip's order", rows == STRIP, f"found {rows}")
icon_set = re.search(r'<ul class="icon-set"[^>]*>(.*?)</ul>', body, flags=re.S)
drawn = count(r'<path d="[^"]+"', icon_set.group(1)) if icon_set else 0
named = count(r"<li", icon_set.group(1)) if icon_set else 0
check("identity.html", "every icon is drawn and named", drawn == named >= 200, f"{drawn} drawn, {named} named")

# --- /bundu-floor and /spacing ---------------------------------------------
# The decided floor (owner, 2026-11-19). The values are typed on the pages on
# purpose, so these checks hold the pages to the ruling, not to the live API,
# the registry serves them from Registry 4.45.
print("\nbundu-floor.html, spacing.html")
body = html.unescape(re.sub(r"<[^>]+>", " ", text_without_scripts("bundu-floor.html")))
for system in ("WCAG 2.2", "Apple HIG", "Material 3", "Anthropic"):
    check("bundu-floor.html", f"compares with {system}", system in body)
check("bundu-floor.html", "the touch floor is 45 × 45 px", "45 × 45 px" in body)
check("bundu-floor.html", "the desktop floor is 24 × 24 px", "24 × 24 px" in body)
check("bundu-floor.html", "the to-scale drawing is in the HTML", 'aria-label="Target sizes drawn to scale' in text_without_scripts("bundu-floor.html"))
check("bundu-floor.html", "Mid Gray on Dark is 8.29 : 1, measured", "8.29 : 1" in body)
check("bundu-floor.html", "dark on light is 17.50 : 1", "17.50 : 1" in body)
check("bundu-floor.html", "the drawn button size is told apart from the floor",
      "drawn at 42 px inside the same 45 px hit area" in re.sub(r"\s+", " ", body))
check("bundu-floor.html", "the change is dated and the previous floor is named",
      "Changed on 19 November 2026" in body and "49 px touch" in body)
check("bundu-floor.html", "the who-the-floor-serves section renders", "Who the floor serves" in body and "Mbare" in body)

body = html.unescape(re.sub(r"<[^>]+>", " ", text_without_scripts("spacing.html")))
for heading in ("The number rule", "Number calculator", "Live specimen", "The ladder", "Changes in 4.53", "Changes in 4.45"):
    check("spacing.html", f"section “{heading}” renders", heading in body)
check("spacing.html", "the calculator's answer is in the static HTML", re.search(r'<output id="out"[^>]*>45</output>', text_without_scripts("spacing.html")) is not None)
check("spacing.html", "the worked examples render with scripts off", "Built from" in body and "3 × 15" in body)
check("spacing.html", "desktop control heights are decided: 33 and 42", "33 px" in body and "41 → 42 px" in re.sub(r"\s+", " ", body))
# Owner, 2026-12-22: "49 is lowered to 42 49 is only for hero buttons or CTA".
check("spacing.html", "touch buttons are drawn at 42 px, and 49 px is for a hero button or a call to action",
      "42 px tall on touch" in re.sub(r"\s+", " ", body) and "Only a hero button or a call to action is 49 px" in re.sub(r"\s+", " ", body))
check("spacing.html", "the page margins step 17, 28, 35 and 42", "17, 28, 35 and 42 px" in re.sub(r"\s+", " ", body))
check("spacing.html", "pills use 9 px with a 5 px dense step, not the old 14 px inset", "--space-pill-x" in body and "9 px" in body and "5 px" in body)
check("spacing.html", "the dense step is explained", "Default and dense" in body and "-dense" in body)
check("spacing.html", "the phone page edge is 17", "17 px" in body and "page edge" in body.lower())
check("spacing.html", "the page says which registry serves the tokens", "Registry 4.45 and later" in body)
check("spacing.html", "the decided questions are not asked again", "Confirm" not in body)
check("tokens.html", "the card and container specimens state the layer defaults", "A card is 21px (dense 14px)" in text_without_scripts("tokens.html") and "A container is 28px (dense 21px)" in text_without_scripts("tokens.html"))
check("spacing.html", "the label-to-field gap is 7 with a 5 px dense step", "--space-label-gap" in body and "7 px" in body)

# --- / (the landing page, which leads with the language) -----------------
print("\nindex.html")
body = text_without_scripts("index.html")
plain = html.unescape(re.sub(r"<[^>]+>", " ", body))
plain = re.sub(r"\s+", " ", plain)

check("index.html", "the status panel is rendered",
      "Status: four pilots, no advantage yet" in plain)
check("index.html", "the status panel says no pilot showed an advantage",
      "show no measurable advantage for Mzizi" in plain)
check("index.html", "the status panel says pilots 3 and 4 separated no arms and are not the kill-criterion run",
      "Pilots 3 and 4, on 2026-10-29, separated no arms" in plain and "Neither pilot is the kill-criterion run" in plain)
# The panel comes before anything about components: the language leads.
status_at = plain.find("Status: four pilots")
components_at = plain.find("The components: Mzizi Roots")
check("index.html", "the status panel precedes the components section",
      0 <= status_at < components_at, f"status at {status_at}, components at {components_at}")
# The bench's first paint is in the HTML, not drawn by its script.
check("index.html", "the contract bench renders its source without JavaScript",
      "button_size" in plain and "at_least" in plain)
check("index.html", "the contract bench renders its all-pass result without JavaScript",
      "5 contract clauses, 0 failed" in plain)
check("index.html", "the language-is / isn't section is rendered",
      "What the language is, and what it isn't" in plain)
check("index.html", "the status panel says Phase 0 is not complete",
      "Phase 0 is not complete" in plain and "benchmarks/READINESS.md" in plain)
# The hero leads, carries the bench as its media, and is honest about Phase 0;
# the status panel is the very next block (owner decision, 2026-09-30).
raw_index = (DIST / "index.html").read_text(encoding="utf-8")
hero_at = raw_index.find('data-slot="hero"')
media_at = raw_index.find('data-slot="hero-media"')
bench_at = raw_index.find('id="bench-src"')
check("index.html", "the page opens on the Hero", 0 <= hero_at < raw_index.find('id="status"'))
check("index.html", "the contract bench is the Hero's media", 0 <= hero_at < media_at < bench_at)
check("index.html", "the Hero's status badge says Phase 0 is a research prototype",
      "Phase 0 · research prototype" in html.unescape(raw_index))
after_hero = re.search(r'data-slot="hero".*?</section>\s*<section\b[^>]*\bid="([^"]+)"', raw_index, re.S)
check("index.html", "the status panel is the block directly after the Hero",
      after_hero is not None and after_hero.group(1) == "status",
      after_hero.group(1) if after_hero else "no section after the hero")
for claim in (r"\bfaster\b", r"\bbetter than\b", r"\boutperform"):
    check("index.html", f"the landing page makes no /{claim}/ claim", re.search(claim, plain, re.I) is None)
# Positioning (owner, 2026-09-30): Mzizi is a programming language whose goal
# is to be used instead of TypeScript, Python and C++, with Rust as its
# platform. The page says so as a goal, and puts the benchmark's question, per
# task family, straight after the status panel: never a results table.
check("index.html", "the landing page states the goal against TypeScript, Python and C++",
      "instead of TypeScript, Python or C++" in plain)
check("index.html", "the hero carries the owner's tagline, as a goal: built to make Rust better, the way TypeScript makes JavaScript better",
      "Built to make Rust better, the way TypeScript makes JavaScript better" in plain
      and "That is the goal Phase 0 measures" in plain)
check("index.html", "the benchmark's question is rendered, and says nothing is measured",
      "What Mzizi is measured against" in plain and "nothing below has been measured yet" in plain)
for fam in ("ui-spec", "backend", "ui-port"):
    check("index.html", f"the benchmark section names the {fam} family", fam in plain)
for arm in ("TypeScript · React", "TypeScript · Hono", "Python · FastAPI", "Go · net/http",
            "C++20 · cpp-httplib", "Rust · axum", "Rust · Dioxus 0.7.10", "Rust · Leptos 0.8.21"):
    check("index.html", f"the benchmark section lists the {arm} arm", arm in plain)
after_status = re.search(r'id="status".*?</section>\s*<section\b[^>]*\bid="([^"]+)"', raw_index, re.S)
check("index.html", "the benchmark's question is the block directly after the status panel",
      after_status is not None and after_status.group(1) == "benchmark",
      after_status.group(1) if after_status else "no section after the status panel")
llms = (DIST / "llms.txt").read_text(encoding="utf-8")
check("llms.txt", "says Mzizi is a programming language, and what its goal is",
      "general-purpose programming language" in llms and "instead of TypeScript, Python and C++" in llms)
check("llms.txt", "says which things are toolchain and components, not the language",
      "**The toolchain, which implements and supports the language:**" in llms
      and "**The components, which support the language:**" in llms)
# The harness is the core of Mzizi by design (owner, 2026-09-30), and not
# built yet: llms.txt says both, and never confuses it with benchmarks/harness/.
check("llms.txt", "says the harness is the core of the language, and not built yet",
      "**The harness is the core of Mzizi**" in llms and "The harness as a whole is not built" in llms)
body = text_without_scripts("language.html", quiet=True)
for rfc in ("RFC-0009-comparison-benchmark.md", "RFC-0010-contracts-everywhere.md",
            "RFC-0011-handlers.md", "RFC-0012-harness.md"):
    check("language.html", f"links {rfc} in mzizi-dev/mzizi design/",
          f'href="https://github.com/mzizi-dev/mzizi/blob/main/design/{rfc}"' in body)
for rfc in ("RFC-0011-handlers.md", "RFC-0012-harness.md"):
    check("llms.txt", f"lists {rfc}", f"https://github.com/mzizi-dev/mzizi/blob/main/design/{rfc}" in llms)

# The language tracker (owner, 2026-09-30): LANGUAGE-TRACKER.md is the one list
# of what Mzizi still needs, and every capability claim comes from it. The
# /language page and the landing status panel link it as "What still has to be
# built", and the site says plainly what a program has (tracker C1–C4, C9, on
# main since the 8 October release, #91) and what Mzizi does not have yet.
# scripts/check-facts.py holds both sentences to the live tracker: it fails when
# a row named as missing turns ✅, or a row named as present is not on main.
TRACKER = "https://github.com/mzizi-dev/mzizi/blob/main/LANGUAGE-TRACKER.md"
PRESENT = "In a program, Mzizi has expressions, bindings, functions, control flow, error handling, text operations, collections and records with methods"
MISSING = "no standard library or concurrency yet"
PARTLY = "modules work in part"
status_panel = re.search(r'id="status".*?</section>', raw_index, re.S)
check("index.html", "the status panel links the tracker as “What still has to be built”",
      status_panel is not None and f'href="{TRACKER}"' in status_panel.group(0)
      and "What still has to be built" in status_panel.group(0))
check("language.html", "links the tracker as “What still has to be built”",
      f'href="{TRACKER}"' in body and "What still has to be built" in body)
language_plain = re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", " ", body)))
for name, text in (("index.html", plain), ("language.html", language_plain), ("llms.txt", re.sub(r"\s+", " ", llms.replace("*", "")))):
    check(name, "says plainly what Mzizi does not have yet (LANGUAGE-TRACKER.md)", MISSING in text)
    check(name, "says modules work in part (P1 🟡, on main since 28 December)", PARTLY in text)
    check(name, "says what a program has, and no more (LANGUAGE-TRACKER.md C1–C4, C7–C9)", PRESENT in text)
# The backend slice (mzizi-dev/mzizi #29–#33): a service lowers, to a local
# Rust + axum package, and nothing else does. The pages say exactly that.
for name, text in (("index.html", plain), ("language.html", language_plain)):
    check(name, "says a service lowers to a local Rust + axum package, and no component does",
          "local Rust + axum package" in text and "No component lowers yet" in text)
# The arms as benchmarks/arms/ holds them (checked live by check-facts.py).
check("index.html", "the React arm exists (it ran in pilots 3 and 4)",
      re.search(r"TypeScript · React\s*exists(?!, never run)", plain) is not None)
check("index.html", "the other-language backend arms exist and have never run",
      all(re.search(re.escape(a) + r"\s*exists, never run", plain) for a in
          ("TypeScript · Hono", "Python · FastAPI", "Go · net/http", "C++20 · cpp-httplib", "Rust · axum")))
check("index.html", "the Mzizi backend arm is mzizi-be, with the probe crate and task B1",
      "mzizi-be" in plain and "mzprobe" in plain and "B1" in plain)

# Progress (owner, 2026-10-07: "We also need to be updating docs and the site
# with progress and where we are"). The landing page's status section and
# /language show what is on main and what is in progress toward M2 (the language
# dropped its staging branch in v0.22.0), and the in-progress column is labelled as not available and links
# the tracking issue and its open pull requests. src/lib/progress.ts holds the
# data; scripts/check-facts.py checks each linked pull request is still open.
LANG = "https://github.com/mzizi-dev/mzizi"
M1_LINKS = (f"{LANG}/issues/69", f"{LANG}/pull/76", f"{LANG}/pull/80", f"{LANG}/pull/81", f"{LANG}/pull/83",
            f"{LANG}/pull/85", f"{LANG}/pull/87", f"{LANG}/pull/88", f"{LANG}/pull/89", f"{LANG}/pull/91",
            f"{LANG}/pull/92", f"{LANG}/pull/93", f"{LANG}/pull/95",
            f"{LANG}/pull/97", f"{LANG}/pull/98", f"{LANG}/pull/99", f"{LANG}/pull/100", f"{LANG}/pull/101",
            f"{LANG}/pull/102", f"{LANG}/pull/103", f"{LANG}/pull/105", f"{LANG}/pull/106",
            f"{LANG}/pull/108", f"{LANG}/pull/109")
for name, raw in (("index.html", status_panel.group(0) if status_panel else ""),
                  ("language.html", (DIST / "language.html").read_text(encoding="utf-8"))):
    text = re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", " ", raw)))
    check(name, "shows what is on main and in progress toward M2",
          all(h in text for h in ("On main today", "In progress toward M2")))
    check(name, "has no staging column: the language has no staging branch",
          "Landing on staging" not in text)
    check(name, "labels the in-progress work as open pull requests, not available yet",
          "Not available yet" in text and "None of this is in Mzizi today" in text)
    for link in M1_LINKS:
        check(name, f"links {link.removeprefix(LANG + '/')}", f'href="{link}"' in raw)
    # In progress is never presented as shipped: the column order is fixed.
    at = [text.find(h) for h in ("On main today", "In progress toward M2")]
    check(name, "the two columns read main, then in progress", -1 < at[0] < at[1])
# The language's release tag (main-release.yml, v0.12.0 at 9766929; the 2b36c8f the figures were measured at is gone from the language's history): the pages that
# name the release name it, and check-facts.py holds the tag to its commit.
for name in ("index.html", "language.html", "llms.txt"):
    raw = (DIST / name).read_text(encoding="utf-8")
    check(name, "names the language's release tag v0.12.0", "v0.12.0" in raw)
# RFC-0013 (#76) and the language survey reached main in the 8 October release
# (#91): link their files on main, and no design/ file on staging anywhere.
RFC13 = f"{LANG}/blob/main/design/RFC-0013-core-language.md"
for name in ("language.html", "llms.txt"):
    raw = (DIST / name).read_text(encoding="utf-8")
    check(name, "lists RFC-0013 on main, with its pull request #76",
          RFC13 in raw and f"{LANG}/pull/76" in raw)
    check(name, "links the language survey on main",
          f"{LANG}/blob/main/design/LANGUAGE-SURVEY.md" in raw)
staged = [str(p.relative_to(DIST)) for p in sorted(DIST.rglob("*"))
          if p.suffix in (".html", ".txt") and f"{LANG}/blob/staging/design/" in p.read_text(encoding="utf-8")]
check("dist/", "no page links a design/ file on staging (RFC-0013 and the survey are on main)",
      not staged, ", ".join(staged[:5]))

# Programs (RFC-0013, on main since the 8 October release). The landing page,
# /language and /cli each show a real example program from mzizi-dev/mzizi's
# examples/ and what mz run printed for it (src/lib/programs.ts), and /cli
# lists mz run and mz harness as commands.
for name, head, line in (("index.html", "program errors", "20 and 151 were rejected: too_old is above 150"),
                         ("language.html", "program numbers", "0.1 + 0.2 is 0.30000000000000004"),
                         ("cli.html", "program control", "collatz(27) takes 111 steps")):
    raw = html.unescape(text_without_scripts(name, quiet=True))
    check(name, f"shows a real program ({head}) and the output mz run printed for it",
          head in raw and line in raw and "$ mz run examples/" in raw)
cli_text = re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", " ", text_without_scripts("cli.html", quiet=True))))
for command in ("mz run [--release] <program.mz>", "mz harness version | definition [--agent] | entry <name> [--agent]"):
    check("cli.html", f"lists {command.split(' [')[0].split(' |')[0]} as a command", command in cli_text)
check("cli.html", "does not list mz run as unbuilt",
      re.search(r"not built:[^.]*\bmz run\b(?! --agent)", cli_text) is None)

# --- no framework in the browser -------------------------------------------
# @bundu/ui's React primitives render to HTML at build time. A `client:*`
# directive would ship React and hydrate an island; the doctrine is no third UI
# framework in the browser, so no page may load one.
print("\nno framework runtime")
all_html = sorted(DIST.rglob("*.html"))
islands = [str(p.relative_to(DIST)) for p in all_html
           if re.search(r"<astro-island\b|renderer-url=|/_astro/client\.[^\"']*\.js", p.read_text(encoding="utf-8"))]
check("dist/", "no page hydrates an island or loads the React client", not islands, ", ".join(islands[:5]))

# --- The share card ------------------------------------------------------
# Without an og:image, a link preview picks any image on the page or none.
print("\nshare card")
import json as _json
_og_manifest = pathlib.Path(__file__).resolve().parent.parent / "src" / "data" / "og-cards.json"
og_cards = _json.loads(_og_manifest.read_text(encoding="utf-8")) if _og_manifest.is_file() else {}
check("og-cards.json", "lists a card for the landing page and each top-level page",
      "index" in og_cards and all(p.stem in og_cards for p in DIST.glob("*.html") if p.name != "404.html"),
      ", ".join(p.stem for p in DIST.glob("*.html") if p.name != "404.html" and p.stem not in og_cards))
def _is_card(f: pathlib.Path) -> bool:
    b = f.read_bytes() if f.is_file() else b""
    return b[:8] == b"\x89PNG\r\n\x1a\n" and int.from_bytes(b[16:20], "big") == 1200 and int.from_bytes(b[20:24], "big") == 630
bad_png = [s for s in [*og_cards, "index-light"] if not _is_card(DIST / "og" / f"{s}.png")]
check("og/", "every card is in dist/ as a 1200 x 630 PNG", not bad_png, ", ".join(bad_png))
def _want_card(p: pathlib.Path) -> str:
    rel = p.relative_to(DIST).with_suffix("").as_posix()
    first = rel.split("/")[0]
    return first if first in og_cards else "index"
no_card = [p.relative_to(DIST).as_posix() for p in DIST.rglob("*.html")
           if p.name != "404.html" and not p.relative_to(DIST).as_posix().startswith("pagefind/")
           and f'property="og:image" content="https://mzizi.dev/og/{_want_card(p)}.png"' not in p.read_text(encoding="utf-8")]
check("dist/", "every page names its own section's card as its absolute og:image", not no_card, ", ".join(no_card[:5]))
for icon in ("favicon.ico", "favicon.svg", "favicon-32.png", "apple-touch-icon.png",
             "site.webmanifest", "icons/icon-192.png", "icons/icon-512.png",
             "icons/icon-maskable-512.png"):
    check(icon, "is in dist/", (DIST / icon).is_file())
_manifest = _json.loads((DIST / "site.webmanifest").read_text(encoding="utf-8"))
check("site.webmanifest", "names the site and lists a maskable icon",
      _manifest.get("name") == "Mzizi" and any(i.get("purpose") == "maskable" for i in _manifest.get("icons", [])))
_ico = (DIST / "favicon.ico").read_bytes()
check("favicon.ico", "is an ICO with 16, 32 and 48 px frames",
      _ico[:4] == b"\x00\x00\x01\x00" and int.from_bytes(_ico[4:6], "little") == 3)
no_icon = [p.relative_to(DIST).as_posix() for p in DIST.glob("*.html")
           if 'rel="icon" href="/favicon.ico"' not in p.read_text(encoding="utf-8")
           or 'rel="icon" href="/favicon.svg"' not in p.read_text(encoding="utf-8")
           or 'rel="manifest" href="/site.webmanifest"' not in p.read_text(encoding="utf-8")
           or 'rel="apple-touch-icon" href="/apple-touch-icon.png"' not in p.read_text(encoding="utf-8")]
check("dist/", "every top-level page links the favicon and the touch icon", not no_icon, ", ".join(no_icon[:5]))
check("index.html", "asks for a large-image card on X", 'name="twitter:card" content="summary_large_image"' in raw_index)

# --- /.well-known --------------------------------------------------------
print("\n.well-known")
security = (DIST / ".well-known" / "security.txt").read_text(encoding="utf-8")
check(".well-known/security.txt", "has a Contact line",
      re.search(r"^Contact: mailto:security@nyuchi\.com$", security, re.M) is not None)
expires = re.search(r"^Expires: (\d{4}-\d\d-\d\dT[\d:]+Z)$", security, re.M)
check(".well-known/security.txt", "has an ISO 8601 Expires line", expires is not None)
if expires:
    import datetime
    when = datetime.datetime.fromisoformat(expires.group(1).replace("Z", "+00:00"))
    now = datetime.datetime.now(datetime.timezone.utc)
    check(".well-known/security.txt", "Expires is in the future — renew it if this fails",
          when > now, expires.group(1))
check(".well-known/security.txt", "has its Canonical URL",
      "Canonical: https://mzizi.dev/.well-known/security.txt" in security)

# --- /mcp ----------------------------------------------------------------
print("\n_redirects")
redirects = (DIST / "_redirects").read_text(encoding="utf-8")
check("_redirects", "/mcp still 308s to mcp.mzizi.dev/mcp",
      re.search(r"^/mcp\s+https://mcp\.mzizi\.dev/mcp\s+308\s*$", redirects, re.M) is not None)
check("_redirects", "/mcp is not also built as a page",
      not (DIST / "mcp.html").exists())
check("_redirects", "/api/v1 still 308s to api.mzizi.dev/v1",
      re.search(r"^/api/v1\s+https://api\.mzizi\.dev/v1\s+308\s*$", redirects, re.M) is not None)
# The portal pages are ported: nothing on this site may send a reader back to
# the registry app for them, and each one must exist as a page.
check("_redirects", "no redirect to the registry app is left",
      "mzizi-registry.nyuchi.workers.dev" not in redirects)
for page in ("cli", "skills", "playground", "observability"):
    check("_redirects", f"/{page} is a page, not a redirect",
          (DIST / f"{page}.html").exists()
          and re.search(rf"^/{page}\s", redirects, re.M) is None)

# --- stale claims -----------------------------------------------------------
# Facts that were true while this site was being built and are not now. A page
# that still says one of them is wrong, however well it renders.
print("\nstale claims")
stale = {
    "invalid_token": "the MCP server answers without a token (since mzizi-mcp 0.10.1)",
    "until it deploys": "the no-sign-in MCP change has deployed",
    "written but not published": "mz add ships in @nyuchi/mzizi-cli 0.6.0",
    "mzizi-registry.nyuchi.workers.dev/components": "component pages are served here",
}
built = [p for p in DIST.rglob("*") if p.suffix in (".html", ".txt", ".json") and "pagefind" not in p.parts]
# server-m2m is a server helper whose source answers a bad token with this standard OAuth
# error. Its page prints that source, which says nothing about the MCP server.
prints_it = {"invalid_token": {"components/server-m2m.html"}}
for phrase, why in stale.items():
    hits = [str(p.relative_to(DIST)) for p in built if phrase in p.read_text(encoding="utf-8")]
    hits = [h for h in hits if h not in prints_it.get(phrase, set())]
    check("dist/", f"no page says “{phrase}” — {why}", not hits, ", ".join(hits[:5]))

# The same idea for facts that break across tags or lines, matched against each
# file as a reader sees it: scripts and tags stripped, entities decoded,
# whitespace collapsed. Each one was the site's own wording once. When a fact
# goes stale, add its old wording here so it cannot come back. The live check
# of the current values is scripts/check-facts.py, which needs the network.
stale_patterns = {
    r"\b(269|308|428|437|534|643) tests\b": "the language has 644 tests in 24 suites (mzizi-dev/mzizi dc156c5)",
    r"\b512 of them in the compiler crate\b": "the compiler crate has 513 of the 644 tests (dc156c5)",
    r"\b(12|14|18|19) suites\b": "the language's tests run in 24 suites (dc156c5)",
    r"\b(6,684|7,454|12,706|12,916|26,811)\b|about 12,[79]00 lines": "compiler/src is 26,850 lines (dc156c5)",
    # The harness at dc156c5: 137 entries, 70 diagnostic codes, 51 pending (#93).
    r"\b133 entries\b|\b66 (of them )?diagnostic codes\b|\b55 codes\b": "mz harness definition has 137 entries and 70 diagnostic codes, with 51 codes pending (dc156c5)",
    # The tracker marks C1–C5, C7–C10 ✅ on main (#104), and C6 🟡: no page says
    # the rows are 🟡 that are ✅, or that C6 is ✅.
    r"still marks (those rows|C1–C5)[^.]{0,80}🟡|rows \(C1–C5, C9, C10\) 🟡|C6 (is|reads) 🟡|C6 \(text operations\) 🟡|text operations are (only )?partly built|no slicing, search, split or parsing":
        "the tracker marks C1–C10 ✅ on main (v0.8.0, M1 met), and C6 ✅",
    # Collections (C7) and records (C8) reached main in the third 2026-10-08
    # release (#104). No page may still say they are on staging, or that Mzizi
    # has no maps, sets or methods on records.
    r"text operations \(C6\) and collections \(C7\) are on\s*<?[^.]{0,20}staging|text and collections are on staging|C6 and C7 are on staging|\(C6\) and collections \(C7\) are on":
        "C7 and C8 are on main (#99, #101, #102); C6 is on main in part (#98)",
    r"no modules, standard library":
        "a program's files import each other on main since 28 December (P1 🟡, #203)",
    r"M1 still needs methods on records|M1 still needs collections, text operations and methods\s+on records|M1 still needs (the rest of )?text operations|Neither milestone is reached|Neither is reached":
        "M1 is met on main (v0.8.0); M2 is not reached (modules, a standard library)",
    # The 2026-10-08 figures on main before #104 (644 tests, 513 in the compiler,
    # 26,850 lines, 137 entries, 70 codes, 51 pending) and the staging figures
    # (693, 562, 181, 75, 50) are not the current ones.
    r"\b(644 tests in 24 suites|513 of them|512 of them|562 of them|693 tests|26 suites|24 suites)\b":
        "the language's current figures are 771 tests in 38 suites and 33,540 lines (f9bea2b, v0.13.0)",
    # The 2026-10-08 and v0.8.0 figures (760 tests in 27 suites, 629 of them in the
    # compiler crate, 33,438 lines) are the ones before the 20 October release.
    r"\b(760 tests|629 of them|33,438 lines|760 tests in 27 suites)\b":
        "the language's current figures are 771 tests in 38 suites and 33,540 lines (f9bea2b, v0.13.0)",
    # The v0.9.0 figures (6f7b096): 765 tests in 29 suites, 634 in the compiler crate, 33,518 lines.
    r"\b(765 tests in 29 suites|634 of them|33,518)\b|<b>765</b>":
        "the language's figures at v0.9.0 were 765 tests in 29 suites, 33,518 lines (6f7b096); at v0.13.0, 771 tests in 38 suites, 33,540 lines (f9bea2b)",
    r"\b(744 tests|613 of them|33,138|191 entries|1743e3c)\b":
        "the language's figures at v0.8.0 were 760 tests in 27 suites, 629 of them in the compiler crate, 33,438 lines, 197 entries (1d5e578); at v0.13.0, 771 tests in 38 suites, 33,540 lines (f9bea2b)",
    # The 771 tests in 38 suites at v0.13.0 (f9bea2b, Linux, 2026-11-12) replace the 767 in 35 measured at v0.12.0 on a Mac.
    r"<b>767</b>|\b767 tests in 35 suites\b|\(766 pass on a Mac\)":
        "the language's current figures are 771 tests in 38 suites (770 pass, 1 ignored; f9bea2b, Linux, 2026-11-12); 767 in 35 was the v0.12.0 Mac run",
    # The v0.24.0 figures (52cc7c0) are the ones before a program could span files (v0.35.0, 293761d).
    r"\b742 tests\b|<b[^>]*>742</b>|\b35,315\b|\b199 entries\b":
        "the language's figures at v0.24.0 were 742 tests in 32 suites, 35,315 lines, 199 entries (52cc7c0); at v0.35.0, 783 tests in 33 suites, 38,160 lines, 212 entries (293761d)",
    r"\b0015 and 0016 not merged\b": "RFC-0015 and RFC-0016 are on main since 26 December (#118, #123)",
    # The release tag existed from 18:03Z on 2026-10-08 (main-release.yml): no page says it does not.
    r"[Nn]o `?v0\.(9|12)\.0`? tag\b|no tag is named|tag existed on 2026-10-20": "the tags v0.9.0 and v0.12.0 exist (main-release.yml)",
    # Two pilots, as the count of pilots that have run (four have, since 2026-10-29).
    r"\b[Tt]wo pilots (have run|run)\b|(?<!\d)\b[Tt]wo pilots run, 0 showing|\bthe two pilots that have run\b|neither pilot showed an advantage":
        "four pilots have run (two on 2026-09-27, two on 2026-10-29); none showed an advantage",
    r"\b26,850 lines\b": "compiler/src is 33,438 lines at 1d5e578 (a fresh count), not the 26,850 of dc156c5",
    # Programs reached main in the 8 October release (#91).
    r"\bmz run\b[^.]{0,120}(\bnot (yet )?(on|released to) main\b|\bon (the )?staging\b)":
        "mz run is on main since the 8 October release (#91)",
    # Text operations (C6) and collections (C7) are merged to staging (6e67658), not
    # main: no page may still list them as M1's open work with no pull request.
    r"M1 still needs collections, text operations and methods\s+on records|maps, sets and collection operations \(C7\), and text operations \(C6\)":
        "C6 and C7 are on staging (#98, #99), not released; M1 still needs methods on records (C8)",
    r"\bMzizi has no functions\b|\bno expressions, bindings, callable functions\b":
        "a program has functions, expressions, bindings, control flow and errors (tracker C1–C4, C9)",
    # The React arm's pins came from the registry's lockfile on 2026-10-07
    # (released to mzizi-dev/mzizi main in 0653903; benchmarks/READINESS.md item 1).
    r"waits on:? the React arm's pins|still needs the React arm's pins":
        "the React arm's pins come from the registry's lockfile (READINESS.md item 1, done 2026-10-07)",
    r"(RFC-0009|RFC-0010)[^.]{0,120}\bforthcoming\b|\bforthcoming\b[^.]{0,120}(RFC-0009|RFC-0010)":
        "RFC-0009 and RFC-0010 are merged in mzizi-dev/mzizi design/",
    r"(RFC-0009|RFC-0010)[^.]{0,120}not in design/ yet": "RFC-0009 and RFC-0010 are in design/",
    r"not (yet )?built:? mz fix\b|not there yet: mz fix\b": "mz fix is built (e9e9233)",
    r"Known issue in 0\.6\.0": "@nyuchi/mzizi-cli 0.6.1 fixed the bin-link bug",
    r"mzizi-cli/dist/cli\.js": "npx mzizi works from 0.6.1; no by-path workaround",
    r"still says routes read from Supabase": "/openapi no longer says that (checked 2026-09-29)",
    # Naming the old entry AS the old one is right (the mzizi-backend skill
    # says "the old io.github.nyuchi/mzizi-mcp entry is stale"); presenting
    # it as current is not.
    r"(?<!old )io\.github\.nyuchi/mzizi-mcp": "the MCP Registry entry is io.github.mzizi-dev/mzizi-mcp",
    # One crate for every Rust component. From registry 9b86e03 on, the gateway
    # serves each document's own crate (mzizi-ui for primitives, mzizi-brand for
    # brand). The pin moves by itself now, so none is named here as current.
    r"The document names the crate mzizi-ui|The crate it names, mzizi-ui|module of the mzizi-ui crate|records the mzizi-ui crate":
        "/v1/rs/<name> names each component's own crate (since registry 9b86e03)",
    r"did not yet serve the twelve brand components|named mzizi-ui for every component":
        "api.mzizi.dev serves the brand components (since registry 9b86e03)",
    # Positioning (owner, 2026-09-30). The toolchain and the components support
    # the language; neither is the language, and nothing lowers yet.
    r"\bthe compiler is the language\b":
        "the mz compiler is the toolchain that implements the language",
    r"corpus the language is scored against":
        "the components are built to support the language; supplying benchmark tasks is one job",
    r"\b(general-purpose|Rust) framework for the agentic|a language for the agentic web, in Rust":
        "Mzizi is a programming language, with Rust as its platform",
    r"\bMzizi (lowers|compiles) to Rust\b":
        "Mzizi is designed to lower to Rust; today only a service lowers, to a local Rust + axum package (LANGUAGE-TRACKER.md P3)",
    r"React[^.]{0,20}\((new|all new)\)|TypeScript · React\s*new\b":
        "the React arm is in benchmarks/arms/, and ran in pilots 3 and 4",
    r"mzizi-be[^.]{0,30}\bblocked\b":
        "the mzizi-be arm exists, with mzprobe and task B1, and has never run",
    r"\bPhase 0\b[^.]{0,40}\bProve the core claim, no rendering attached":
        "Phase 0's one goal is building Mzizi as a programming language, measured against the best existing language for each kind of task (RFC-0009)",
}


def reader_text(path: pathlib.Path) -> str:
    raw = path.read_text(encoding="utf-8")
    if path.suffix == ".html":
        raw = re.sub(r"<script\b.*?</script\b[^>]*>", " ", raw, flags=re.S | re.I)
        raw = re.sub(r"<style\b.*?</style\s*>", " ", raw, flags=re.S | re.I)
        raw = re.sub(r"<[^>]+>", " ", raw)
        raw = html.unescape(raw)
    raw = raw.replace("`", "")
    return re.sub(r"\s+", " ", raw)


readable = {str(p.relative_to(DIST)): reader_text(p) for p in built}
# The skill pages are left out here as they are below (language_state_patterns):
# their bodies are @nyuchi/mzizi-skills as /v1/skills serves it, dated by the
# bundle's own text, and check-facts.py notes when one lags.
site_text = {n: t for n, t in readable.items() if not n.startswith("skills/")}
for pattern, why in stale_patterns.items():
    hits = [name for name, text in site_text.items() if re.search(pattern, text, re.I)]
    check("dist/", f"nothing matches /{pattern}/ — {why}", not hits, ", ".join(hits[:5]))

# The language's state at mzizi-dev/mzizi 62a0f32 (charter v0.4, RFC-0012, the
# backend slice #29–#33), in this repository's own words. The skill pages are
# left out: their bodies are @nyuchi/mzizi-skills as /v1/skills serves it, which
# the skills-freshness agent keeps current, and check-facts.py notes when one
# lags. Every other page is this repository's text.
language_state_patterns = {
    r"\bcharter\W{0,3}(\(|, )?v0\.[0-3]\b|CHARTER\.md\W{0,3}(\(|, )?v0\.[0-3]\b":
        "the charter on main is v0.4, “Mzizi: a general-purpose programming language”",
    r"\bnothing lowers yet\b|\bNo lowering to Rust\b|Nothing it compiles runs yet|emits no Rust yet":
        "a service lowers to a local Rust + axum package, which CI compiles, tests and serves (mz build, #32)",
    r"cannot write or run a handler":
        "a service with HTTP routes and handlers exists, and mz contract runs it (#30, #31)",
    r"\bRFC is being written\b":
        "the harness's design is RFC-0012, a draft, on main",
}
own_pages = {name: text for name, text in readable.items() if not name.startswith("skills/")}
for pattern, why in language_state_patterns.items():
    hits = [name for name, text in own_pages.items() if re.search(pattern, text, re.I)]
    check("dist/", f"nothing matches /{pattern}/ — {why}", not hits, ", ".join(hits[:5]))

# --- contact ----------------------------------------------------------------
# The owner's general contact for Mzizi (2026-09-30) is support@bundu.org, and
# security reports go to security@nyuchi.com (owner, 2026-10-03). The footer
# carries both on every page; /ecosystem, llms.txt and the MCP card carry the
# general one. No other address may appear: a personal or retired address
# (conduct@, security@bundu.org, a person's own) must not come back.
print("\ncontact")
CONTACT, SECURITY = "support@bundu.org", "security@nyuchi.com"
html_pages = [p for p in built if p.suffix == ".html"]
no_footer = [str(p.relative_to(DIST)) for p in html_pages
             if f'href="mailto:{CONTACT}"' not in p.read_text(encoding="utf-8")
             or f'href="mailto:{SECURITY}"' not in p.read_text(encoding="utf-8")]
check("footer", f"every page links {CONTACT} and {SECURITY}", not no_footer,
      f"{len(no_footer)} without: {', '.join(no_footer[:5])}")
for name in ("ecosystem.html", "llms.txt", ".well-known/mcp.json"):
    check(name, f"names {CONTACT}", CONTACT in (DIST / name).read_text(encoding="utf-8"))
address = re.compile(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.[A-Za-z]{2,}")
allowed = {CONTACT, SECURITY}
# Only what this repository writes. Component and skill pages render registry
# source, whose demo data (you@example.com, a sample sign-in) is not a contact
# point; their footers are covered by the check above.
surfaces = [p for p in built if p.relative_to(DIST).parts[0] not in ("components", "skills")]
strays = sorted({f"{p.relative_to(DIST)}: {m}" for p in surfaces
                 for m in address.findall(reader_text(p))
                 if m not in allowed and not (p.name == "security.txt" and m == "security@nyuchi.com")})
check("dist/", f"no contact address but {CONTACT} and {SECURITY}", not strays, ", ".join(strays[:5]))

# --- legal pages -------------------------------------------------------------
# The Claude plugin directory and anyone reading the plugin need a privacy notice
# at a stable address (owner, 2026-11-12). /legal/privacy and /legal/terms exist,
# are linked from every footer, and say who the Foundation's and Nyuchi's notices
# are. They must not claim data practices the surfaces do not have.
print("\nlegal pages")
for name, needles in (
    ("legal/privacy.html", ("https://www.bundu.org/legal/privacy", "https://www.nyuchi.com/legal/privacy",
                            "mcp.mzizi.dev", "api.mzizi.dev", "no database")),
    ("legal/terms.html", ("https://www.bundu.org/legal/terms", "https://www.nyuchi.com/legal/terms",
                          "Apache-2.0", "Phase 0")),
):
    page = DIST / name
    check(name, "is built", page.exists())
    if page.exists():
        body = reader_text(page)
        raw = page.read_text(encoding="utf-8")  # links live in href attributes, which reader_text strips
        for needle in needles:
            check(name, f"says {needle!r}", needle in body or needle in raw)
no_legal_link = [str(p.relative_to(DIST)) for p in html_pages
                 if 'href="/legal/privacy"' not in p.read_text(encoding="utf-8")
                 or 'href="/legal/terms"' not in p.read_text(encoding="utf-8")]
check("footer", "every page links /legal/privacy and /legal/terms", not no_legal_link,
      f"{len(no_legal_link)} without: {', '.join(no_legal_link[:5])}")
check("llms.txt", "lists /legal/privacy and /legal/terms",
      "(/legal/privacy)" in (DIST / "llms.txt").read_text(encoding="utf-8")
      and "(/legal/terms)" in (DIST / "llms.txt").read_text(encoding="utf-8"))

# --- spaces around inline elements -------------------------------------------
# Astro drops the line break between a line that ends in text and a next line
# that starts with an inline element, so
#
#     is lowercase: <code>nyuchi</code>,
#     <code>mukoko</code>
#
# builds as `nyuchi,<code>mukoko` and reads "nyuchi,mukoko". The same happens
# when a line ends in `</code>` and the next one starts with a word. The fix is
# a `{" "}` at the end of the first line (or one joined line). This found 58 such
# places across the site on 2026-09-30.
#
# The check reads the built HTML, not the source, because only the build knows
# which line breaks Astro kept. In rendered prose, a word or a `.,;:!?)` glued
# to an opening inline tag, or a closing inline tag glued to a word, is wrong
# whatever the source looked like, so it does not need to see the source.
# An opening bracket, a quote, a slash, a dash or an arrow before a tag is
# allowed (`(<code>`, `"<a`, `/<code>`, `→<strong>`). Code in <pre>, scripts,
# styles and SVG are left out, and so is a skill page's body, which is the
# registry's Markdown rendered as it is and not this repository's writing.
#
# Do not widen that to all of `components/` or `skills/`. Those pages are this
# repository's templates (`src/pages/*/[name].astro`) with registry text in
# them, and registry text reaches the HTML escaped, so it can never make a tag
# of its own: a join on those pages is in the template and renders once per
# component. The skill body is the only registry content set as raw HTML.
print("\nspaces around inline elements")
INLINE = r"a|abbr|b|cite|code|dfn|em|i|kbd|mark|q|s|samp|small|strong|sub|sup|time|u|var"
glued_before = re.compile(r"[\w.,;:!?)](?=<(?:" + INLINE + r")[\s>])")
glued_after = re.compile(r"</(?:" + INLINE.replace("|i|", "|") + r")>(?=\w)")
skipped = re.compile(
    r"<(script|style|pre|svg|textarea)\b.*?</\1>|<article class=\"prose skill-body\".*?</article>",
    flags=re.S | re.I)
glued: list[str] = []
# Attribute values are not prose. Astro escapes `"` in them but not `<`, so a
# registry description that mentions `<code>` (app-money's, 2026-11-01) reaches
# a meta tag's content as `&quot;<code>&quot;`, which is not a tag at all.
attr_value = re.compile(r'(\s[\w:.-]+=)"[^"]*"')
for path in html_pages:
    raw = attr_value.sub(r'\1""', skipped.sub(" ", path.read_text(encoding="utf-8")))
    for pattern in (glued_before, glued_after):
        for m in pattern.finditer(raw):
            around = re.sub(r"\s+", " ", raw[max(0, m.start() - 40):m.end() + 30])
            glued.append(f"{path.relative_to(DIST)}: …{around}…")
check("dist/", "no word or punctuation is glued to an inline tag — end the source line with {\" \"}",
      not glued, f"{len(glued)} found: " + " | ".join(glued[:8]) if glued else "")

# --- result ---------------------------------------------------------------
# Sizes (owner, 2026-11-01: Apple HIG on phones, a step-down on desktop). /tokens
# renders the registry's size roles per screen class from the globals.css the API
# serves. A definition that appears in several places must agree with itself, so
# the page's own numbers are held to each other and to the floors that never move:
# the prose ("N px by default, never below M px") is the phone column of the table,
# desktop targets and body text only ever shrink, targets stay at or above 24px
# (WCAG 2.2 SC 2.5.8) and desktop body stays at or above 14px. check-facts.py
# compares the same table to the API's CSS, which needs the network.
print("\nsizes")
tokens_raw = (DIST / "tokens.html").read_text(encoding="utf-8")
cells: dict[str, dict[str, float]] = {}
for token, layer, px in re.findall(r'data-size="([^"]+)" data-layer="([^"]+)" data-px="([\d.]+)"', tokens_raw):
    cells.setdefault(token, {})[layer] = float(px)
if not cells:
    print("  [skip] the API serves no density layer yet, so /tokens shows no sizes table")
else:
    plain_tokens = re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", "", text_without_scripts("tokens.html", quiet=True))))
    check("tokens.html", "the sizes table has phone, tablet and desktop columns for every role",
          all(set(v) == {"phone", "tablet", "desktop"} for v in cells.values()),
          ", ".join(t for t, v in cells.items() if set(v) != {"phone", "tablet", "desktop"}))
    needed = ("target-floor", "size-touch", "fs-body")
    missing = [t for t in needed if any(l not in cells.get(t, {}) for l in ("phone", "desktop"))]
    check("tokens.html", "the sizes table has the floor, touch target and body rows for phone and desktop",
          not missing, ", ".join(missing))
    if not missing:
        phone = {t: v["phone"] for t, v in cells.items() if "phone" in v}
        check("tokens.html", "the prose touch default and floor are the table's phone column",
              f"{phone['size-touch']:g}px by default, never below" in plain_tokens
              and f"never below {phone['target-floor']:g}px" in plain_tokens)
        grew = [f"{t} {a}->{b}" for t, v in cells.items()
                for a, b in (("phone", "tablet"), ("tablet", "desktop")) if a in v and b in v and v[b] > v[a]]
        check("tokens.html", "no size grows from one screen class to the next", not grew, ", ".join(grew))
        both = {t: v for t, v in cells.items() if "phone" in v and "desktop" in v}
        check("tokens.html", "every desktop target stays at or above the 24px floor (WCAG 2.2 SC 2.5.8)",
              all(v["desktop"] >= 24 for t, v in both.items() if t.startswith("size-")))
        check("tokens.html", "desktop body text stays at or above 14px", cells["fs-body"]["desktop"] >= 14)
        check("tokens.html", "phone body text is at least Apple's 17pt default", cells["fs-body"]["phone"] >= 17)

if notes:
    print("\nnotes")
    for note in notes:
        print(f"  - {note}")

print()
if failures:
    print(f"FAILED: {len(failures)} assertion(s)")
    for failure in failures:
        print(f"  - {failure}")
    sys.exit(1)
print("All pages render their content with every <script> removed.")
