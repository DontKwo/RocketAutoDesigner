# Changelog

## [0.3.0] - 2026-12-22

### Added
- Unified `RocketAutoDesigner` workspace merging `RocketSizer` and `RocketCFD` across `rocket-physics`, `rocket-catalog`, `rocket-sizing`, `rocket-aero`, `rocket-cfd`, `rocket-wasm`, and `rocket-cli` (`rocket-autodesigner`).
- Integrated **Aero & CFD** workspace with interactive Three.js 3D viewport, Modified-Newtonian Cp shading, CAD/ORK import, Barrowman/DATCOM stability buildup, OpenFOAM ESI v2412 / Foundation v12 ZIP bundle export, residual parser, and TACC SLURM script generation.
- Astryx React 19 + StyleX design-system frontend replacing Tailwind CSS and duplicated TypeScript fallback solvers.

## [0.2.0] - 2026-12-08

### Added
- `--help`, `--version` and `--port` flags for the desktop binary.
- Provenance status "Cited reference (page not verified)".
- Banner when the approximate fallback model is in use.
- Progress text during the architecture search. The browser demo runs the search in a Web Worker.
- Checksums file and SPDX SBOM on each release.

### Changed
- Catalog counts, validation numbers and labels now come from code: 105 launch vehicles, 139 engines, full-catalog error metrics in [Model Validation](docs/MODEL_VALIDATION.md).
- 8,461 catalog fields relabelled from "primary source" to "cited reference".
- Default vehicle and default units.

### Fixed
- Escape closes the Guide, Orbit Guide and provenance drawer.
- 57 utility classes that had no CSS rule.
- Unlabelled form controls, phone header height.

### Security
- The local server rejects requests from other origins and hosts.

## [0.1.4] - 2026-11-29

- Last release before the changelog was started. See the GitHub release notes.

## Related Documentation

- [Project Overview](README.md)
