import { describe, expect, it } from "vite-plus/test";
import { parseIcons, parseSizeLayers } from "./registry";

const BASE = `:root {
  --size-touch: 2.75rem;
  --target-floor: 2.75rem;
  --fs-body: 1.0625rem;
}`;
const TABLET = `@media (min-width: 48rem) {\n  :root {\n    --fs-body: 1rem;\n  }\n}`;
const DESKTOP = `@media (min-width: 64rem) and (pointer: fine) and (hover: hover) {
  :root {
    --target-floor: 1.5rem;
    --size-touch: 2.25rem;
    --fs-body: 15px;
  }
}`;
const LEGACY = `:root[data-mzizi-sizes="legacy"] {\n  --size-touch: 3.5rem;\n}`;

describe("parseSizeLayers", () => {
  it("cascades phone, tablet and desktop, reading rem and px", () => {
    const [phone, tablet, desktop] = parseSizeLayers(
      [BASE, TABLET, DESKTOP].join("\n"),
    );
    expect(phone.px).toMatchObject({ "size-touch": 44, "fs-body": 17 });
    expect(tablet.px).toMatchObject({ "size-touch": 44, "fs-body": 16 });
    expect(desktop.px).toMatchObject({
      "size-touch": 36,
      "target-floor": 24,
      "fs-body": 15,
    });
  });

  it("is phone-only until the registry serves density", () => {
    expect(parseSizeLayers(BASE)).toHaveLength(1);
  });

  it("takes the phone layer from the base block, wherever density and legacy sit", () => {
    const [phone] = parseSizeLayers([LEGACY, DESKTOP, BASE].join("\n"));
    expect(phone.px).toMatchObject({ "size-touch": 44, "target-floor": 44 });
  });

  it("throws on a fine-pointer block it cannot read, rather than dropping the table", () => {
    const odd =
      "@media (min-width: 64rem) and (pointer: fine) and (hover: hover) { :root { --size-touch: 2rem; } body { margin: 0; } }";
    expect(() => parseSizeLayers([BASE, odd].join("\n"))).toThrow();
  });

  it("throws when there is no touch size to show", () => {
    expect(() => parseSizeLayers(":root { --fs-body: 1rem; }")).toThrow();
  });
});

describe("parseIcons", () => {
  const file = (body: string) =>
    `export const ICON_PATHS = {\n${body}\n} as const;\n`;

  it("reads bare and quoted names, wrapped paths and comments", () => {
    expect(
      parseIcons(
        file(
          '  check: "M5 13l4 4L19 7",\n  // The shell.\n  "arrow-right":\n    "M17 8l4 4",',
        ),
      ),
    ).toEqual([
      { name: "check", path: "M5 13l4 4L19 7" },
      { name: "arrow-right", path: "M17 8l4 4" },
    ]);
  });

  it("fails on what is not a path, rather than leave a glyph out", () => {
    expect(() => parseIcons(file('  check: "<b>",'))).toThrow(/cannot read/);
    expect(() => parseIcons("export const OTHER = {}")).toThrow(/ICON_PATHS/);
  });
});
