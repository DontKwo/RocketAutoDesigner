"""UI smoke test: drives the desktop binary local server with Playwright and prints PASS or FAIL per check."""

from __future__ import annotations

import argparse
import json
from pathlib import Path
import sys
import urllib.request

from playwright.sync_api import Page, sync_playwright

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "scripts"))
from capture_screenshots import SEARCH_DONE, launch_browser, start_headless_server  # noqa: E402

TABS = ["Single Config Evaluator", "Heritage Vehicles", "Heritage Engines", "Scale Lineup", "Optimization Search"]
UNLABELLED = (
    "() => [...document.querySelectorAll('input, select, textarea')]"
    ".filter(i => !(i.labels && i.labels.length) && !i.getAttribute('aria-label') && !i.getAttribute('aria-labelledby')).length"
)
OVERFLOW = "() => document.documentElement.scrollWidth > document.documentElement.clientWidth + 1"
failures: list[str] = []


def check(name: str, passed: bool, detail: str = "") -> None:
    """Record and print one named smoke assertion."""
    print(f"{'PASS' if passed else 'FAIL'} {name} {detail}".rstrip())
    if not passed:
        failures.append(name)


def api_count(base_url: str, command: str) -> int:
    """Fetch catalog item count directly from the local Rust API."""
    req = urllib.request.Request(f"{base_url}/api/{command}", data=b"{}", headers={"Content-Type": "application/json"}, method="POST")
    with urllib.request.urlopen(req, timeout=30) as resp:
        return len(json.loads(resp.read()))


def open_tab(page: Page, label: str) -> None:
    """Switch active workspace tab via header navigation button."""
    page.locator("header button", has_text=label).first.click()
    page.wait_for_timeout(1500)


def desktop_checks(page: Page, base_url: str) -> None:
    """Run interactive UI checks at 1440x900 desktop viewport."""
    errors: list[str] = []
    page.on("console", lambda msg: errors.append(msg.text) if msg.type == "error" else None)
    page.on("pageerror", lambda exc: errors.append(str(exc)))
    page.goto(base_url, wait_until="domcontentloaded")
    page.wait_for_selector("#opt\\.run_search_btn", timeout=15000)
    check("shell renders", True)
    try:
        page.wait_for_function(SEARCH_DONE, timeout=180000)
        check("startup search completes", True)
    except Exception as exc:  # noqa: 10
        check("startup search completes", False, str(exc)[:80])
    check("one h1", page.locator("h1").count() == 1)
    before = page.inner_text("body")
    page.click("#header\\.unit_toggle")
    page.wait_for_timeout(500)
    after = page.inner_text("body")
    check("unit toggle switches labels", ("(lbs)" in before) != ("(lbs)" in after) and ("(kg)" in before) != ("(kg)" in after))
    page.click("#header\\.help_btn")
    page.wait_for_timeout(500)
    check("guide opens as dialog", page.locator("[role=dialog]").count() >= 1)
    page.keyboard.press("Escape")
    page.wait_for_timeout(500)
    check("escape closes guide", page.locator("[role=dialog]").count() == 0)
    page.click("#header\\.help_btn")
    page.wait_for_timeout(300)
    page.click("#header\\.help_close_btn")
    page.wait_for_timeout(300)
    check("close button closes guide", page.locator("[role=dialog]").count() == 0)
    page.click("#opt\\.orbit_guide_btn")
    page.wait_for_timeout(300)
    check("orbit guide opens as dialog", page.locator("[role=dialog]").count() >= 1)
    page.click("#orbit_guide\\.close")
    page.wait_for_timeout(300)
    check("orbit guide close button closes dialog", page.locator("[role=dialog]").count() == 0)
    page.locator("summary", has_text="Per-Stage Engine & Fuel Filters").first.click()
    page.wait_for_timeout(200)
    page.fill("#opt\\.stage_engine_search", "Merlin")
    page.wait_for_timeout(200)
    check("stage engine search filters list", "Merlin" in page.inner_text("body"))
    page.fill("#opt\\.stage_engine_search", "")
    vehicles = api_count(base_url, "get_heritage_vehicles")
    engines = api_count(base_url, "get_heritage_engines")
    for label in TABS:
        open_tab(page, label)
        check(f"all inputs labelled on {label}", page.evaluate(UNLABELLED) == 0, f"unlabelled={page.evaluate(UNLABELLED)}")
        body = page.inner_text("body")
        if label == "Single Config Evaluator":
            check("default vehicle has no violations", " Violations" not in body)
        if label == "Heritage Vehicles":
            check("vehicle count matches catalog", f"Showing {vehicles} of {vehicles} vehicles" in body)
            page.fill("#heritage_vehicles\\.search", "Falcon")
            page.wait_for_timeout(300)
            check("vehicle search filters rows", "Falcon" in page.inner_text("body"))
            page.fill("#heritage_vehicles\\.search", "")
            page.click("#heritage_vehicles\\.view_validation_btn")
            page.wait_for_timeout(1200)
            page.click("#heritage_vehicles\\.toggle_calibration_btn")
            page.wait_for_timeout(1000)
            check("calibration toggle switches neutral baseline", "Off (Neutral Baseline)" in page.inner_text("body"))
            page.click("#heritage_vehicles\\.toggle_calibration_btn")
            page.wait_for_timeout(1000)
            page.click("#heritage_vehicles\\.view_catalog_btn")
            page.wait_for_timeout(300)
        if label == "Heritage Engines":
            check("engine count matches catalog", f"Showing {engines} of {engines} engines" in body)
            page.fill("#heritage_engines\\.search", "Merlin")
            page.wait_for_timeout(300)
            check("engine search filters rows", "Merlin" in page.inner_text("body"))
            page.fill("#heritage_engines\\.search", "")
    page.click("#header\\.theme_toggle")
    page.wait_for_timeout(300)
    check("theme toggle activates light theme", page.evaluate("() => document.documentElement.dataset.theme") == "light")
    page.click("#header\\.theme_toggle")
    page.wait_for_timeout(200)
    check("no fallback banner", page.locator("[data-testid=backend-degraded]").count() == 0)
    check("no console errors", not errors, "; ".join(errors)[:160])


def phone_checks(page: Page, base_url: str) -> None:
    """Verify phone viewport layout stays within bounds without overflow."""
    page.goto(base_url, wait_until="domcontentloaded")
    page.wait_for_selector("#opt\\.run_search_btn", timeout=15000)
    page.wait_for_timeout(1500)
    check("no horizontal overflow at 360 px", not page.evaluate(OVERFLOW))
    height = page.evaluate("() => document.querySelector('header').getBoundingClientRect().height")
    check("phone header at most 240 px tall", height <= 240, f"height={round(height)}")


def main() -> int:
    """Start desktop headless server, execute desktop and mobile smoke checks, and exit non-zero on failures."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--binary", required=True)
    args = parser.parse_args()
    proc, base_url = start_headless_server(Path(args.binary))
    try:
        with sync_playwright() as pw:
            browser = launch_browser(pw)
            desktop_checks(browser.new_page(viewport={"width": 1440, "height": 900}), base_url)
            phone_checks(browser.new_page(viewport={"width": 360, "height": 800}), base_url)
            browser.close()
    finally:
        proc.terminate()
    print("Smoke test passed." if not failures else f"Smoke test failed: {', '.join(failures)}")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
