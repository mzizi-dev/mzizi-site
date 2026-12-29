#!/usr/bin/env python3
"""Fail when the built site disagrees with the live upstream facts.

The owner's freshness rule (2026-09-30): mzizi.dev must never lag the language
(`mzizi-dev/mzizi`) or the components (`mzizi-registry`, the Mzizi Roots crates
on crates.io, the `@nyuchi/` npm packages). Most of what the site says about
them is read at build time. Some of it cannot be: the language's test count,
for one, comes from a Rust build this site does not run. This script reads each
upstream source and compares it with what `dist/` says.

It needs the network, so it is not in the required CI path. It runs from the
`Freshness` workflow (manual and scheduled) and by hand:

    pnpm build && python3 scripts/check-facts.py dist

A failure means the site has drifted. Fix the site from the upstream source,
not this script, unless the source moved (then fix both, in one commit).

The checks read the built pages' markup and wording, so a page that is reworded
can blind one. `python3 scripts/check-facts.py --self-test` needs no network and
no build: it runs those readers on right and wrong samples, and on the page
sources, and CI runs it on every pull request.
"""

from __future__ import annotations

import html
import json
import os
import pathlib
import re
import subprocess
import sys
import tempfile
import urllib.error
import urllib.request

SELF_TEST = "--self-test" in sys.argv[1:]
DIST = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "dist")
UA = "mzizi-site check-facts (https://github.com/mzizi-dev/mzizi-site)"

LANGUAGE_README = "https://raw.githubusercontent.com/mzizi-dev/mzizi/main/README.md"
LANGUAGE_DESIGN = "https://api.github.com/repos/mzizi-dev/mzizi/contents/design?ref=main"
LANGUAGE_HEAD = "https://api.github.com/repos/mzizi-dev/mzizi/commits/main"
LANGUAGE_CHARTER = "https://raw.githubusercontent.com/mzizi-dev/mzizi/main/CHARTER.md"
LANGUAGE_TRACKER = "https://raw.githubusercontent.com/mzizi-dev/mzizi/main/LANGUAGE-TRACKER.md"
LANGUAGE_ARMS = "https://api.github.com/repos/mzizi-dev/mzizi/contents/benchmarks/arms?ref=main"
TRACKER_LINK = "https://github.com/mzizi-dev/mzizi/blob/main/LANGUAGE-TRACKER.md"
NPM = ("@nyuchi/mzizi-cli", "@nyuchi/mzizi-mcp", "@nyuchi/mzizi-skills")
CRATES = (
    "mzizi-tokens",
    "mzizi-ui",
    "mzizi-brand",
    "mzizi-shell",
    "mzizi-assurance",
    "mzizi-resilience",
    "mzizi-chaos-engine",
    "mzizi-fundi",
    "mzizi-docs",
    "mzizi-discovery",
    "mzizi-harness",
    "mzizi-data",
    "mzizi-mongodb",
    "mzizi-activitypub",
    "mzizi-roots",
    "mzizi-roots-server",
)
COUNT_WORDS = {n: word for n, word in enumerate(
    "one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen "
    "seventeen eighteen nineteen twenty".split(), start=1)}
API = os.environ.get("MZIZI_API_ORIGIN", "https://api.mzizi.dev").rstrip("/") + "/v1"
MCP_REGISTRY = "https://registry.modelcontextprotocol.io/v0/servers?search=mzizi-mcp"
MCP_NAME = "io.github.mzizi-dev/mzizi-mcp"

failures: list[str] = []
notes: list[str] = []


def check(label: str, ok: bool, detail: str = "") -> None:
    print(f"  [{'ok  ' if ok else 'FAIL'}] {label}" + (f" — {detail}" if detail else ""))
    if not ok:
        failures.append(f"{label} {detail}".strip())


def fetch(url: str) -> str:
    headers = {"user-agent": UA, "accept": "application/json"}
    if url.startswith("https://api.github.com/") and os.environ.get("GITHUB_TOKEN"):
        headers["authorization"] = f"Bearer {os.environ['GITHUB_TOKEN']}"
    request = urllib.request.Request(url, headers=headers)
    with urllib.request.urlopen(request, timeout=30) as response:
        return response.read().decode("utf-8")


def fetch_json(url: str):
    return json.loads(fetch(url))


def reader_text(path: pathlib.Path) -> str:
    """A file as a reader sees it: tags, scripts and backticks gone, spaces collapsed."""
    raw = path.read_text(encoding="utf-8")
    if path.suffix == ".html":
        raw = re.sub(r"<(script|style)\b.*?</\1>", " ", raw, flags=re.S | re.I)
        raw = re.sub(r"<[^>]+>", " ", raw)
        raw = html.unescape(raw)
    return re.sub(r"\s+", " ", raw.replace("`", "").replace("*", ""))


def compiler_lines() -> str:
    """compiler/src's line count at the language's main, counted in the source.

    Not read from the README: the README can lag its code (it said 12,644 at
    9a88e1d, where the code is 12,706), and the landing page's figure is from a
    fresh build, not the README. Anonymous git, so no API rate limit. Lines are
    counted as `git grep -c ''` counts them.
    """
    with tempfile.TemporaryDirectory(prefix="mzizi-lang-") as tmp:
        try:
            git = lambda *args: subprocess.run(["git", "-C", tmp, *args], check=True,
                                               capture_output=True, text=True, timeout=120).stdout
            subprocess.run(["git", "clone", "--quiet", "--depth", "1", "--filter=blob:none", "--no-checkout",
                            "https://github.com/mzizi-dev/mzizi", tmp],
                           check=True, capture_output=True, text=True, timeout=120)
            git("checkout", "--quiet", "HEAD", "--", "compiler/src")
            total = 0
            for name in filter(None, git("ls-files", "compiler/src").split("\n")):
                text = (pathlib.Path(tmp) / name).read_text(encoding="utf-8")
                total += 0 if text == "" else text.count("\n") + (0 if text.endswith("\n") else 1)
        except (subprocess.SubprocessError, OSError) as error:
            raise ValueError(f"could not count compiler/src: {error}") from error
    return f"{total:,}"


def upstream(label: str, get):
    """Read one upstream fact. A source that cannot be read is a failure, not a pass."""
    try:
        return get()
    except (urllib.error.URLError, TimeoutError, ValueError, KeyError) as error:
        check(f"read {label}", False, str(error))
        return None


def section_at(raw: str, name: str) -> int:
    """Where the first <section> carrying the class `name` starts, or -1. The class is one of
    several ("impl impl-rust split"), in any order, so it is matched as a whole token."""
    for tag in re.finditer(r'<section\b[^>]*\bclass="([^"]*)"', raw):
        if name in tag.group(1).split():
            return tag.start()
    return -1


def leads_with_rust(raw: str) -> bool:
    """A component page has its Rust section, and it comes before the React one."""
    return 0 <= section_at(raw, "impl-rust") < section_at(raw, "impl-react")


def names_crate(text: str, crate: str) -> bool:
    """The page's text names this crate, and not one whose name only starts the same."""
    return re.search(rf"The API names the crate {re.escape(crate)}(?![\w-])", text) is not None


def roots_claims(text: str) -> set[tuple[str, str]]:
    """Every "<count> crates on crates.io at <version>" on a page: how many, and which version."""
    return set(re.findall(r"\b(\w+) crates on crates\.io at ([0-9]+\.[0-9]+\.[0-9]+)", text))


def tracker_marks(raw: str) -> dict[str, str]:
    """/language's condensed tracker: each area with its mark."""
    return {html.unescape(area).strip(): mark.strip() for area, mark in
            re.findall(r'<th scope="row"[^>]*>([^<]+)</th>\s*<td[^>]*>\s*((?:[✅🟡📝❌]\s*)+)', raw)}


def wrong_marks(marks: dict[str, str], rows: dict[str, str]) -> list[str]:
    """The areas that stand for one tracker row and do not carry its mark."""
    return [f"{area} {marks.get(area, 'missing')}, the tracker has {row} {rows.get(row, 'missing')}"
            for area, row in AREA_ROWS.items() if marks.get(area) != rows.get(row)]


# The areas of /language's condensed tracker that stand for one row of LANGUAGE-TRACKER.md.
AREA_ROWS = {"Modules and imports": "P1", "Standard library": "P2", "Numbers": "C5", "Text operations": "C6",
             "Collections": "C7", "User types": "C8", "Error handling": "C9", "Build targets": "P11"}


def self_test() -> None:
    """The readers above, on right and wrong samples and on the page sources. No network, no build."""
    rust, react = '<section class="impl impl-rust split" id="rust">', '<section class="impl impl-react split" id="react">'
    none = '<section class="impl impl-none split" id="rust">'
    check("Rust before React passes", leads_with_rust(rust + react))
    check("extra attributes and another class order pass",
          leads_with_rust('<section data-x class="split impl-rust impl">' + react))
    check("React before Rust fails", not leads_with_rust(react + rust))
    check("a page with no Rust section fails", not leads_with_rust(none + react))
    check("a page with no React section fails", not leads_with_rust(rust))
    check("a class that only starts the same fails",
          not leads_with_rust('<section class="impl impl-rust-old">' + react))
    check("the crate a page names passes", names_crate("The API names the crate mzizi-roots on crates.io", "mzizi-roots"))
    check("another crate fails", not names_crate("The API names the crate mzizi-ui on crates.io", "mzizi-roots"))
    check("a crate whose name only starts the same fails",
          not names_crate("The API names the crate mzizi-roots-server on crates.io", "mzizi-roots"))
    check("the Roots claim is read with its count and version",
          roots_claims("the Rust components: sixteen crates on crates.io at 0.26.0, with") == {("sixteen", "0.26.0")})
    check("a claim with no version is not a claim", roots_claims("sixteen crates on crates.io, with") == set())
    sample = "".join(f'<tr><th scope="row" data-astro-cid-x>{area}</th><td data-astro-cid-x>✅ in a program</td></tr>'
                     for area in AREA_ROWS)
    built = {row: "✅" for row in AREA_ROWS.values()}
    check("marks that match the tracker pass", wrong_marks(tracker_marks(sample), built) == [])
    check("one mark that lags the tracker fails",
          len(wrong_marks(tracker_marks(sample), {**built, "P1": "🟡"})) == 1)
    check("a table that cannot be read fails", len(wrong_marks(tracker_marks("<table></table>"), built)) == len(AREA_ROWS))
    # The page sources still say what the readers look for, so a rename fails here first.
    src = pathlib.Path(__file__).resolve().parent.parent / "src" / "pages"
    component = (src / "components" / "[name].astro").read_text(encoding="utf-8")
    check("components/[name].astro has the sections the check reads, Rust first", leads_with_rust(component))
    ecosystem = (src / "ecosystem.astro").read_text(encoding="utf-8").replace("${rootsAt}", " at 0.0.0")
    check("ecosystem.astro states the Roots crates once, with a build-time version, and counts this script's list",
          roots_claims(ecosystem) == {(COUNT_WORDS[len(CRATES)], "0.0.0")}, str(sorted(roots_claims(ecosystem))))
    language = (src / "language.astro").read_text(encoding="utf-8")
    check("language.astro has every area the tracker check reads",
          all(f'area: "{area}"' in language for area in AREA_ROWS))


if SELF_TEST:
    print("check-facts.py's own readers")
    self_test()
    sys.exit(1 if failures else 0)

pages = {
    name: reader_text(DIST / name)
    for name in ("index.html", "language.html", "ecosystem.html", "cli.html", "components.html", "llms.txt",
                 ".well-known/mcp.json")
}

# --- the language -------------------------------------------------------------
print("the language (mzizi-dev/mzizi main)")
readme = upstream("the language README", lambda: fetch(LANGUAGE_README))
if readme:
    # The README lags its code (it says 765 in 29 suites, its 20 October figures), so the
    # site's figures are measured (src/lib/progress.ts says how) and held here. They count the
    # compiler and the benchmark harness; the README counts the whole workspace. A README count that
    # moves means the figures need re-measuring (a failure).
    MEASURED_TESTS, MEASURED_SUITES = 783, 33
    README_TESTS = 765
    tests = re.search(r"\b([\d,]+) tests in (\d+) suites\b", readme)
    if tests:
        readme_n = int(tests.group(1).replace(",", ""))
        check(f"the README's test count is still {README_TESTS}, the one the figures were measured beside",
              readme_n == README_TESTS, f"it says {readme_n}: measure the site's figures again")
        notes.append(f"the language README says {readme_n} tests in {tests.group(2)} suites in the workspace; the site "
                     f"cites the measured {MEASURED_TESTS} in {MEASURED_SUITES} in the compiler and the harness.")
    n, suites = MEASURED_TESTS, MEASURED_SUITES
    check(f"index.html shows {n} tests, {suites} suites",
          re.search(rf"{n}\s*tests, {suites} suites", pages["index.html"]) is not None)
    for page in ("language.html", "llms.txt"):
        check(f"{page} says {n} tests in {suites} suites", f"{n} tests in {suites} suites" in pages[page])
lines = upstream("the language's compiler/src", compiler_lines)
if lines:
    check(f"index.html shows {lines} lines in the compiler (counted in the source)",
          f"{lines} lines of Rust in the compiler" in pages["index.html"])

# The commit the figures cite. A newer main is not by itself drift (the figures
# may still hold), so this is a note for the freshness agent, not a failure.
head = upstream("the language's main commit", lambda: fetch_json(LANGUAGE_HEAD)["sha"])
cited = re.search(r"mzizi-dev/mzizi/commit/([0-9a-f]{7,40})", (DIST / "index.html").read_text(encoding="utf-8"))
if head and cited:
    if head.startswith(cited.group(1)):
        print(f"  [ok  ] index.html's figures cite main ({cited.group(1)})")
    else:
        notes.append(f"language main is {head[:7]}; index.html's figures cite {cited.group(1)}. "
                     "Re-run the figures (cargo test --workspace, lines in compiler/src, mz contract) and bump the commit.")

design = upstream("the language's design/ listing", lambda: fetch_json(LANGUAGE_DESIGN))
if design:
    rfcs = sorted(entry["name"] for entry in design if re.match(r"RFC-\d{4}-.*\.md$", entry["name"]))
    raw_language = (DIST / "language.html").read_text(encoding="utf-8")
    for rfc in rfcs:
        link = f"https://github.com/mzizi-dev/mzizi/blob/main/design/{rfc}"
        check(f"language.html links {rfc}", link in raw_language)
        check(f"llms.txt links {rfc}", link in pages["llms.txt"])
    # /ecosystem gives the RFCs as a range. A new one moves its end, and one it calls unmerged that is on main is stale.
    if rfcs:
        check(f"ecosystem.html's RFC range ends at {rfcs[-1][:8]}", f"RFC-0001 to {rfcs[-1][:8]}" in pages["ecosystem.html"])
        unmerged = re.findall(r"([^,(;]*\bnot merged)", pages["ecosystem.html"])
        merged = sorted({n for claim in unmerged for n in re.findall(r"\b0\d{3}\b", claim)}
                        & {rfc[4:8] for rfc in rfcs})
        check("ecosystem.html calls no RFC on main unmerged", not merged, ", ".join(merged))

# The charter's version. Every page that names a charter version names this one.
charter = upstream("the language's CHARTER.md", lambda: fetch(LANGUAGE_CHARTER))
if charter:
    version = re.search(r"Mzizi Research Charter, v(\d+\.\d+)", charter)
    title = re.search(r"^# (.+)$", charter, re.M)
    check("CHARTER.md states its version", version is not None)
    if version:
        current = version.group(1)
        for name, text in pages.items():
            cited = set(re.findall(r"(?:charter|CHARTER\.md)\W{0,3}(?:\(|, )?v(\d+\.\d+)\b", text, re.I))
            check(f"{name} names no charter version but v{current}", cited <= {current},
                  ", ".join(sorted(cited - {current})))
        for name in ("language.html", "llms.txt"):
            check(f"{name} cites charter v{current}",
                  re.search(rf"(?:charter|CHARTER\.md)\W{{0,3}}(?:\(|, )?v{re.escape(current)}\b", pages[name], re.I) is not None)
    if title:
        heading = title.group(1).strip()
        check(f"llms.txt carries the charter's title, “{heading}”", heading in pages["llms.txt"])

# The tracker (owner, 2026-09-30): LANGUAGE-TRACKER.md is the one list of what
# Mzizi still needs, and every capability claim on the site comes from it. The
# site says what a program has (PRESENT) and what Mzizi has none of yet
# (MISSING). The moment a MISSING row turns ✅ upstream, or a PRESENT row is not
# on main in at least a narrow form (🟡 or ✅), that sentence is wrong and this
# fails until it is rewritten.
tracker = upstream("the language's LANGUAGE-TRACKER.md", lambda: fetch(LANGUAGE_TRACKER))
PRESENT = "In a program, Mzizi has expressions, bindings, functions, control flow, error handling, text operations, collections and records with methods"
MISSING = "no standard library or concurrency yet"
PARTLY = "modules work in part"
if tracker:
    rows = dict(re.findall(r"^\|\s*([A-Z]\d+)\s*\|[^|]*\|\s*(✅|🟡|📝|❌)\s*\|", tracker, re.M))
    # C1 expressions, C2 bindings, C3 functions, C4 control flow, C7 collections,
        # C8 records and methods, C9 error handling, C6 text operations (the program's rows that are on main).
    present = {"C1": "expressions", "C2": "bindings", "C3": "functions", "C4": "control flow",
               "C6": "text operations", "C7": "collections", "C8": "records and methods", "C9": "error handling"}
    # P2 standard library, P9 concurrency: neither is built. P1 modules is partly built.
    absent_rows = {"P2": "standard library", "P9": "concurrency"}
    check("the tracker has every row the site's sentences name", all(r in rows for r in (*present, *absent_rows, "C6")),
          ", ".join(r for r in (*present, *absent_rows, "C6") if r not in rows))
    # The sentence says a row is missing: it must not be ✅ (or 🟡 for P-rows).
    turned = [f"{absent_rows[r]} ({r} {rows.get(r)})" for r in absent_rows if rows.get(r) != "❌"]
    # /language's condensed table carries the tracker's own mark for each area that is one row.
    marks = tracker_marks((DIST / "language.html").read_text(encoding="utf-8"))
    check("language.html's table carries the tracker's marks", not wrong_marks(marks, rows),
          "; ".join(wrong_marks(marks, rows)))
    # Every Tier 1 row is ✅ (M1 is met): C1–C10 on main.
    m1_met = all(rows.get(f"C{i}") == "✅" for i in range(1, 11))
    # What a program has: each named row must be ✅ or 🟡 on main.
    absent = [f"{present[r]} ({r} {rows.get(r, 'missing')})" for r in present if rows.get(r) not in ("✅", "🟡")]
    for name in ("index.html", "language.html", "llms.txt"):
        check(f"{name} says Mzizi has {MISSING}", MISSING in pages[name])
        check(f"{name}'s list of what Mzizi lacks matches the tracker", not turned,
              f"the tracker has {', '.join(turned)} not ❌" if turned else "")
        check(f"{name} says {PARTLY}, as the tracker does (P1 🟡)", (PARTLY in pages[name]) == (rows.get("P1") == "🟡"),
              f"the tracker has P1 {rows.get('P1')}")
        check(f"{name} does not say Mzizi has no modules", "no modules" not in pages[name])
        has = PRESENT in pages[name]
        check(f"{name} says “{PRESENT}”", has)
        check(f"{name}'s list of what a program has matches the tracker", not (has and absent),
              f"the tracker does not have {', '.join(absent)} on main" if absent else "")
    check("the tracker has every Tier 1 row C1–C10 ✅, so M1 is met", m1_met,
          ", ".join(f"C{i} {rows.get(f'C{i}')}" for i in range(1, 11) if rows.get(f"C{i}") != "✅"))
    for name in ("index.html", "language.html", "llms.txt"):
        check(f"{name} says M1 is met", "M1" in pages[name] and "is met" in pages[name])
    for name in ("index.html", "language.html"):
        raw = (DIST / name).read_text(encoding="utf-8")
        check(f"{name} links the tracker as “What still has to be built”",
              f'href="{TRACKER_LINK}"' in raw and "What still has to be built" in pages[name])
    check("llms.txt links the tracker", TRACKER_LINK in pages["llms.txt"])
    # Lowering (P3): today a service lowers and nothing else does.
    if rows.get("P3") == "✅":
        check("the site's lowering claim matches the tracker (P3 is ✅: everything lowers)", False)
    elif rows.get("P3") == "🟡":
        for name in ("index.html", "language.html"):
            check(f"{name} says a service lowers and no component does (tracker P3 🟡)",
                  "local Rust + axum package" in pages[name] and "No component lowers yet" in pages[name])

# The benchmark arms: every directory in benchmarks/arms/ is an arm that
# exists; the /language table says "exists" for exactly those, and "not added
# yet" for the rest, and the landing page's React arm follows the same listing.
arms = upstream("the language's benchmarks/arms/ listing", lambda: fetch_json(LANGUAGE_ARMS))
if arms:
    # lib/ holds the arms' shared scripts; it is not an arm.
    present = {entry["name"] for entry in arms if entry["type"] == "dir"} - {"lib"}
    raw_language = (DIST / "language.html").read_text(encoding="utf-8")
    # Astro adds data-astro-cid-* attributes to scoped elements, so match tags loosely.
    table = dict(re.findall(r'<th scope="row"[^>]*><code[^>]*>([^<]+)</code></th>.*?<td class="state"[^>]*>([^<]+)</td>',
                            raw_language, re.S))
    check("language.html has an arms table", bool(table))
    for arm in sorted(present):
        check(f"language.html lists the {arm} arm as existing", table.get(arm, "").startswith("exists"),
              table.get(arm, "missing"))
    for arm, state in sorted(table.items()):
        if arm not in present:
            check(f"language.html says the {arm} arm is not added yet", state.startswith("not added"), state)
    react = re.search(r"TypeScript · React\s*(exists, never run|exists|not added yet)", pages["index.html"])
    check("index.html's React arm state follows benchmarks/arms/",
          react is not None and (react.group(1).startswith("exists") == ("react" in present)),
          react.group(1) if react else "missing")

# Progress toward M2 (owner, 2026-10-07; M1 met in v0.8.0; v0.9.0 on 2026-10-20). The landing page and /language list
# the pull requests that are in progress, labelled as not available. One that
# has merged or closed is no longer in progress: move it to "On main today" in
# src/lib/progress.ts and llms.txt. A pull request that merges into main and turns a tracker row ✅
# also changes what the site says Mzizi lacks (the tracker check above).
print("\nprogress toward M2 (open pull requests)")
PULL = r'https://github\.com/mzizi-dev/mzizi/pull/(\d+)'
raw_index = (DIST / "index.html").read_text(encoding="utf-8")
column = raw_index.split('id="toward-m2"', 1)
check("index.html has the “In progress toward M2” column (id toward-m2)", len(column) == 2)
listed = sorted({int(n) for n in re.findall(r'href="' + PULL + '"', column[1].split("</ul>", 1)[0])}) if len(column) == 2 else []
# llms.txt carries the same list by hand, under its "In progress toward M2" item.
llms_raw = (DIST / "llms.txt").read_text(encoding="utf-8")
llms_block = re.search(r"\*\*In progress toward M2, not available:\*\*(.*?)\n- \*\*", llms_raw, re.S)
check("llms.txt has its “In progress toward M2” list", llms_block is not None)
llms_listed = sorted({int(n) for n in re.findall(PULL, llms_block.group(1))}) if llms_block else []
check("llms.txt lists the same pull requests in progress as index.html", llms_listed == listed,
      f"llms.txt {llms_listed}, index.html {listed}")
check("index.html's “In progress toward M2” column links M2's tracking issue #110",
      len(column) == 2 and 'href="https://github.com/mzizi-dev/mzizi/issues/110"' in column[1].split("</ul>", 1)[0])
for number in sorted(set(listed) | set(llms_listed)):
    state = upstream(f"mzizi-dev/mzizi#{number}",
                     lambda: fetch_json(f"https://api.github.com/repos/mzizi-dev/mzizi/pulls/{number}"))
    if state:
        merged = state.get("merged_at")
        is_open = state["state"] == "open"
        check(f"#{number} is still open, as the site says", is_open,
              "" if is_open else
              f"merged into {state['base']['ref']} on {merged[:10]}: move it out of “In progress”"
              if merged else "closed: take it out of “In progress”")
# Every open pull request that works toward M2 (its body refers to #110, or to #69,
# M1's issue, which earlier M2 work cited) is listed.
# A release pull request is not work toward M2, though its body quotes the
# entries that do.
open_prs = upstream("the language's open pull requests",
                    lambda: fetch_json("https://api.github.com/repos/mzizi-dev/mzizi/pulls?state=open&per_page=100"))
if open_prs is not None:
    for pr in open_prs:
        if pr["base"]["ref"] == "main" and pr["title"].startswith("chore(release)"):
            print(f"  [note] #{pr['number']} is a release pull request ({pr['title']}), not listed in progress")
            continue
        if re.search(r"(?<![\w/])#(69|110)\b|issues/(69|110)\b", pr.get("body") or ""):
            check(f"#{pr['number']} (open, refs #110 or #69) is listed in progress toward M2",
                  pr["number"] in listed, pr["title"])
# Staging released: RFC-0013 reaching main's design/ means the "Landing on
# staging" column has shipped. Move its items to "On main today", and re-read
# the tracker (C1–C5 and C10 may be ✅, which changes what the site says Mzizi
# lacks).
if design and any(entry["name"].startswith("RFC-0013") for entry in design):
    hits = [name for name in pages
            if "mzizi/blob/staging/design/RFC-0013" in (DIST / name).read_text(encoding="utf-8")
            or re.search(r"RFC-0013[^.]{0,200}\bnot yet (on|released to) main\b", pages[name], re.I)]
    check("no page still places RFC-0013 on staging (it is in main's design/)", not hits, ", ".join(hits))
# mz run reaching main (tracker C10 ✅): no page may still say it is not there.
if tracker and rows.get("C10") == "✅":
    hits = [name for name, text in pages.items()
            if re.search(r"\bmz run\b[^.]{0,120}(\bnot (yet )?(on|released to) main\b|\bon (the )?staging\b)|\bno mz run\b",
                         text, re.I)]
    check("no page says mz run is not on main (tracker C10 is ✅)", not hits, ", ".join(hits))
# Tracker rows C1–C5, C9 and C10 read ✅ on main (#92): a page that still says the
# tracker marks them 🟡 is stale, and so is the "Landing on staging" column if it
# lists them as waiting for a release.
if tracker and all(rows.get(r) == "✅" for r in ("C1", "C2", "C3", "C4", "C5", "C9", "C10")):
    hits = [name for name, text in pages.items()
            if re.search(r"still (marks|reads?) (those rows|C1–C5|C1–C4)[^.]{0,80}🟡|rows \(C1–C5, C9, C10\) 🟡", text)]
    check("no page says the tracker still marks C1–C5, C9 and C10 🟡 (they are ✅ on main)", not hits, ", ".join(hits))

# The skill pages carry @nyuchi/mzizi-skills as /v1/skills serves it. Language
# facts in them that went stale upstream are the skills-freshness agent's to
# fix, not this site's, so they are notes here, not failures.
skill_stale = re.compile(r"\bnothing lowers yet\b|\bRFC is being written\b|(?:charter|CHARTER\.md)\W{0,3}(?:\(|, )?v0\.[0-3]\b", re.I)
skill_pages = sorted((DIST / "skills").glob("*.html")) if (DIST / "skills").is_dir() else []
lagging = [p.name for p in skill_pages if skill_stale.search(reader_text(p))]
if lagging:
    notes.append(f"skill pages still carry pre-62a0f32 language facts ({', '.join(lagging)}): "
                 "@nyuchi/mzizi-skills lags the language; tell the skills-freshness agent.")

# The language's release tag. The pages name TAG (main-release.yml tags main
# after CI passes); the tag must exist and point at the commit the figures cite.
print("\nthe language's release tag")
TAG = "v0.35.0"
tag_commit = upstream(f"tag {TAG}", lambda: fetch_json(f"https://api.github.com/repos/mzizi-dev/mzizi/commits/{TAG}")["sha"])
if tag_commit:
    cited_tag = re.search(r"mzizi-dev/mzizi/commit/([0-9a-f]{7,40})", (DIST / "index.html").read_text(encoding="utf-8"))
    check(f"the tag {TAG} points at the commit the figures cite",
          cited_tag is not None and tag_commit.startswith(cited_tag.group(1)),
          f"{TAG} is {tag_commit[:7]}, the page cites {cited_tag.group(1) if cited_tag else 'none'}")
    for name in ("index.html", "language.html", "llms.txt"):
        check(f"{name} names the tag {TAG}", TAG in pages[name])

# The pilot count. The headline and llms.txt say how many pilots have run; that is the
# number of directories in benchmarks/results/ upstream.
print("\nthe pilots")
listing = upstream("the language's benchmarks/results listing",
                   lambda: fetch_json("https://api.github.com/repos/mzizi-dev/mzizi/contents/benchmarks/results"))
if listing:
    pilots = sum(1 for e in listing if e.get("type") == "dir")
    words = {1: "one", 2: "two", 3: "three", 4: "four", 5: "five", 6: "six"}
    word = words.get(pilots, str(pilots))
    check(f"index.html says {word} pilots", re.search(rf"\b{word} pilots\b", pages["index.html"], re.I) is not None,
          f"benchmarks/results has {pilots} pilot directories")
    check(f"llms.txt says {word} pilots", re.search(rf"\b{word} pilots\b", pages["llms.txt"], re.I) is not None,
          f"benchmarks/results has {pilots} pilot directories")

# --- npm ---------------------------------------------------------------------
print("\nnpm (latest dist-tags)")
npm_latest: dict[str, str] = {}
for package in NPM:
    latest = upstream(package, lambda: fetch_json(f"https://registry.npmjs.org/{package.replace('/', '%2f')}/latest")["version"])
    if not latest:
        continue
    npm_latest[package] = latest
    short = package.split("/")[1]
    # llms.txt's dated version list names each package with its version.
    listed = re.findall(rf"{re.escape(short)} ([0-9]+\.[0-9]+\.[0-9]+)\b(?! and later)", pages["llms.txt"])
    check(f"llms.txt lists {package} at {latest}", latest in listed, f"llms.txt says {sorted(set(listed)) or 'nothing'}")
    if short == "mzizi-mcp":
        # Every "mzizi-mcp <version>" anywhere on the site is a claim about the live server.
        for name in ("index.html", "ecosystem.html", "llms.txt", ".well-known/mcp.json"):
            stale = sorted(set(re.findall(r"mzizi-mcp ([0-9]+\.[0-9]+\.[0-9]+)", pages[name])) - {latest})
            check(f"{name} names no older mzizi-mcp than {latest}", not stale, ", ".join(stale))

# --- crates.io ---------------------------------------------------------------
print("\ncrates.io (Mzizi Roots)")
# llms.txt gives the Roots crates one version, dated: "Mzizi Roots on crates.io, all 0.1.0".
published: dict[str, str] = {}
crate_versions = set(re.findall(r"Mzizi Roots on crates\.io, all ([0-9]+\.[0-9]+\.[0-9]+)", pages["llms.txt"]))
for crate in CRATES:
    version = upstream(crate, lambda: fetch_json(f"https://crates.io/api/v1/crates/{crate}")["crate"]["max_version"])
    if not version:
        continue
    check(f"llms.txt names {crate} at {version}",
          re.search(rf"\b{re.escape(crate)}\b", pages["llms.txt"]) is not None and crate_versions == {version},
          f"llms.txt says {sorted(crate_versions) or 'no version'}")
    published[crate] = version
    if crate == "mzizi-roots":
        # /ecosystem's registry card counts the crates and gives them one version, read at build time.
        stated_eco = roots_claims(pages["ecosystem.html"])
        count = COUNT_WORDS[len(CRATES)]
        check(f"ecosystem.html names the {count} Roots crates at {version}", stated_eco == {(count, version)},
              f"ecosystem.html says {sorted(stated_eco) or 'no version'}")
    if crate in ("mzizi-ui", "mzizi-brand", "mzizi-roots"):
        check(f"components.html shows {crate} at {version}", f"{version}" in pages["components.html"]
              and "not on crates.io yet" not in pages["components.html"])
        check(f"cli.html shows {crate} at {version}", f"{crate} ({version})" in pages["cli.html"]
              or f"at {version}" in pages["cli.html"])

# --- the Rust documents (api.mzizi.dev /v1/rs/<name>) -------------------------
# Every component in the Roots list must lead its page with Rust and name the
# crate its own document names. The crate differs by node (mzizi-ui for the
# primitives, mzizi-brand for the brand components), so a page that names one
# crate for all of them has drifted from the gateway's registry pin.
print("\nthe Rust documents (api.mzizi.dev /v1/rs/<name>)")
raw_components = (DIST / "components.html").read_text(encoding="utf-8")
roots_list = re.search(r'<ul class="roots-list">(.*?)</ul>', raw_components, re.S)
check("components.html has a Roots list", roots_list is not None)
roots = re.findall(r'href="/components/([^"]+)"', roots_list.group(1)) if roots_list else []
named: dict[str, list[str]] = {}
for name in roots:
    document = upstream(f"/v1/rs/{name}", lambda: fetch_json(f"{API}/rs/{name}"))
    if not document:
        continue
    crate = document["crate"]["name"]
    named.setdefault(crate, []).append(name)
    raw_page = (DIST / "components" / f"{name}.html").read_text(encoding="utf-8")
    leads, names = leads_with_rust(raw_page), names_crate(reader_text(DIST / "components" / f"{name}.html"), crate)
    check(f"components/{name}.html leads with Rust and names {crate}", leads and names,
          "" if leads and names else "it names another crate, or none" if leads else "its Rust section is missing or not first")
for crate, components in sorted(named.items()):
    print(f"  [note] {crate}: {len(components)} components")
    if crate not in published:
        version = upstream(crate, lambda: fetch_json(f"https://crates.io/api/v1/crates/{crate}")["crate"]["max_version"])
        check(f"{crate}, named by /v1/rs, is in this script's CRATES list", False,
              f"on crates.io at {version}" if version else "")
        if version:
            published[crate] = version

# While every crate the site could name is on crates.io, no page may say one is
# not. The pages ask crates.io at build time, so this catches wording typed in
# by hand that the build cannot correct.
not_published = re.compile(r"not on crates\.io( yet)?|(while|until) (the|a) crate is (unpublished|published)|crate is unpublished", re.I)
if published and all(crate in published for crate in (*CRATES, *named)):
    built_text = [p for p in DIST.rglob("*") if p.suffix in (".html", ".txt") and "pagefind" not in p.parts]
    hits = [str(p.relative_to(DIST)) for p in built_text if not_published.search(reader_text(p))]
    check("no page says a Roots crate is not on crates.io", not hits, ", ".join(hits[:5]))

# --- the MCP Registry --------------------------------------------------------
print("\nthe MCP Registry")
listing = upstream("the MCP Registry", lambda: fetch_json(MCP_REGISTRY))
if listing is not None:
    # The search returns every published version of a server; the one marked
    # isLatest is the listing a client installs.
    names: dict[str, str] = {}
    for entry in listing.get("servers", []):
        official = entry.get("_meta", {}).get("io.modelcontextprotocol.registry/official", {})
        if official.get("isLatest", True) or entry["server"]["name"] not in names:
            names[entry["server"]["name"]] = entry["server"]["version"]
    check(f"{MCP_NAME} is listed", MCP_NAME in names, ", ".join(sorted(names)) or "no entries")
    check(f"llms.txt names {MCP_NAME}", MCP_NAME in pages["llms.txt"])
    # The Registry entry can trail npm. llms.txt says so, dated, while it does
    # ("still lists the 0.10.1 release"), and must stop saying so once it catches up.
    listed_version = names.get(MCP_NAME)
    trailing = re.findall(r"still lists the ([0-9]+\.[0-9]+\.[0-9]+) release", pages["llms.txt"])
    npm_mcp = npm_latest.get("@nyuchi/mzizi-mcp")
    if listed_version and npm_mcp:
        if listed_version == npm_mcp:
            check(f"llms.txt does not say the Registry trails npm (both at {npm_mcp})", not trailing,
                  ", ".join(trailing))
        else:
            check(f"llms.txt says the Registry still lists {listed_version} (npm is at {npm_mcp})",
                  trailing == [listed_version], ", ".join(trailing) or "it says nothing")
    for name in names:
        if name != MCP_NAME:
            check(f"the site does not name the other listing {name}",
                  all(name not in text for text in pages.values()))

if notes:
    print("\nnotes")
    for note in notes:
        print(f"  - {note}")

# --- sizes: the site and the registry's CSS must agree -----------------------------
# Owner, 2026-11-01: sizes follow Apple's HIG on a phone and step down on a wide
# screen with a fine pointer. /tokens renders the registry's size roles from the
# globals.css the API serves (src/lib/registry.ts getSizeLayers). This parses
# that CSS a second time, in another language, and holds the built page to it, so
# a change to either side that the other does not follow fails here.
print("\nsizes (api.mzizi.dev globals.css vs /tokens)")
SIZE_TOKENS = ["target-floor", "size-touch", "size-control", "size-control-sm", "size-control-lg",
               "size-control-icon", "size-field", "fs-h1", "fs-h2", "fs-body", "fs-small", "fs-caption"]


MEDIA_ROOT = re.compile(r"@media\s+([^{]+?)\s*\{\s*:root\s*\{([^}]*)\}\s*\}")
LEGACY_ROOT = re.compile(r':root\[data-mzizi-sizes="legacy"\]\s*\{[^}]*\}')


def size_layers(css: str) -> dict[str, dict[str, float]]:
    """The same reading as src/lib/registry.ts parseSizeLayers: base declarations, first matching block."""
    def decls(block: str) -> dict[str, float]:
        found: dict[str, float] = {}
        for name, value, unit in re.findall(r"^\s*--([a-z0-9-]+):\s*([\d.]+)(rem|px)\b", block, re.M):
            if name in SIZE_TOKENS and name not in found:
                found[name] = round(float(value) * (16 if unit == "rem" else 1), 2)
        return found

    layers = {"phone": decls(LEGACY_ROOT.sub("", MEDIA_ROOT.sub("", css)))}
    media = MEDIA_ROOT.findall(css)
    tablet = next((b for q, b in media if "pointer" not in q and re.search(r"min-width:\s*48rem", q)), None)
    desktop = next((b for q, b in media if re.search(r"pointer:\s*fine", q) and re.search(r"hover:\s*hover", q)), None)
    if tablet is not None:
        layers["tablet"] = {**layers["phone"], **decls(tablet)}
    if desktop is not None:
        layers["desktop"] = {**layers.get("tablet", layers["phone"]), **decls(desktop)}
    return layers


css_doc = upstream("/v1/ui/mzizi-tokens-globals", lambda: fetch_json(f"{API}/ui/mzizi-tokens-globals"))
brand_doc = upstream("/v1/brand", lambda: fetch_json(f"{API}/brand"))
if css_doc and brand_doc:
    css_text = next((f["content"] for f in css_doc["files"] if f["path"].endswith("mzizi-tokens-globals.css")), "")
    check("/v1/ui/mzizi-tokens-globals serves mzizi-tokens-globals.css", bool(css_text))
    served = size_layers(css_text)
    check("a fine-pointer block in the CSS is read as the desktop layer (the parser has not gone blind)",
          ("pointer: fine" not in css_text and "pointer:fine" not in css_text) or "desktop" in served)
    tokens_page = (DIST / "tokens.html").read_text(encoding="utf-8")
    cells = {(t, l): float(px) for t, l, px in
             re.findall(r'data-size="([^"]+)" data-layer="([^"]+)" data-px="([\d.]+)"', tokens_page)}
    if len(served) > 1:
        wrong = [f"{t}@{l}: page {cells.get((t, l))} vs API {px}"
                 for l, values in served.items() for t, px in values.items() if cells.get((t, l)) != px]
        extra = [f"{t}@{l}" for (t, l) in cells if (l not in served) or (t not in served[l])]
        check("/tokens shows every size the API's CSS serves, per screen class, and no other", not wrong and not extra,
              "; ".join(wrong[:4] + extra[:4]))
    else:
        check("the API serves no density layer, so /tokens shows no sizes table", not cells,
              "the page shows sizes the API does not serve")
    acc = brand_doc["accessibility"]
    prose = reader_text(DIST / "tokens.html")
    check("/tokens states /v1/brand's touch default and floor",
          f"{acc['defaultTouchTarget']}px by default, never below {acc['minTouchTarget']}px" in prose)
    if len(served) > 1:
        phone = served["phone"]
        check("/v1/brand's touch numbers agree with the CSS it ships with (phone column)",
              acc["defaultTouchTarget"] == phone["size-touch"] and acc["minTouchTarget"] == phone["target-floor"],
              f"brand {acc['defaultTouchTarget']}/{acc['minTouchTarget']} vs css {phone['size-touch']}/{phone['target-floor']}")

print()
if failures:
    print(f"DRIFT: {len(failures)} fact(s) on the site disagree with upstream")
    for failure in failures:
        print(f"  - {failure}")
    sys.exit(1)
print("The built site agrees with every upstream fact checked.")
