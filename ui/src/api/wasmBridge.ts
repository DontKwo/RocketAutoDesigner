interface WorkerReply {
  id: number;
  ok: boolean;
  json?: string;
  error?: string;
}

interface PendingCall {
  resolve: (json: string) => void;
  reject: (err: Error) => void;
}

let worker: Worker | null = null;
let nextId = 1;
const pending = new Map<number, PendingCall>();

function getWorker(): Worker {
  if (!worker) {
    worker = new Worker(new URL("./wasmWorker.ts", import.meta.url), { type: "module" });
    worker.onmessage = (event: MessageEvent<WorkerReply>): void => {
      const call = pending.get(event.data.id);
      if (!call) return;
      pending.delete(event.data.id);
      if (event.data.ok && event.data.json !== undefined) {
        call.resolve(event.data.json);
      } else {
        call.reject(new Error(event.data.error ?? "WASM core error"));
      }
    };
    worker.onerror = (): void => {
      for (const call of pending.values()) {
        call.reject(new Error("WASM worker failed"));
      }
      pending.clear();
    };
  }
  return worker;
}

export async function callWasmBackend<T>(cmd: string, args: Record<string, unknown>): Promise<T> {
  const id = nextId++;
  const json = await new Promise<string>((resolve, reject) => {
    pending.set(id, { resolve, reject });
    getWorker().postMessage({ id, cmd, body: JSON.stringify(args) });
  });
  return JSON.parse(json) as T;
}
