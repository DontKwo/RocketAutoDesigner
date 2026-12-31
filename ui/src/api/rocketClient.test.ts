import { describe, expect, it } from "vitest";
import { computeEllipticalOrbitMetrics, createDefaultVehicleConfiguration, createPresetVehicleConfiguration } from "../config/presets";

describe("vehicle presets and orbital helpers", () => {
  it("constructs default Saturn V configuration with 3 stages", () => {
    const cfg = createDefaultVehicleConfiguration();
    expect(cfg.stage_count).toBe(3);
    expect(cfg.stages.length).toBe(3);
    expect(cfg.payload_mass_kg).toBeGreaterThan(100_000);
  });

  it("constructs distinct launch vehicle presets", () => {
    for (const id of ["falcon_9", "electron", "sls_block_1", "vulcan_vc6l", "new_glenn", "starship"]) {
      const cfg = createPresetVehicleConfiguration(id);
      expect(cfg.stages.length).toBeGreaterThanOrEqual(2);
    }
  });

  it("computes positive GTO orbital metrics", () => {
    const vc6l = createPresetVehicleConfiguration("vulcan_vc6l_gto");
    const metrics = computeEllipticalOrbitMetrics(vc6l.orbit);
    expect(metrics.eccentricity).toBeGreaterThan(0.5);
    expect(metrics.nominalTotalDvMs).toBeGreaterThan(11_000);
  });
});
