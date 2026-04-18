// @ts-nocheck
import StyleDictionary from "style-dictionary";
import { writeFileSync, mkdirSync } from "fs";

/*
 * Token pipeline for Penpot export
 *
 * Mirrors Penpot $themes config:
 *   Light = root + color-light + color-semantic
 *   Dark  = root + color-dark  + color-semantic
 *
 * Outputs:
 *   src/lib/styles/tokens/css/base.css   → :root { spacing, fontSize, radius, fontFamily, weights, sizing, shadows, motion }
 *   src/lib/styles/tokens/css/dark.css   → [data-theme="dark"]  { primitives + resolved semantics }
 *   src/lib/styles/tokens/css/light.css  → [data-theme="light"] { primitives + resolved semantics }
 *   src/lib/styles/tokens.css            → all three combined, import this one file
 *   src/lib/styles/tokens/js/dark.js     → ES module export
 *   src/lib/styles/tokens/js/light.js    → ES module export
 */

// ── Transforms ──

StyleDictionary.registerTransform({
  name: "fontSize/pxToRem",
  type: "value",
  filter: (token) => token.$type === "fontSizes",
  transform: (token) => `${parseFloat(token.$value) / 16}rem`,
});

StyleDictionary.registerTransform({
  name: "dimension/px",
  type: "value",
  filter: (token) =>
    ["spacing", "borderRadius", "borderWidth", "sizing"].includes(token.$type),
  transform: (token) => `${token.$value}px`,
});

StyleDictionary.registerTransform({
  name: "fontFamily/css",
  type: "value",
  filter: (token) => token.$type === "fontFamilies",
  transform: (token) => {
    const families = Array.isArray(token.$value)
      ? token.$value
      : [token.$value];
    return families.map((f) => (f.includes(" ") ? `'${f}'` : f)).join(", ");
  },
});

StyleDictionary.registerTransform({
  name: "fontWeight/number",
  type: "value",
  filter: (token) => token.$type === "fontWeights",
  transform: (token) => token.$value,
});

StyleDictionary.registerTransform({
  name: "lineHeight/unitless",
  type: "value",
  filter: (token) => token.$type === "lineHeights",
  transform: (token) => token.$value,
});

StyleDictionary.registerTransform({
  name: "letterSpacing/css",
  type: "value",
  filter: (token) => token.$type === "letterSpacing",
  transform: (token) => token.$value,
});

StyleDictionary.registerTransform({
  name: "duration/css",
  type: "value",
  filter: (token) => token.$type === "duration",
  transform: (token) => token.$value,
});

StyleDictionary.registerTransform({
  name: "cubicBezier/css",
  type: "value",
  filter: (token) => token.$type === "cubicBezier",
  transform: (token) => token.$value,
});

StyleDictionary.registerTransform({
  name: "boxShadow/css",
  type: "value",
  filter: (token) => token.$type === "boxShadow",
  transform: (token) => token.$value,
});

// ── Formats ──

StyleDictionary.registerFormat({
  name: "css/variables-sorted",
  format: (args) => {
    args.dictionary.allTokens.sort((a, b) => a.name.localeCompare(b.name));
    return StyleDictionary.hooks.formats["css/variables"](args);
  },
});

StyleDictionary.registerFormat({
  name: "css/themed",
  format: ({ dictionary, options }) => {
    const selector = options.selector || ":root";
    const vars = dictionary.allTokens
      .sort((a, b) => a.name.localeCompare(b.name))
      .map((t) => `  --${t.name}: ${t.$value};`)
      .join("\n");

    const header = `/**\n * Do not edit directly, this file was auto-generated.\n */\n\n`;
    return `${header}${selector} {\n${vars}\n}\n`;
  },
});

// ── Shared transform groups ──

const baseTransforms = [
  "name/kebab",
  "fontSize/pxToRem",
  "dimension/px",
  "fontFamily/css",
  "fontWeight/number",
  "lineHeight/unitless",
  "letterSpacing/css",
  "duration/css",
  "cubicBezier/css",
  "boxShadow/css",
];

const themeTransforms = ["name/kebab"];

// ── Build: base (theme-independent) ──

const base = new StyleDictionary({
  source: ["tokens/root.json"],
  platforms: {
    css: {
      transforms: baseTransforms,
      buildPath: "src/lib/styles/tokens/css/",
      files: [
        {
          destination: "base.css",
          format: "css/variables-sorted",
          options: { outputReferences: true },
        },
      ],
    },
  },
});

// ── Build: dark theme ──

const dark = new StyleDictionary({
  source: ["tokens/color-dark.json", "tokens/color-semantic.json"],
  platforms: {
    css: {
      transforms: themeTransforms,
      buildPath: "src/lib/styles/tokens/css/",
      files: [
        {
          destination: "dark.css",
          format: "css/themed",
          options: { selector: '[data-theme="dark"]' },
        },
      ],
    },
    js: {
      transforms: ["name/camel"],
      buildPath: "src/lib/styles/tokens/js/",
      files: [
        {
          destination: "dark.js",
          format: "javascript/es6",
        },
      ],
    },
  },
});

// ── Build: light theme ──

const light = new StyleDictionary({
  source: ["tokens/color-light.json", "tokens/color-semantic.json"],
  platforms: {
    css: {
      transforms: themeTransforms,
      buildPath: "src/lib/styles/tokens/css/",
      files: [
        {
          destination: "light.css",
          format: "css/themed",
          options: { selector: '[data-theme="light"]' },
        },
      ],
    },
    js: {
      transforms: ["name/camel"],
      buildPath: "src/lib/styles/tokens/js/",
      files: [
        {
          destination: "light.js",
          format: "javascript/es6",
        },
      ],
    },
  },
});

// ── Run ──

console.log("Building base tokens…");
await base.buildAllPlatforms();

console.log("Building dark theme…");
await dark.buildAllPlatforms();

console.log("Building light theme…");
await light.buildAllPlatforms();

// Write combined import file
mkdirSync("src/lib/styles/tokens/css", { recursive: true });
mkdirSync("src/lib/styles/tokens/js", { recursive: true });
writeFileSync(
  "src/lib/styles/tokens.css",
  `@import './tokens/css/base.css';\n@import './tokens/css/dark.css';\n@import './tokens/css/light.css';\n`,
);

console.log("\n✓ Done → src/lib/styles/tokens.css (import this one file)");
console.log(
  "       → src/lib/styles/tokens/js/dark.js, src/lib/styles/tokens/js/light.js",
);
