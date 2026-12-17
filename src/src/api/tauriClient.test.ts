import { describe, expect, it } from "vitest";
import { onBackendDegraded, validateHeritageModels } from "./tauriClient";

describe("tauriClient fallback notification", () => {
  it("notifies registered listener once when validateHeritageModels degrades in node env", async () => {
    const calls: string[] = [];
    const unsubscribe = onBackendDegraded((cmd) => calls.push(cmd));
    try {
      const res = await validateHeritageModels();
      expect(res).toBeNull();
      expect(calls).toEqual(["validate_heritage_models"]);
    } finally {
      unsubscribe();
    }
  });

  it("handles 400 and 404 HTTP API error responses with degraded fallback", async () => {
    const originalWindow = globalThis.window;
    const originalFetch = globalThis.fetch;
    const calls: string[] = [];
    const unsubscribe = onBackendDegraded((cmd) => calls.push(cmd));
    Object.defineProperty(globalThis, "window", {
      value: { location: { protocol: "http:" } },
      configurable: true,
    });
    try {
      for (const status of [400, 404, 500]) {
        globalThis.fetch = async () =>
          new Response(JSON.stringify({ __api_error: "simulated" }), {
            status,
            headers: { "Content-Type": "application/json" },
          });
        const res = await validateHeritageModels();
        expect(res).toBeNull();
      }
      expect(calls).toEqual([
        "validate_heritage_models",
        "validate_heritage_models",
        "validate_heritage_models",
      ]);
    } finally {
      unsubscribe();
      Object.defineProperty(globalThis, "window", { value: originalWindow, configurable: true });
      globalThis.fetch = originalFetch;
    }
  });
});
