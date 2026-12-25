<p align="center">
  <img src="assets/logo.png" alt="RocketAutoDesigner Logo" width="240" />
</p>

# RocketAutoDesigner

**Size a launch vehicle, check clearances, and export runnable OpenFOAM CFD cases from one workspace.**

[![Release](https://img.shields.io/github/v/release/DontKwo/RocketAutoDesigner?style=flat-square)](https://github.com/DontKwo/RocketAutoDesigner/releases/latest) [![CI](https://img.shields.io/github/actions/workflow/status/DontKwo/RocketAutoDesigner/ci.yml?branch=main&style=flat-square)](https://github.com/DontKwo/RocketAutoDesigner/actions/workflows/ci.yml) [![License: MIT](https://img.shields.io/github/license/DontKwo/RocketAutoDesigner?style=flat-square)](LICENSE) ![Platforms](https://img.shields.io/badge/platforms-Windows%20%7C%20macOS%20%7C%20Linux%20%7C%20Android%20%7C%20Web-informational?style=flat-square)

Sizing a launch vehicle and checking supersonic aerodynamics once meant jumping between spreadsheets, sizing scripts, and solver templates. RocketAutoDesigner unifies launch-vehicle sizing and OpenFOAM CFD setup in one Rust/WASM/Tauri workstation: it searches 2-stage to 3.5-stage vehicles built from flight-proven engines, lays out base nozzles, generates 3D surface panels and Modified-Newtonian Cp fields, and exports ready-to-run OpenFOAM ESI v2412 and Foundation v12 bundles. Across the full catalog the median error against published figures is 27% for structural dry mass and 37% for launch cost; see [Model Validation](docs/MODEL_VALIDATION.md).

**[Try it in your browser](https://dontkwo.github.io/RocketAutoDesigner/)**, nothing to install.

---

## Download

| Platform | Download | How to Install |
| :--- | :--- | :--- |
| **Windows** | [RocketAutoDesigner-Windows.exe](https://github.com/DontKwo/RocketAutoDesigner/releases/latest/download/RocketAutoDesigner-Windows.exe) | [Windows Install Steps](docs/INSTALLATION.md#windows) |
| **macOS** | [RocketAutoDesigner-macOS.zip](https://github.com/DontKwo/RocketAutoDesigner/releases/latest/download/RocketAutoDesigner-macOS.zip) | [macOS Install Steps](docs/INSTALLATION.md#macos) |
| **Linux** | [RocketAutoDesigner-Linux.tar.gz](https://github.com/DontKwo/RocketAutoDesigner/releases/latest/download/RocketAutoDesigner-Linux.tar.gz) | [Linux Install Steps](docs/INSTALLATION.md#linux) |
| **Android** | [RocketAutoDesigner-Android.apk](https://github.com/DontKwo/RocketAutoDesigner/releases/latest/download/RocketAutoDesigner-Android.apk) | [Android APK Install Guide](docs/APK_INSTALLATION.md) |

Browse release notes on [All Releases](https://github.com/DontKwo/RocketAutoDesigner/releases/latest).

---

## Screenshots

<p align="center">
  <img src="assets/screenshots/01_optimize.png" alt="Optimization Search comparing the best 2-stage to 3.5-stage vehicles for one payload and orbit" width="760" />
</p>
<p align="center">
  <img src="assets/screenshots/03_aero_cfd.png" alt="Aero and OpenFOAM CFD workspace with parametric rocket mesh and Modified-Newtonian Cp shading" width="760" />
</p>

---

## How to Use

1. Open the browser demo, or download the app for your platform from the table above.
2. In **Optimization Search**, set the payload mass and target orbit, then click **Run Search**.
3. Compare the best candidate of each vehicle class and open one in **Single Config Evaluator**.
4. Change engines, tank material or recovery mode, check the engine layout and mass breakdown, then export the design brief.

---

## Key Features

- Searches hundreds of thousands of stage and engine combinations for one payload and orbit, including strap-on boosters and reusable first stages.
- Estimates structural mass from tank pressure and buckling checks, with a 19-subsystem breakdown per stage.
- Lays out the engines on the stage base and checks nozzle and gimbal clearance. Drag an engine to move it.
- Estimates development and per-flight cost, and shows the model's error for every vehicle in the catalog.
- Generates parametric 3D rocket panel meshes, Modified-Newtonian Cp overlays, Barrowman/DATCOM stability buildup, and OpenFOAM ESI v2412 / Foundation v12 case bundles (or imports STL, OBJ, PLY, and ORK geometry).
- Includes a catalog of 105 launch vehicles and 140 engines. Each value links to its reference and says whether the page was verified.

---

## How It Compares

| | RocketAutoDesigner | Silverbird calculator | OpenRocket | RocketPy |
| :--- | :--- | :--- | :--- | :--- |
| Question it answers | Which vehicle fits this payload and orbit? | What payload can a vehicle I fully specify lift? | How will my hobby rocket fly? | How will my high-power or sounding rocket fly? |
| Scale | Orbital launch vehicles | Orbital launch vehicles | Model and high-power rockets | High-power and sounding rockets |
| Sizing, mass and cost models | Yes | No | No | No |
| Form | Desktop app and browser demo | Web form | Desktop app | Python library |

To simulate a hobby rocket flight, use OpenRocket or RocketPy. Checked against each project's own documentation on 2026-12-08. Integrated aerodynamic panel analysis and OpenFOAM case generation also live inside RocketAutoDesigner (see [OpenFOAM Setup](docs/OPENFOAM_INSTALLATION.md)).

---

## Roadmap

- Verify catalog citations page by page ([#13](https://github.com/DontKwo/RocketAutoDesigner/issues/13))
- Faster search for vehicles with boosters ([#15](https://github.com/DontKwo/RocketAutoDesigner/issues/15))
- macOS app bundle ([#18](https://github.com/DontKwo/RocketAutoDesigner/issues/18))

---

## Documentation

### User Documentation
- [User Guide](docs/USER_GUIDE.md)
- [Desktop Installation Guide](docs/INSTALLATION.md)
- [Android APK Installation Guide](docs/APK_INSTALLATION.md)
- [Frequently Asked Questions](docs/FAQ.md)

### Developer Documentation
- [Developer Guide](docs/DEVELOPMENT.md)
- [Developer uv Installation](docs/UV_INSTALLATION.md)
- [Contributing](CONTRIBUTING.md)
- [Changelog](CHANGELOG.md)

### AI & Technical Documentation
- [AI Agent Rules](AGENTS.md)
- [System Architecture](docs/ARCHITECTURE.md)
- [Mathematical Models](docs/MATHEMATICAL_MODELS.md)
- [Cost Model Reference](docs/COST_MODEL_REFERENCE.md)
- [Model Validation](docs/MODEL_VALIDATION.md)
- [Provenance Guide](docs/PROVENANCE_GUIDE.md)

### Legal & Security Policies
- [Security Policy](SECURITY.md)
- [Third-Party Notices](THIRD_PARTY_NOTICES.md)
- [MIT License](LICENSE)

---

## Acknowledgement
Free and open source. If you use this code in a project, or build on a modified version, a credit to [DontKwo on GitHub](https://github.com/DontKwo) is much appreciated.

## Safety & Disclaimers

- **Official `main` Releases Only**: Download executables exclusively from [DontKwo/RocketAutoDesigner Releases](https://github.com/DontKwo/RocketAutoDesigner/releases/latest) (`main` branch). Never run forked builds unless you are sure they contain no malware; only official `main` releases are maintained by the author, and I make no promises.
- **OS Security Warnings**: Windows SmartScreen and macOS Gatekeeper will likely warn that independently built executables are unrecognized or unsafe. Bypassing prompts is strictly at your own discretion using [Desktop Installation Guide](docs/INSTALLATION.md).
- **Conceptual Engineering & AS-IS Disclaimer**: Outputs are educational conceptual estimates, **not** certified aerospace flight hardware or structural qualification guarantees. Provided "AS IS" under the [MIT License](LICENSE) with zero warranty or liability at your own risk.
- **Public Data Only**: The catalog is compiled from public sources. Do not contribute non-public, proprietary or export-controlled (ITAR, EAR) data.
