# Contributing to RocketAutoDesigner

Thanks for taking the time. Bug reports, fixes, docs and translations are all welcome.

## Ground rules

- Open an issue before a large change so we can agree on the approach.
- One logical change per pull request.
- Add or update tests for behavior you change. Do not delete or weaken existing tests.
- Keep the style of the surrounding code. Functions carry type annotations.

## Set up, test and run

The [Developer Guide](docs/DEVELOPMENT.md) has the exact commands for setting up, running the tests and starting the app from source:

- Rust suite: `cargo test --manifest-path src-tauri/Cargo.toml`
- Frontend suite: `cd src && npm test`
- Claims integrity: `python scripts/check_claims.py`
- CSS utility coverage: `python scripts/check_css_classes.py`

## Catalog data

- Every value needs a public source that a reader can open: a user's guide, an agency or manufacturer fact sheet, a published paper or a reference book. Give title, publisher, year, page and URL.
- Do not submit non-public, proprietary or export-controlled (ITAR, EAR) data, even if you have lawful access to it.
- New fields start as `record_reference`. Use `primary_source` only after you opened the document and confirmed the value on the cited page. The [Provenance Guide](docs/PROVENANCE_GUIDE.md) describes the steps.
- Edit the embedded catalogs, then run `python scripts/check_claims.py --write-split` and commit both copies.

## Pull requests

1. Fork, then branch from `main` (`fix/short-name` or `feat/short-name`).
2. Make the change and run the tests and the linter described in the Developer Guide.
3. Open a PR and fill in the template. CI must pass.

## Reporting security issues

Do not open a public issue. See the [Security Policy](SECURITY.md).

## Code of conduct

This project follows the [Contributor Covenant](CODE_OF_CONDUCT.md).

## Related Documentation

- [Project Overview](README.md)
- [Developer Guide](docs/DEVELOPMENT.md)
