import initWasm, { dispatch_api } from "@rocket-wasm/rocket_wasm.js";

interface WorkerRequest {
  id: number;
  cmd: string;
  body: string;
}

let wasmReady: Promise<void> | null = null;

function ensureWasm(): Promise<void> {
  if (!wasmReady) {
    wasmReady = initWasm().then(() => undefined);
  }
  return wasmReady ?? initWasm().then(() => undefined);
}

self.onmessage = async (event: MessageEvent<WorkerRequest>): Promise<void> => {
  const { id, cmd, body } = event.data;
  try {
    await ensureWasm();
    const json = dispatch_api(cmd, body);
    self.postMessage({ id, ok: true, json });
  } catch (err) {
    const message = err instanceof Error ? err.message : String(err);
    self.postMessage({ id, ok: false, error: message });
  }
};
