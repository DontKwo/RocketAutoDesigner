/// <reference types="vite/client" />

declare const __APP_VERSION__: string;

interface ImportMetaEnv {
  readonly VITE_WASM_DEMO?: string;
}

interface ImportMeta {
  readonly env: ImportMetaEnv;
}

declare module "@rocket-wasm/rocket_wasm.js" {
  export default function initWasm(moduleOrPath?: RequestInfo | URL): Promise<unknown>;
  export function dispatch_api(cmd: string, bodyJson: string): string;
}
