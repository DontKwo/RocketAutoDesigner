# Frequently Asked Questions

Answers to common questions about installing and using RocketAutoDesigner.

## What fidelity level do RocketAutoDesigner estimates have?

RocketAutoDesigner uses 2-DOF gravity-turn trajectory integration, thin-wall hoop/buckling checks, 2D circle-packing geometry, and TRANSCOST / NASA PCEC parametric cost curves, plus Modified-Newtonian Cp and Barrowman/DATCOM aerodynamic panels. Results are intended for rapid conceptual sizing and trade studies and must not be used for certified aerospace hardware design or flight-safety qualification.

## Why do Windows SmartScreen or macOS Gatekeeper show security warnings?

RocketAutoDesigner builds are distributed independently without paid code-signing certificates. Always download from [Official Releases](https://github.com/DontKwo/RocketAutoDesigner/releases/latest) and review [Desktop Installation Guide](INSTALLATION.md) before launching.

## Where do heritage vehicle and engine specifications come from?

All 105 launch vehicles and 140 engines under `data/` include source attribution metadata viewable in the **Provenance Inspector** drawer inside the app. See [Provenance Guide](PROVENANCE_GUIDE.md) and [Model Validation](MODEL_VALIDATION.md).

## How accurate is it?

Across the full catalog of 105 vehicles, the median error against published figures is 27.14% (about 27%) for structural dry mass and 37.10% (about 37%) for launch cost. Mean errors and per-vehicle comparisons live in [Model Validation](MODEL_VALIDATION.md).

## Why does it say "page not verified"?

RocketAutoDesigner separates three provenance states (`primary_source`, `record_reference`, and `derived_estimate`): values currently marked as cited reference (page not verified) name a public document, but the exact page and quote still need human confirmation before promotion to a verified primary source. See [Provenance Guide](PROVENANCE_GUIDE.md).

## Is the data export controlled?

The catalog is compiled from public documents only. The project does not accept non-public or export-controlled data. This is a description of the project's practice, not legal advice.

## Related Documentation

- [Project Overview](../README.md)
- [User Guide](USER_GUIDE.md)
- [Desktop Installation Guide](INSTALLATION.md)
- [Mathematical Models](MATHEMATICAL_MODELS.md)
- [Model Validation](MODEL_VALIDATION.md)
- [Security Policy](../SECURITY.md)
