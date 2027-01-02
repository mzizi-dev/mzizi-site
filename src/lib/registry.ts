/**
 * The registry, read once at build time.
 *
 * ## Why build time and not the browser
 *
 * `/components`, `/architecture` and `/tokens` are pages a person reads. The
 * alternative — an island that fetches on mount — was tried in this ecosystem
 * and failed in the worst available way: in `mzizi-console` the bundle loaded,
 * the fetch returned 200, no exception was thrown, CI was green, and the page
 * painted nothing, because the island mounted against an element that was not
 * there. Nothing in that pipeline ever asked whether anything had *rendered*.
 *
 * Reading the API here means the answer is in the HTML. No JavaScript runs, no
 * island can miss its mount point, and a browser with scripting off sees all
 * 656 components. The cost is real and is stated rather than hidden:
 *
 *   1. The BUILD depends on `api.mzizi.dev`. If the API is down, the build
 *      fails — loudly, by design. There is deliberately no committed snapshot
 *      to fall back to, because a silent fallback to stale data is the failure
 *      this whole approach exists to avoid. A failed build keeps serving the
 *      last good `dist/`; it does not publish a half-empty page.
 *   2. Content is as fresh as the last build. Every page that renders this data
 *      therefore stamps the fetch time and links to the live endpoint, so a
 *      reader can always tell how old the number in front of them is. That is
 *      the honest version of a snapshot: dated, and next to its source.
 *
 * The API is the authority either way. This module never transforms a value it
 * displays — it groups, sorts and counts, and nothing else.
 */

/** The canonical origin. Never `mzizi.dev/api/v1`; that form is retired. */
export const API_ORIGIN = "https://api.mzizi.dev";

/**
 * The canonical public base, and the one every page PRINTS.
 *
 * It is the address of the data and of the shadcn path. The install command the
 * pages lead with is `mz add`, in `installCommand` below.
 */
export const CANONICAL_BASE = `${API_ORIGIN}/v1`;

/**
 * The base this build READS from: the canonical one, and only that.
 *
 * `api.mzizi.dev` is served by `mzizi-api` (formerly `mzizi-api-gateway`, a Rust (workers-rs) Worker over the
 * registry's files), which answers `/v1/*` directly. An earlier build also
 * tried `/api/v1` as a fallback while `mzizi-registry#335` was open; that
 * rewrite landed, the gateway took over the hostname on 2026-09-29, and a
 * second base only doubled the requests for every legitimate 404 (a component
 * with no Rust implementation answers 404 by design).
 */
const READ_BASES = [`${API_ORIGIN}/v1`];

/**
 * Where the build actually reads from.
 *
 * Almost always `API_ORIGIN`. `MZIZI_API_ORIGIN` exists so that someone can
 * point a build at a local mirror of the API during an outage — the endpoint
 * WAS down for several minutes while these pages were being written — without
 * anybody being tempted to commit a snapshot of the data into this repository
 * and quietly serve it forever. The override has to be typed out on the command
 * line, so it is never what CI or a production build does by accident.
 *
 * Displayed URLs always use `API_ORIGIN`: a page tells a reader where the data
 * lives, not which mirror this particular build happened to read.
 */
const ORIGIN_OVERRIDE: string | undefined = import.meta.env.MZIZI_API_ORIGIN;

/** The Mzizi CLI's installer, as every page prints it. */
export const MZ_ADD = "npx @nyuchi/mzizi-cli add";

/** The same install through the shadcn CLI, which writes the React build only. */
export function shadcnCommand(name: string): string {
  return `npx shadcn@latest add ${CANONICAL_BASE}/ui/${name}`;
}

/**
 * The install command every consumer is told to run. One definition, so the
 * front door has one spelling.
 *
 * `mz add` picks the build from the project: `.astro`, `.tsx` or a crate. It has
 * no installer for the two items that are a setup and not a component (the base
 * layer and the theme, checked with mz 0.19.1), so those keep the shadcn line.
 */
export function installCommand(
  item: Pick<RegistryItem, "name" | "type">,
): string {
  return item.type === "registry:base" || item.type === "registry:theme"
    ? shadcnCommand(item.name)
    : `${MZ_ADD} ${item.name}`;
}

/** One item in the registry. Eleven fields, exactly as `/v1/ui` serves them. */
export interface RegistryItem {
  name: string;
  type: string;
  title: string;
  description: string;
  categories: string[];
  dependencies: string[];
  registryDependencies: string[];
  /** DNA node this component lives in, derived from its directory. */
  node: number;
  nodeLabel: string;
  owner: string;
  collection: string;
}

interface RegistryResponse {
  name: string;
  homepage: string;
  items: RegistryItem[];
  meta: { total: number; count: number; registryTotal: number };
}

/** A node (N1–N8) or a rung (N9–N13) of the double helix. */
export interface HelixEntry {
  node_number: number;
  sub_label: string;
  title: string;
  type: "node" | "rung";
  strand: string | null;
  backbone: string | null;
  role: string;
  covenant: string;
  description: string;
  stakeholder: string;
  implementation_rules: string[];
  sort_order: number;
  component_count: number;
}

export interface Strand {
  name: string;
  title: string;
  backbone: string;
  covenant: string;
  description: string;
  sort_order: number;
}

export interface Architecture {
  nodes: HelixEntry[];
  rungs: HelixEntry[];
  strands: Strand[];
}

/** A colour family. Minerals and heritage carry the prose; experimental does not. */
export interface ColourFamily {
  name: string;
  hex: string;
  lightHex: string;
  darkHex: string;
  cssVar: string;
  containerLight?: string;
  containerDark?: string;
  onContainerLight?: string;
  onContainerDark?: string;
  uiLight?: string;
  uiDark?: string;
  origin?: string;
  symbolism?: string;
  usage?: string;
  heptagonIndex?: number;
}

export interface ThemedToken {
  name: string;
  light: string;
  dark: string;
  usage: string;
}

export interface TypeStep {
  name: string;
  sizePx: number;
  sizeRem: string;
  lineHeight: string;
  weight: number;
  font: "sans" | "serif" | "mono";
  usage: string;
}

export interface SpacingStep {
  name: string;
  px: number;
  rem: string;
  usage: string;
}

export interface Brand {
  version: string;
  lastUpdated: string;
  minerals: ColourFamily[];
  heritage: ColourFamily[];
  experimental: ColourFamily[];
  semanticColors: ThemedToken[];
  backgrounds: ThemedToken[];
  typography: {
    fonts: Record<
      "sans" | "serif" | "mono",
      { family: string; usage: string; reason: string }
    >;
    scale: TypeStep[];
  };
  spacing: SpacingStep[];
  radii: Record<string, string>;
  componentSpecs: {
    name: string;
    note?: string;
    heights: Record<string, number>;
    padding: string;
    variants: string[];
    borderRadius: number;
    minTouchTarget: number;
  }[];
  accessibility: {
    standard: string;
    contrastDescription: string;
    focusIndicator: string;
    minTouchTarget: number;
    defaultTouchTarget: number;
    /**
     * The spacing floor (registry 4.24.0, `BUNDU_FLOOR.spacing`). Optional: an API
     * pinned to an earlier registry commit does not serve them, and the page that
     * shows them says so rather than supplying a number of its own.
     */
    minInset?: number;
    minControlGap?: number;
    minLabelGap?: number;
    minItemGap?: number;
    minBodyLeading?: number;
    keyboardNavigation: string;
    screenReaders: string;
  };
}

/**
 * One fetch per endpoint per build, however many pages ask.
 *
 * Astro renders each page in the same process, so a module-level cache is all
 * the deduplication needed — without it, the pages plus `astro check` would
 * hit the API many times for data that cannot change mid-build.
 */
const inFlight = new Map<string, Promise<unknown>>();

/**
 * Four attempts, doubling from one second.
 *
 * Not optimism — measurement. While this site was being built the API returned
 * 404 on every endpoint for several minutes and then came back on its own. A
 * build that gives up on the first blip would make those windows into red CI
 * runs for no reason. Four attempts covers roughly fifteen seconds; anything
 * longer is a real outage and should be reported as one, not waited out.
 */
const ATTEMPTS = 4;

/**
 * At most this many requests in flight at once.
 *
 * The component pages read two documents per component (`/ui/<name>` and
 * `/rs/<name>`), over a thousand requests per build. Unbounded, that is a
 * burst the API would be right to rate-limit; eight at a time keeps the whole
 * set to well under a minute.
 */
const CONCURRENCY = 8;
let active = 0;
const queue: (() => void)[] = [];
async function slot<T>(work: () => Promise<T>): Promise<T> {
  if (active >= CONCURRENCY) await new Promise<void>((go) => queue.push(go));
  active++;
  try {
    return await work();
  } finally {
    active--;
    queue.shift()?.();
  }
}

const wait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

/**
 * Read `path` from the API. `absent` decides which non-OK answers are a real,
 * expected "there is nothing here" (returned as `null`) rather than a failure
 * to retry: `/rs/<name>` answers 404 for a component with no Rust sibling,
 * and that is data, not an outage.
 */
async function readJson<T>(path: string): Promise<T>;
async function readJson<T>(
  path: string,
  absent: (status: number, body: string) => boolean,
): Promise<T | null>;
async function readJson<T>(
  path: string,
  absent?: (status: number, body: string) => boolean,
): Promise<T | null> {
  const bases = ORIGIN_OVERRIDE ? [`${ORIGIN_OVERRIDE}/v1`] : READ_BASES;
  let pending = inFlight.get(path) as Promise<T | null> | undefined;
  if (!pending) {
    pending = (async () => {
      let last = "";
      let url = "";
      for (let attempt = 1; attempt <= ATTEMPTS; attempt++) {
        for (const base of bases) {
          url = `${base}${path}`;
          try {
            const response = await slot(() =>
              fetch(url, { headers: { accept: "application/json" } }),
            );
            if (response.ok) return (await response.json()) as T;
            const body = await response.text();
            if (absent?.(response.status, body)) return null;
            last = `${url} answered ${response.status} ${response.statusText}`;
          } catch (error) {
            last = `${url} threw ${error instanceof Error ? error.message : String(error)}`;
          }
        }
        if (attempt < ATTEMPTS) await wait(1000 * 2 ** (attempt - 1));
      }
      // Loud, with the URL and the last thing it said. A build that dies here
      // is working as intended: better a red build than a page that ships
      // empty. There is deliberately no cached copy to fall back to.
      throw new Error(
        `mzizi-site build: could not read ${path} after ${ATTEMPTS} attempts ` +
          `against ${bases.join(" and ")} — last: ${last}. These pages are ` +
          `rendered from the live API at build time, so the build cannot ` +
          `proceed without it. If the API is down, wait — do not add a ` +
          `snapshot. To build against a mirror, set MZIZI_API_ORIGIN.`,
      );
    })();
    inFlight.set(path, pending);
  }
  return pending;
}

/** Every component in the registry, `/v1/ui`. */
export async function getComponents(): Promise<{
  items: RegistryItem[];
  total: number;
}> {
  const data = await readJson<RegistryResponse>("/ui");
  const total = data.meta?.registryTotal ?? data.items.length;
  if (data.items.length !== total) {
    // A paginated response would silently ship a partial corpus. Refuse.
    throw new Error(
      `mzizi-site build: /ui returned ${data.items.length} items but reports ` +
        `${total} in the registry. Refusing to render a partial corpus.`,
    );
  }
  return { items: data.items, total };
}

/** The DNA double helix, `/v1/architecture`. */
export async function getArchitecture(): Promise<Architecture> {
  const { data } = await readJson<{ data: Architecture }>("/architecture");
  return data;
}

/** One file of a registry document, exactly as the API serves it. */
export interface RegistryFile {
  path: string;
  type: string;
  target?: string;
  content: string;
}

/** One component, `/v1/ui/<name>`: the React build, with its source. */
export interface ComponentDetail {
  name: string;
  type: string;
  title: string;
  description: string;
  author?: string;
  categories: string[];
  docs?: string;
  dependencies: string[];
  registryDependencies: string[];
  files: RegistryFile[];
}

/** One component's Rust implementation, `/v1/rs/<name>`: a Mzizi Roots component. */
export interface RustImplementation {
  name: string;
  type: string;
  /**
   * The registry's `target` for the source. Not read by any page: it served
   * `dioxus` until the registry dropped Dioxus (mzizi-registry#635) and may
   * change shape or go away, so it is optional and never rendered.
   */
  target?: unknown;
  description: string;
  /**
   * The crate the API says this source belongs to. It differs by node:
   * `mzizi-ui` for the N2 primitives, `mzizi-brand` for the N3 brand
   * components, and so on. Never assume one crate for all of them.
   */
  crate: { name: string; registry: string; git?: string };
  files: RegistryFile[];
}

/** Everything the site knows about one component. `rust` is null when there is no Rust sibling. */
export interface ComponentRecord {
  detail: ComponentDetail;
  rust: RustImplementation | null;
}

let allRecords: Promise<Map<string, ComponentRecord>> | undefined;

/**
 * Every component's full document and, where one exists, its Rust
 * implementation — read once per build, shared by every page that asks.
 *
 * There is no `/v1/rs` index to ask which components have a Rust sibling, so
 * the build asks `/v1/rs/<name>` for each one. The API answers 404 with
 * `"<name>" has no Rust implementation` for the rest, and only that answer is
 * read as "none": any other failure is retried and then fails the build, so an
 * outage cannot quietly turn every Roots component back into React-only.
 */
export function getComponentRecords(): Promise<Map<string, ComponentRecord>> {
  allRecords ??= (async () => {
    const { items } = await getComponents();
    const noRust = (status: number, body: string) =>
      status === 404 && body.includes("has no Rust implementation");
    const entries = await Promise.all(
      items.map(async (item) => {
        const path = encodeURIComponent(item.name);
        const [raw, rust] = await Promise.all([
          readJson<Partial<ComponentDetail>>(`/ui/${path}`),
          readJson<RustImplementation>(`/rs/${path}`, noRust),
        ]);
        // Not every item ships files: a `registry:base` item is a project
        // config, not a source file. Absent arrays are empty, never invented.
        const detail: ComponentDetail = {
          ...item,
          ...raw,
          categories: raw.categories ?? item.categories ?? [],
          dependencies: raw.dependencies ?? [],
          registryDependencies: raw.registryDependencies ?? [],
          files: raw.files ?? [],
        } as ComponentDetail;
        return [item.name, { detail, rust }] as const;
      }),
    );
    return new Map(entries);
  })();
  return allRecords;
}

/** One crate that `/v1/rs/<name>` names, and the components it holds. */
export interface RustCrate {
  name: string;
  registry: string;
  git?: string;
  components: string[];
}

/**
 * The distinct crates the Rust documents name, largest first. Read from the
 * API's `crate` field per component, never typed in: the set grows as Roots
 * batches land in new crates.
 */
export function rustCrates(records: Map<string, ComponentRecord>): RustCrate[] {
  const crates = new Map<string, RustCrate>();
  for (const [name, record] of records) {
    if (!record.rust) continue;
    const { crate } = record.rust;
    const entry = crates.get(crate.name) ?? { ...crate, components: [] };
    entry.components.push(name);
    crates.set(crate.name, entry);
  }
  return [...crates.values()].sort(
    (a, b) =>
      b.components.length - a.components.length || a.name.localeCompare(b.name),
  );
}

/**
 * `https://api.mzizi.dev/v1/ui/input` → `input`. A registry dependency is an
 * absolute URL (a bare name would resolve against shadcn's own registry and
 * install a different component), so the name is read back out of it.
 */
export function dependencyName(url: string): string | null {
  const match = /\/v1\/ui\/([^/?#]+)$/.exec(url);
  return match ? decodeURIComponent(match[1]) : null;
}

/** An agent skill as `/v1/skills` lists it. */
export interface SkillSummary {
  name: string;
  description: string;
  source: string;
}

/** One skill with its body, `/v1/skills/<name>`. */
export interface Skill extends SkillSummary {
  body_mdx: string;
}

/** Every skill, `/v1/skills`, and the bundle version the API serves. */
export async function getSkills(): Promise<{
  skills: SkillSummary[];
  version: string;
}> {
  const { data, meta } = await readJson<{
    data: SkillSummary[];
    meta: { count: number; version: string };
  }>("/skills");
  if (data.length !== meta.count) {
    throw new Error(
      `mzizi-site build: /skills returned ${data.length} skills but reports ${meta.count}.`,
    );
  }
  return { skills: data, version: meta.version };
}

/** One skill, `/v1/skills/<name>`. */
export async function getSkill(name: string): Promise<Skill> {
  const { data } = await readJson<{ data: Skill }>(
    `/skills/${encodeURIComponent(name)}`,
  );
  return data;
}

/** `/v1/stats`: usage telemetry (zeros on this API) and the per-node counts from the files. */
export interface Stats {
  period_days: number;
  total_api_calls: number;
  total_mcp_calls: number;
  total_errors: number;
  layers: Record<string, number>;
}

export async function getStats(): Promise<Stats> {
  return readJson<Stats>("/stats");
}

/**
 * Whether a package exists on a public registry, asked at build time.
 *
 * Used for claims like "this crate is on crates.io at 0.1.0", which change
 * without an edit here. Asking at build time makes it a dated fact
 * rather than a sentence someone has to remember to delete. Unlike the
 * registry API, these hosts are not this site's data source, so a failure to
 * reach them never fails the build: it reports `unknown`, and the page says so.
 */
export type PackageStatus =
  | { state: "published"; version: string }
  | { state: "absent" }
  | { state: "unknown" };

const packageChecks = new Map<string, Promise<PackageStatus>>();

async function checkPackage(
  url: string,
  version: (body: unknown) => string | undefined,
) {
  let pending = packageChecks.get(url);
  if (!pending) {
    pending = (async (): Promise<PackageStatus> => {
      try {
        const response = await fetch(url, {
          headers: {
            accept: "application/json",
            // crates.io refuses requests without an identifying User-Agent.
            "user-agent":
              "mzizi-site build (https://github.com/mzizi-dev/mzizi-site)",
          },
        });
        if (response.status === 404) return { state: "absent" };
        if (!response.ok) return { state: "unknown" };
        const v = version(await response.json());
        return v ? { state: "published", version: v } : { state: "unknown" };
      } catch {
        return { state: "unknown" };
      }
    })();
    packageChecks.set(url, pending);
  }
  return pending;
}

/** A crate on crates.io. */
export function crateStatus(name: string): Promise<PackageStatus> {
  return checkPackage(
    `https://crates.io/api/v1/crates/${encodeURIComponent(name)}`,
    (body) => (body as { crate?: { max_version?: string } }).crate?.max_version,
  );
}

/** Each Rust crate with its crates.io state, asked at build time. */
export function rustCrateStates(
  crates: RustCrate[],
): Promise<(RustCrate & { status: PackageStatus })[]> {
  return Promise.all(
    crates.map(async (crate) => ({
      ...crate,
      status: await crateStatus(crate.name),
    })),
  );
}

/** An npm package's `latest` dist-tag. */
export function npmStatus(name: string): Promise<PackageStatus> {
  return checkPackage(
    `https://registry.npmjs.org/${name.replace(/\//g, "%2f")}/latest`,
    (body) => (body as { version?: string }).version,
  );
}

/** The brand system, `/v1/brand`. */
export async function getBrand(): Promise<Brand> {
  return readJson<Brand>("/brand");
}

/** The size roles `/tokens` shows, in display order: `[token, label]`. */
export const SIZE_ROLES: readonly (readonly [string, string])[] = [
  ["target-floor", "Touch floor"],
  ["size-touch", "Touch target"],
  ["size-control", "Control"],
  ["size-control-sm", "Control, small"],
  ["size-control-lg", "Control, large"],
  ["size-control-icon", "Icon button"],
  ["size-field", "Input"],
  ["fs-h1", "Heading 1"],
  ["fs-h2", "Heading 2"],
  ["fs-body", "Body text"],
  ["fs-small", "Small text"],
  ["fs-caption", "Caption"],
];

/** One screen class and the media query the registry gates it behind (`null` = the phone defaults). */
export interface SizeLayer {
  id: "phone" | "tablet" | "desktop";
  label: string;
  query: string | null;
  /** Effective px per token on this layer, the lower layers cascaded in. */
  px: Record<string, number>;
}

/**
 * The registry's sizes by screen class, parsed from the CSS it serves as
 * `mzizi-tokens-globals` (`/v1/ui/mzizi-tokens-globals`), the same file a
 * consumer installs. The density layer is a pair of media blocks on `:root`;
 * the `data-mzizi-sizes="legacy"` alias is skipped. `layers` has only the phone
 * layer until the registry serves density, so the page shows nothing newer than
 * the API, and never a number typed here.
 */
export async function getSizeLayers(): Promise<SizeLayer[]> {
  // Already fetched for every component page, so this is no extra request.
  const records = await getComponentRecords();
  const css = records
    .get("mzizi-tokens-globals")
    ?.detail.files.find((f) =>
      f.path.endsWith("mzizi-tokens-globals.css"),
    )?.content;
  if (!css)
    throw new Error("/v1/ui/mzizi-tokens-globals served no globals.css");
  return parseSizeLayers(css);
}

/** One glyph of Mzizi's icon set: its name and its single stroke path, on a 24px grid. */
export interface Glyph {
  name: string;
  path: string;
}

/** Mzizi's icon set, read from the one file that draws it (`/v1/ui/site-icons`). */
export async function getIcons(): Promise<Glyph[]> {
  const records = await getComponentRecords();
  const source = records
    .get("site-icons")
    ?.detail.files.find((f) => f.path.endsWith("site-icons.ts"))?.content;
  if (!source) throw new Error("/v1/ui/site-icons served no site-icons.ts");
  return parseIcons(source);
}

/**
 * Every `name: "path"` in the `ICON_PATHS` object, in the file's order. A path
 * holds only SVG path characters, so anything else in the object is an error
 * and not a glyph quietly left out.
 */
export function parseIcons(source: string): Glyph[] {
  const body = source.match(
    /export const ICON_PATHS = \{([\s\S]*?)\n\} as const/,
  )?.[1];
  if (!body) throw new Error("site-icons.ts declares no ICON_PATHS");
  const entry =
    /\s*(?:"([a-z0-9-]+)"|([a-z0-9]+)):\s*"([MmLlHhVvCcSsQqTtAaZz0-9\s.,-]+)",?/y;
  const code = body.replace(/^\s*\/\/.*$/gm, "").trimEnd();
  const glyphs: Glyph[] = [];
  while (entry.lastIndex < code.length) {
    const at = entry.lastIndex;
    const m = entry.exec(code);
    if (!m)
      throw new Error(
        `site-icons.ts: cannot read a glyph at “${code.slice(at, at + 40).trim()}”`,
      );
    glyphs.push({ name: m[1] ?? m[2], path: m[3] });
  }
  return glyphs;
}

const toPx = (value: string, unit: string) =>
  Math.round(parseFloat(value) * (unit === "rem" ? 16 : 1) * 100) / 100;

const MEDIA_ROOT = /@media\s+([^{]+?)\s*\{\s*:root\s*\{([^}]*)\}\s*\}/g;
const LEGACY_ROOT = /:root\[data-mzizi-sizes="legacy"\]\s*\{[^}]*\}/g;

export function parseSizeLayers(css: string): SizeLayer[] {
  const wanted = new Set(SIZE_ROLES.map(([token]) => token));
  const declarations = (block: string) => {
    const found: Record<string, number> = {};
    for (const m of block.matchAll(
      /^\s*--([a-z0-9-]+):\s*([\d.]+)(rem|px)\b/gm,
    )) {
      if (wanted.has(m[1])) found[m[1]] ??= toPx(m[2], m[3]);
    }
    return found;
  };
  // The phone layer is the base declarations: the density media blocks and the
  // legacy alias are not part of it, wherever they sit in the file.
  const phone = declarations(
    css.replace(MEDIA_ROOT, "").replace(LEGACY_ROOT, ""),
  );
  // A role the API does not serve yet (--target-floor before the density layer) is absent, not guessed.
  if (!("size-touch" in phone))
    throw new Error("globals.css declares no --size-touch");
  const layers: SizeLayer[] = [
    { id: "phone", label: "Phone", query: null, px: phone },
  ];
  const blocks = [...css.matchAll(MEDIA_ROOT)];
  const tablet = blocks.find(
    (m) => !/pointer/.test(m[1]) && /min-width:\s*48rem/.test(m[1]),
  );
  const desktop = blocks.find(
    (m) => /pointer:\s*fine/.test(m[1]) && /hover:\s*hover/.test(m[1]),
  );
  if (tablet) {
    layers.push({
      id: "tablet",
      label: "Tablet",
      query: tablet[1],
      px: { ...phone, ...declarations(tablet[2]) },
    });
  }
  if (desktop) {
    const below = layers[layers.length - 1].px;
    layers.push({
      id: "desktop",
      label: "Desktop",
      query: desktop[1],
      px: { ...below, ...declarations(desktop[2]) },
    });
  }
  // Fail the build, not the page: a fine-pointer block the regexes cannot read would
  // otherwise quietly drop the whole sizes table.
  if (/pointer:\s*fine/.test(css) && !desktop) {
    throw new Error(
      "globals.css has a fine-pointer block parseSizeLayers cannot read",
    );
  }
  return layers;
}

/**
 * The moment this build read the API, to the minute, in UTC.
 *
 * Rendered on every page that shows fetched data. A snapshot that says when it
 * was taken is a fact; one that does not is a claim.
 */
export const builtAt = new Date().toISOString().replace(/:\d\d\.\d+Z$/, "Z");

/** Group components by their DNA node, in node order. */
export function byNode(
  items: RegistryItem[],
): { node: number; nodeLabel: string; items: RegistryItem[] }[] {
  const groups = new Map<
    number,
    { node: number; nodeLabel: string; items: RegistryItem[] }
  >();
  for (const item of items) {
    let group = groups.get(item.node);
    if (!group) {
      group = { node: item.node, nodeLabel: item.nodeLabel, items: [] };
      groups.set(item.node, group);
    }
    group.items.push(item);
  }
  for (const group of groups.values()) {
    group.items.sort((a, b) => a.name.localeCompare(b.name));
  }
  return [...groups.values()].sort((a, b) => a.node - b.node);
}

/** `registry:ui` → `ui`. The prefix is the same on every item and carries nothing. */
export function shortType(type: string): string {
  return type.replace(/^registry:/, "");
}

/**
 * Black or white, whichever is readable on `hex`.
 *
 * A swatch has to print its own hex code on itself, and the palette runs from
 * `#00B0FF` to `#0E0D0C`, so one fixed ink colour is illegible on half of it.
 * This is WCAG 2.x relative luminance — derived from the value being shown,
 * never a per-swatch colour someone chose by eye. Nothing here invents a
 * colour; it only picks which end of the existing contrast pair to use.
 */
export function readableInk(hex: string): "black" | "white" {
  const value = hex.replace("#", "");
  const full =
    value.length === 3
      ? value
          .split("")
          .map((c) => c + c)
          .join("")
      : value;
  const channel = (offset: number) => {
    const srgb = parseInt(full.slice(offset, offset + 2), 16) / 255;
    return srgb <= 0.04045 ? srgb / 12.92 : ((srgb + 0.055) / 1.055) ** 2.4;
  };
  const luminance =
    0.2126 * channel(0) + 0.7152 * channel(2) + 0.0722 * channel(4);
  // The two ends of the contrast pair, as CSS keywords: the site types no hex.
  return luminance > 0.179 ? "black" : "white";
}
