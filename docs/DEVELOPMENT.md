# Developer Guide

Build, test, lint, and package RocketAutoDesigner from source across Windows, macOS, and Linux.

## Prerequisites

- **Rust Toolchain** (`rustc` and `cargo`, stable channel)
- **Node.js 20+** and `npm`
- **[Astral `uv`](UV_INSTALLATION.md)** (for running repository lint checks)

---

### Windows

```powershell
wasm-pack build crates/rocket-wasm --target web --out-dir ../../target/wasm-pkg
npm --prefix ui ci
npm --prefix ui run build
cargo test --workspace --release
cargo build --workspace --release
.\target\release\rocket-autodesigner.exe --self-test
.\target\release\rocket_auto_designer_desktop.exe --self-test
```

---

### macOS

```bash
wasm-pack build crates/rocket-wasm --target web --out-dir ../../target/wasm-pkg
npm --prefix ui ci
npm --prefix ui run build
cargo test --workspace --release
cargo build --workspace --release
./target/release/rocket-autodesigner --self-test
./target/release/rocket_auto_designer_desktop --self-test
```

---

### Linux

```bash
wasm-pack build crates/rocket-wasm --target web --out-dir ../../target/wasm-pkg
npm --prefix ui ci
npm --prefix ui run build
cargo test --workspace --release
cargo build --workspace --release
./target/release/rocket-autodesigner --self-test
./target/release/rocket_auto_designer_desktop --self-test
```

---

## UI Development Loop

Run the desktop HTTP backend without opening a browser window in one terminal, and the Vite dev server (which proxies `/api` to `127.0.0.1:1420`) in another:

```bash
# Terminal 1 (from repo root)
cargo run --bin rocket_auto_designer_desktop -- --headless-server

# Terminal 2
npm --prefix ui run dev
```

Open `http://localhost:5173` in your browser. `wasm-pack build crates/rocket-wasm --target web --out-dir ../../target/wasm-pkg` followed by `npm --prefix ui run build` produces the WebAssembly worker and Astryx single-file bundle embedded by `src-tauri` and deployed to GitHub Pages.

---

## Verification & Linting

```bash
npm --prefix ui run build
npm --prefix ui test
cargo test --workspace --release
uv run --no-project python ../ai-dev-tools/scripts/ai_linter.py . --level strict --full
uv run --no-project python ../ai-dev-tools/scripts/link_checker.py .
```

---

## Related Documentation

- [Project Overview](../README.md)
- [Desktop Installation Guide](INSTALLATION.md)
- [Developer uv Installation Guide](UV_INSTALLATION.md)
- [System Architecture](ARCHITECTURE.md)
- [Mathematical Models](MATHEMATICAL_MODELS.md)
- [Cost Model Reference](COST_MODEL_REFERENCE.md)
- [AI Agent Reference](../AGENTS.md)
- [Security Policy](../SECURITY.md)
