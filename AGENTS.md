# AI Agent Operational Reference

Operational invariants and architecture summary for `RocketAutoDesigner`.

## Architecture

- **Rust Core Crates (`crates/rocket-*`)**: `rocket-physics`, `rocket-catalog` (embedded verified catalogs), `rocket-sizing` (staging/trajectory/cost/packing), `rocket-aero` (3D surface panels, Modified-Newtonian Cp, Barrowman/DATCOM, CAD/ORK import), `rocket-cfd` (OpenFOAM ESI/Foundation case builder & residual parser), `rocket-wasm`, and `rocket-cli` (`rocket-autodesigner`).
- **Desktop Host (`src-tauri/`)**: Tauri v2 + embedded loopback HTTP API (`server.rs`) for `rocket_auto_designer_desktop`. Supports `--self-test`, `--mode cfd`, and `--headless-server`.
- **Frontend UI (`ui/`)**: Astryx React 19, TypeScript, StyleX, Vite, and Three.js. Compiled desktop/web bundle built in `ui/dist/` and WebAssembly worker in `target/wasm-pkg/`.
- **Heritage Data (`data/`)**: Verified JSON catalogs under `data/vehicles/`, `data/engines/`, and `data/citations/`.

## Verification Commands

- Rust workspace tests & self-test: `cargo test --workspace --release` and `rocket-autodesigner --self-test`
- Frontend TypeScript check & build: `npm --prefix ui run build && npm --prefix ui test`
- Strict lint & link check: `ai_linter.py . --level strict --full` and `link_checker.py .`

## Coding & Documentation Rules

- Always keep domain variable unit suffixes explicit (`_kg`, `_m`, `_s`, `_n`, `_usd`, `_bar`).
- Keep `README.md` user-focused (`<= 120` lines), avoid checksums/CI prose/build commands, and include `## Related Documentation` footers linking back to `../README.md` on all files under [docs/](docs/USER_GUIDE.md).

## Related Documentation

- [Project Overview](README.md)
- [System Architecture](docs/ARCHITECTURE.md)
- [Developer Guide](docs/DEVELOPMENT.md)
- [Mathematical Models](docs/MATHEMATICAL_MODELS.md)
