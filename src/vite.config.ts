import { readFileSync } from "node:fs";
import { defineConfig, type Plugin } from "vite";
import react from "@vitejs/plugin-react";

const cargoToml = readFileSync(new URL("../src-tauri/Cargo.toml", import.meta.url), "utf8");
const cargoVersion = cargoToml.match(/^version\s*=\s*"([^"]+)"/m)?.[1] ?? "0.0.0";
const appVersion = process.env.ROCKETSIZER_VERSION || cargoVersion;

const EMPTY_CATALOG_ID = "\0empty-catalog.js";

const stripWasmCatalogFallback: Plugin = {
  name: "strip-wasm-catalog-fallback",
  enforce: "pre",
  resolveId(source: string): string | null {
    if (process.env.VITE_WASM_DEMO === "true" && /core[\\/]data[\\/](vehicles|engines)\.json$/.test(source)) {
      return EMPTY_CATALOG_ID;
    }
    return null;
  },
  load(id: string): string | null {
    if (id === EMPTY_CATALOG_ID) {
      return "export default [];";
    }
    return null;
  },
};

export default defineConfig({
  base: process.env.VITE_BASE_PATH || "/",
  plugins: [react(), stripWasmCatalogFallback],
  define: {
    __APP_VERSION__: JSON.stringify(appVersion),
  },
  server: {
    port: 5173,
    strictPort: true,
    proxy: {
      "/api": {
        target: "http://127.0.0.1:1420", // noqa: 26
        changeOrigin: true,
        configure: (proxy): void => {
          proxy.on("proxyReq", (proxyReq): void => {
            proxyReq.setHeader("origin", "http://127.0.0.1:1420"); // noqa: 26
          });
        },
      },
    },
  },
  build: {
    outDir: process.env.VITE_OUT_DIR || "dist-pages",
  },
  worker: {
    format: "es",
    rollupOptions: {
      external: process.env.VITE_WASM_DEMO === "true" ? [] : [/rocket_sizer_wasm/],
    },
  },
});
