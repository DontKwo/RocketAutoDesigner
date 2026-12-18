import { execFileSync } from "node:child_process";
import { copyFileSync, readFileSync, utimesSync } from "node:fs";
import { build } from "esbuild";

const cargoToml = readFileSync(new URL("../../src-tauri/Cargo.toml", import.meta.url), "utf8");
const cargoVersion = cargoToml.match(/^version\s*=\s*"([^"]+)"/m)?.[1] ?? "0.0.0";
const appVersion = process.env.ROCKETSIZER_VERSION || cargoVersion;

const stripEmbeddedCatalogPlugin = {
  name: "strip-embedded-catalog",
  setup(buildApi) {
    buildApi.onLoad({ filter: /core[\\/]data[\\/](vehicles|engines)\.json$/ }, () => ({
      contents: "[]",
      loader: "json",
    }));
  },
};

await build({
  entryPoints: ["src/main.tsx"],
  bundle: true,
  minify: true,
  format: "iife",
  target: "es2022",
  plugins: [stripEmbeddedCatalogPlugin],
  define: {
    "import.meta.env.VITE_WASM_DEMO": '"false"',
    "process.env.NODE_ENV": '"production"',
    "__APP_VERSION__": JSON.stringify(appVersion),
  },
  outfile: "dist/app.js",
});
execFileSync(
  process.execPath,
  ["node_modules/tailwindcss/lib/cli.js", "-i", "src/theme.css", "-o", "dist/app.css", "--minify"],
  { stdio: "inherit" },
);
copyFileSync("manifest.json", "dist/manifest.json");
const now = new Date();
utimesSync("dist/index.html", now, now);
utimesSync("dist/manifest.json", now, now);
