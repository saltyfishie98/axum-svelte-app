// @ts-nocheck
import StyleDictionary from "style-dictionary";

/*
 * Token pipeline for Penpot export
 *
 * Mirrors Penpot $themes config:
 *   Light = root + color-light + color-semantic
 *   Dark  = root + color-dark  + color-semantic
 *
 * Outputs:
 *   src/lib/stylesbase.css         → :root { spacing, fontSize, radius, fontFamily }
 *   src/lib/stylesdark.css         → [data-theme="dark"]  { primitives + resolved semantics }
 *   src/lib/styleslight.css        → [data-theme="light"] { primitives + resolved semantics }
 *   src/lib/stylestokens.css       → all three combined, import this one file
 *   src/lib/stylesdark.js           → ES module export
 *   src/lib/styleslight.js          → ES module export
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
  filter: (token) => ["spacing", "borderRadius"].includes(token.$type),
  transform: (token) => `${token.$value}px`,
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

// ── Build: base (theme-independent) ──

const base = new StyleDictionary({
  source: ["tokens/root.json"],
  platforms: {
    css: {
      transforms: ["name/kebab", "fontSize/pxToRem", "dimension/px"],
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
      transforms: ["name/kebab"],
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
      transforms: ["name/kebab"],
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
import { writeFileSync, mkdirSync } from "fs";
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
