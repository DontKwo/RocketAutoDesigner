import { describe, expect, it } from "vitest";
import {
  adjustInflationUsd,
  convertFromSi,
  convertToSi,
  unitLabel,
  type UnitQuantity,
  type UnitSystem,
} from "./units";

const QUANTITIES: UnitQuantity[] = [
  "mass",
  "length",
  "small_length",
  "altitude",
  "velocity",
  "force",
  "pressure",
  "volume",
  "mass_flow",
  "isp",
  "cost",
  "cost_per_mass",
];

const SYSTEMS: UnitSystem[] = ["metric", "imperial"];

describe("units and inflation utilities", () => {
  it("returns exact value when inflation years match", () => {
    for (const amount of [0, 1, 1e9]) {
      for (const year of [2010, 2026]) {
        expect(adjustInflationUsd(amount, year, year)).toBe(amount);
      }
    }
  });

  it("round-trips inflation adjustments accurately", () => {
    const roundTripped = adjustInflationUsd(adjustInflationUsd(100, 2010, 2026), 2026, 2010);
    expect(Math.abs(roundTripped - 100) / 100).toBeLessThan(1e-9);
    expect(adjustInflationUsd(100, 2010, 2026)).toBeGreaterThan(100);
  });

  it("converts mass from SI to imperial within expected tolerance", () => {
    expect(Math.abs(convertFromSi(1000, "mass", "imperial") - 2204.62)).toBeLessThan(0.01);
  });

  it("preserves zero and provides non-empty labels across all quantities", () => {
    for (const qty of QUANTITIES) {
      for (const sys of SYSTEMS) {
        expect(convertFromSi(0, qty, sys)).toBe(0);
        expect(unitLabel(qty, sys).trim().length).toBeGreaterThan(0);
      }
    }
  });

  it("round-trips convertFromSi and convertToSi within 1e-9 relative error", () => {
    const sample = 123.456;
    for (const qty of QUANTITIES) {
      for (const sys of SYSTEMS) {
        const back = convertToSi(convertFromSi(sample, qty, sys), qty, sys);
        expect(Math.abs(back - sample) / sample).toBeLessThan(1e-9);
      }
    }
  });
});
