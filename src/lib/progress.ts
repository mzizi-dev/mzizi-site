/**
 * Where the language stands: what is on `main`, and what is in progress toward
 * M2. Rendered by src/components/Progress.astro on the landing page and on
 * /language; public/llms.txt says the same by hand.
 *
 * Updated 2026-12-22 from `mzizi-dev/mzizi` at v0.24.0 (52cc7c0, `main`):
 *
 * - The repository is trunk-based since v0.22.0 (28 November): `staging` is
 *   gone, so the "Landing on staging" column went with it. What it listed was
 *   released to `main` in v0.14.0 (14 November).
 * - Capabilities come from LANGUAGE-TRACKER.md at that commit. C1 to C10 are ✅.
 *   New since v0.13.0: Tier U (U1, U7, U9, U10 and U11 are 🟡, none is ✅) and the
 *   gaps K1 to K7 (K5 is 🟡, the rest ❌).
 * - The figures were measured on Linux on 2026-12-22 from a clone of the tag:
 *   `cargo test --features driver` in the compiler, and the benchmark harness's
 *   tests. 742 tests in 32 suites (cargo's result blocks, 29 of them holding
 *   tests), none failed or ignored. The benchmark runner and probe crates were
 *   not run: they need three crates from crates.io, the other two need none. So
 *   742 is not comparable with the 771 this site gave for the whole workspace at
 *   v0.13.0. `compiler/src` is 35,315 lines. `mz harness definition` gives 199
 *   entries, 81 of them diagnostic codes (54 `MZ09xx`, 27 shared), and 49 pending.
 *   Every example with an `.expected` file (12) printed exactly that file.
 *   `mz contract primitives` ran 67 clauses over 12 primitives, none failed.
 * - Open pull requests: on 2026-12-22 none refers to #110 or #69 (M2 and M1). When
 *   one opens toward M2, list it here and in llms.txt; when one merges, move it.
 * - On 2026-12-29 `main` is v0.35.0 (293761d): #203, #207 and #208 merged on 28 December,
 *   the first slice of modules, and P1 and P5 are 🟡. No open pull request refers to #110.
 * - On 2026-12-26 `main` was v0.28.0 (bcd2afa). Since 52cc7c0 one line of
 *   `compiler/src` changed (#201), and RFC-0014's owner decisions were recorded
 *   (#202). #203, a draft, is the first open pull request toward M2. The
 *   figures were not measured again, so MAIN_COMMIT stays.
 */

export const LANG = "https://github.com/mzizi-dev/mzizi";
export const PROGRESS_DATE = "2026-12-26";
export const MAIN_COMMIT = "52cc7c0";
// The release tag MAIN_COMMIT carries, where the figures were measured.
export const RELEASE_TAG = "v0.24.0";
export const RELEASE_TAG_HREF = `${LANG}/releases/tag/${RELEASE_TAG}`;

export type Link = { href: string; label: string };
export type Item = { text: string; links?: Link[] };

const pr = (n: number): Link => ({ href: `${LANG}/pull/${n}`, label: `#${n}` });

export const M1_ISSUE: Link = { href: `${LANG}/issues/69`, label: "#69" };
export const M2_ISSUE: Link = { href: `${LANG}/issues/110`, label: "#110" };
export const RELEASE_PR: Link = pr(109);

export const onMain: Item[] = [
  {
    text: "v0.35.0, on 28 December, is main today. A program can span files (P1, in part): files next to each other import what is marked public and use it by its module's name, mz check, mz build and mz run work on the whole program, and MZ1001 to MZ1009 report what is wrong. An error from rustc is mapped back to the line of the module it came from (P5, in part). Components are still one per file, and mz fix and mz contract work on single files. The Mzizi CLI has it from 0.18.0.",
    links: [
      { href: `${LANG}/releases/tag/v0.35.0`, label: "v0.35.0" },
      pr(203),
      pr(207),
      pr(208),
    ],
  },
  {
    text: "v0.28.0, tagged bcd2afa on 25 December: its compiler differs from v0.24.0, where this page's figures were measured, by one fix: the smallest int may be written with leading zeros (v0.25.0). Before that, from v0.14.0 to v0.24.0, the releases carry repository, packaging and dependency work and no new language construct: the contracts state the Bundu floor, 45px on touch (v0.16.0); the compiler can be published to crates.io as mzizi-lang-compiler (v0.18.0); the mz binary moved to mzizi-dev/mzizi-cli, which installs from npm and crates.io (v0.20.0); the repository dropped its staging branch (v0.22.0); and serde_json moved to 1.0.157 for three advisories (v0.23.0).",
    links: [
      { href: `${LANG}/releases/tag/v0.28.0`, label: "v0.28.0" },
      { href: RELEASE_TAG_HREF, label: RELEASE_TAG },
      pr(201),
      pr(185),
      pr(187),
      pr(190),
      pr(193),
      pr(197),
    ],
  },
  {
    text: "Released as v0.14.0 on 14 November: a component's static view renders to an element tree and serialises with every text node and attribute value escaped (RFC-0017 Wave 0, a library function in compiler/src/render.rs; there is no mz command for it, and nothing renders in a browser or on a server). A contract may carry a render clause, which renders the component and tests the markup; an unrenderable clause is MZ0605. A view string's interpolation may hold int arithmetic, and a view attribute may depend on a prop, so separator sets role from decorative. Three primitives join the nine: label, skeleton and progress. Tracker rows U1, U7, U9, U10 and U11 are 🟡, and none is ✅.",
    links: [
      { href: `${LANG}/releases/tag/v0.14.0`, label: "v0.14.0" },
      pr(156),
      pr(158),
      pr(160),
      pr(168),
    ],
  },
  {
    text: "Function values, wave 1 (RFC-0018, K5 🟡, v0.14.0): a parameter, let or var may have a function type such as fn(int): bool, a named fn is passed by name, and the value is called like a function. Inline functions and captures are not built.",
    links: [pr(169), pr(159)],
  },
  {
    text: "Three server components written in Mzizi as programs, in examples/components/ (v0.14.0): a circuit breaker, base64url and a token-bucket rate gate. None is a library another file can import, none is installed with mz add, and none is the registry's component. Building them found seven gaps, K1 to K7: K5 is 🟡 and the other six are ❌, so the tracker counts no component as built with no gap.",
    links: [pr(157)],
  },
  {
    text: "The five backend arms Mzizi is to be measured against exist (v0.14.0): TypeScript with Hono, Python with FastAPI, Go with net/http, C++20 with cpp-httplib and Rust with axum. None has run an episode, and nothing has been measured against any of them.",
    links: [pr(167)],
  },
  {
    text: "mz check and mz contract take a directory (v0.14.0), reading every .mz file under it in sorted order and printing one summary line.",
    links: [pr(155)],
  },
  {
    text: "Dioxus is out of the stack (owner decision, 2026-11-04): the charter and RFC-0001, RFC-0002 and RFC-0009 carry dated notes, and the Dioxus and Leptos benchmark arms and the pilot results are unchanged.",
    links: [pr(154)],
  },
  {
    text: "Released as v0.13.0 on 1 November. Benchmarks and tooling only: the runner scores backend episodes with the task's probes (#141), public backend development tasks B2 to B5 each with a language-neutral spec and probes (#142; B2 and B3 have a Mzizi reference, B4 and B5 do not, because a service has no state and cannot read a request body), and check-task.sh works on macOS bash 3.2 (#144). Nothing under compiler/, examples/ or primitives/ changed since v0.12.0, and no tracker mark changed. None of it measures Mzizi against another language: the kill-criterion run has not happened.",
    links: [
      { href: `${LANG}/releases/tag/v0.13.0`, label: "v0.13.0" },
      pr(146),
      pr(141),
      pr(142),
      pr(144),
    ],
  },
  {
    text: "Released as v0.12.0 on 29 October. A service that mz build lowers now reads HOST as well as PORT (default 127.0.0.1, as before; a container sets 0.0.0.0, and a value that is not an IP address stops the service with exit 1), its Cargo.toml carries a slim release profile (lto, codegen-units = 1, panic = abort, strip, overflow-checks), and its tokio pin moves to 1.53.3 for RUSTSEC-2026-0386 (#134, fixing #132, #133 and #136). The size and memory figures in the changelog measure Rust's output through Mzizi's lowering, not a Mzizi advantage. It also publishes the write-ups of pilots 3 and 4 (#138, #139); both sat at the ceiling and separated no arms, and neither is the kill-criterion run.",
    links: [
      { href: `${LANG}/releases/tag/v0.12.0`, label: "v0.12.0" },
      pr(140),
      pr(134),
      pr(138),
      pr(139),
    ],
  },
  {
    text: "Released as v0.11.0 and v0.10.0 on 21 October: documentation and CI only, no compiler change. v0.11.0 carries the 20 October target decision into LANGUAGE-TRACKER.md row P11 and design/ROADMAP.md: three targets (Cloudflare Workers, containers on any OCI host, bare metal), with RFC-0016 (#123, a draft) approved as design only; the build waits for the Phase 0 gate and no container or Workers target exists. It also records squash merging through the merge queue. v0.10.0 makes CI report on merge queue runs.",
    links: [
      { href: `${LANG}/releases/tag/v0.11.0`, label: "v0.11.0" },
      pr(128),
      pr(121),
      pr(126),
      { href: `${LANG}/releases/tag/v0.10.0`, label: "v0.10.0" },
      pr(125),
      pr(124),
    ],
  },
  {
    text: "Released as v0.9.0 on 20 October: main-release.yml tagged 6f7b096 after CI passed. It carries the C6 review follow-ups (#112, for issue #107): an option return the signature cannot build reports MZ0919 only; MZ0962 names another language's spelling as written; and the int minimum, -9223372036854775808, is read as a literal under a unary minus (RFC-0013 §3.1). It carries RFC-0014, the Tier 2 design, as a draft (#111): modules, the standard library and Rust crate interop are designed there and not built. It also carries the rust-toolchain pins (#113, #116), the README and charter without a UI framework's name (#115), and the dated changelog (#119).",
    links: [
      { href: `${LANG}/releases/tag/v0.9.0`, label: "v0.9.0" },
      pr(120),
      pr(112),
      pr(111),
      pr(113),
      pr(115),
      pr(116),
      pr(119),
    ],
  },
  {
    text: "Released as v0.8.0 on 8 October: main-release.yml tagged 1d5e578 after CI passed, and created the GitHub release. The release notes are the CHANGELOG.md entries since the last main release, plus the merged pull requests. It carries the rest of text operations (#106), the tracker and README prose (#105) and the release prep (#108).",
    links: [
      { href: `${LANG}/releases/tag/v0.8.0`, label: "v0.8.0" },
      RELEASE_PR,
      pr(105),
      pr(106),
      pr(108),
    ],
  },
  {
    text: 'Text operations in a program (C6, RFC-0013 §10), complete: length, contains, starts_with, ends_with, trim, to_upper, to_lower, replace and repeat; and the methods that return an option or a list, s[i] and s.slice(a, to = b) and s.find(t) (option), s.split(sep) and s.chars() (list), and s.parse_int() and s.parse_float() (option). split("") is MZ0915, and an empty separator at run time traps with MZ0991 (exit 101). Built-in methods with tests meet C6 (owner, 2026-10-08; RFC-0013 §20 Q20). examples/text.mz runs through mz run in CI against text.expected.',
    links: [pr(98), pr(106)],
  },
  {
    text: 'M1, a language that computes, is met: every Tier 1 row of the tracker (C1–C10) is ✅ on main, and the tracker says so in its milestones. Modules (P1) are 🟡 since v0.35.0, and the standard library (P2) and concurrency (P9) are ❌; generics and interfaces (P12) come after M1. A row is ✅ only when its "Done when" test is on main and green.',
    links: [M1_ISSUE, pr(92), pr(95), pr(97), pr(103)],
  },
  {
    text: "Records with methods (C8, RFC-0013 §11): in a program, a record with fields, fn methods that read self, an always contract checked at each construction, with and field assignment, built by field name and printed as point(x = 3.0, y = 4.0). Shipped in the third release with C7; examples/records.mz runs through mz run in CI against records.expected.",
    links: [pr(101), pr(102)],
  },
  {
    text: "Collections (C7, RFC-0013 §9): list(T), map(K, V) and set(K) in a program, with bracket literals, indexing that returns an option read with otherwise, in, for each over a list, the methods and the eight named folds. Maps and sets iterate in key order. examples/collections.mz runs through mz run in CI against collections.expected.",
    links: [pr(99)],
  },
  {
    text: "Programs that compute (RFC-0013, released to main on 8 October in #91). A program file kind with fn main and print; functions with typed parameters and returns, calls and recursion; let, var and assignment; int, float, bool and text expressions, the numeric methods and interpolation; when, else when, match (exhaustive, and usable as a value), for each over a range, while, break, continue and early return; enums, with columns; and errors as values: result(T, E), return error(e), a prefix try that propagates, and a match on a result. Integer overflow and division by zero stop the program (MZ0991, exit 101); a float never traps.",
    links: [pr(80), pr(83), pr(89), pr(87), pr(91)],
  },
  {
    text: "The language harness, the spine of the language: every built feature of a program registers an entry in compiler/src/harness.rs, and mz harness version, definition and entry print the definition as JSON (199 entries, 81 of them diagnostic codes, 54 MZ09xx and 27 shared, measured at v0.24.0; 49 codes pending). `not` sits at its own precedence level (#100). Enforced by tests: every code the compiler can emit has an entry or is on the pending list, every trigger still raises its code with a declared fix kind, every example still checks, and every program example still prints its stated output. Written by hand and not compared with the checker: each code's say text and each feature's teaching text. component and service are registered at kind level only. The plugin host and the generated skills are not built; tracker row H1 is 🟡.",
    links: [
      pr(88),
      pr(93),
      pr(100),
      {
        href: `${LANG}/blob/main/design/RFC-0012-harness.md`,
        label: "RFC-0012",
      },
    ],
  },
  {
    text: "mz run, which checks a program, lowers it to a Rust package with no dependencies, builds it with Cargo and runs it, exiting with the program's status; mz build writes the same package. CI runs every example program (hello, fib, numbers, control, errors, collections, records, text, fn_values and the three server components) and compares its output with a committed .expected file.",
    links: [pr(80)],
  },
  {
    text: "RFC-0013, the core language: one RFC for all of Tier 1 (C1–C10), with the amendments from the language survey. Tier 1 is designed in RFC-0013; the rows above are its built parts. The tracker split C8 into records and methods (M1) and P12, generics and interfaces, after M1 (#95).",
    links: [
      {
        href: `${LANG}/blob/main/design/RFC-0013-core-language.md`,
        label: "RFC-0013",
      },
      pr(76),
      pr(81),
      pr(95),
    ],
  },
  {
    text: "UI components: enums with data columns, records, list and option types, a view, and contracts that mz contract evaluates. Twelve primitives are written in Mzizi.",
  },
  {
    text: "One kind of backend program: a service with HTTP routes and handlers. mz contract runs it in process; mz build lowers it to a local Rust + axum package, which CI compiles, tests and serves.",
  },
  {
    text: "The toolchain: mz check (with --agent, NDJSON diagnostics), mz fix, mz contract, mz outline, mz ir and mz hash, mz build (a service or a program), mz run and mz harness. 742 tests in 32 suites in the compiler and the benchmark harness, measured at main (52cc7c0, v0.24.0) on Linux on 22 December 2026, and all passed. The benchmark runner's and probe's tests were not run, so the count is not comparable with the 771 this site gave for the whole workspace at v0.13.0. compiler/src is 35,315 lines.",
  },
  {
    text: "A performance suite against hand-written Rust (benchmarks/perf): four programs, each with a Rust reference built with and without overflow checks. CI checks only that all three print the same output; no timing is gated or committed, and no overflow check is removed yet.",
    links: [pr(85)],
  },
  {
    text: "Also in the 8 October releases: a survey of the top 10 languages as design input (nothing in it is implemented or measured), release notes generated from CHANGELOG.md, a pre-commit hook that asks for a changelog entry, and a CLAUDE.md. Tooling and docs, not the language.",
    links: [
      {
        href: `${LANG}/blob/main/design/LANGUAGE-SURVEY.md`,
        label: "design/LANGUAGE-SURVEY.md",
      },
      pr(82),
      pr(86),
      pr(77),
    ],
  },
  {
    text: "From the 7 October releases: blocks nest at most 64 deep (MZ0411, where deep nesting used to crash mz), robustness tests, no unsafe code in the compiler, and match in a view is MZ0410.",
    links: [pr(72), pr(79)],
  },
];

export const inProgress: Item[] = [
  {
    text: "M2, a working programming language (Tier 1 plus P1–P6 ✅ on main), has its own tracking issue, #110, opened on 9 October. M1 (#69) is met. M2 is not reached, so Mzizi is not yet called a working programming language.",
    links: [M2_ISSUE],
  },
  {
    text: "Still to build for M2: the standard library (P2, ❌), which the public suites wait on; the rest of modules (P1), which is components in modules, and mz fix and mz contract on a whole program; the rest of errors mapped back to .mz (P5); and Rust crate interop (P6). RFC-0014 is their design; on 25 December the owner decided 7 of its 19 questions.",
    links: [
      {
        href: `${LANG}/blob/main/design/RFC-0014-tier2.md`,
        label: "RFC-0014",
      },
    ],
  },
];

// Owner decisions of 2026-10-07, from #69's comments.
export const decisions: string[] = [
  "One RFC per tier. Tier 1 is RFC-0013; Tier 2 and Tier 3 get their own.",
  "mz run is to compile a program to Rust and run it: the lowered Rust is the source of truth.",
  "Methods on records now; generics later, after M1.",
  "Integer overflow checks stay in every build. The compiler removes a check only where it proves the operation cannot overflow, and each removal is visible in the lowered Rust and tested.",
  "A performance suite against hand-written Rust, with its results kept in a private benchmarks repository.",
  "Release notes come from the changelog, and every pull request carries a changelog entry.",
];
export const DECISIONS_HREF = `${LANG}/issues/69#issuecomment-6048068655`;
export const DECISIONS_FIRST_HREF = `${LANG}/issues/69#issuecomment-6041248170`;
