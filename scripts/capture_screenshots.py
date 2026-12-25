"""Capture crisp 1280x800, light-mode, and 360x780 UI screenshots for RocketAutoDesigner."""

from __future__ import annotations

import argparse
from pathlib import Path
import subprocess
import sys
import time
from typing import Any

from playwright.sync_api import sync_playwright

REPO_DIR = Path(__file__).resolve().parent.parent
SEARCH_DONE = (
    "() => document.body.innerText.includes('Evaluated Combinations') "
    "&& !document.body.innerText.includes('Searching...')"
)


def _find_binary(explicit: Path | None) -> Path:
    if explicit is not None:
        resolved = explicit.expanduser().resolve()
        if resolved.is_file():
            return resolved
        raise FileNotFoundError(f"RocketAutoDesigner binary not found at {resolved}")
    candidates = [
        REPO_DIR / "target" / "release" / "rocket_auto_designer_desktop.exe",
        REPO_DIR / "target" / "release" / "rocket_auto_designer_desktop",
        REPO_DIR / "target" / "debug" / "rocket_auto_designer_desktop.exe",
        REPO_DIR / "target" / "debug" / "rocket_auto_designer_desktop",
    ]
    for candidate in candidates:
        if candidate.is_file():
            return candidate
    raise FileNotFoundError("Compiled rocket_auto_designer_desktop binary not found; build with cargo first.")


def launch_browser(pw: Any) -> Any:
    """Launch headless Chromium or Edge fallback browser."""
    try:
        return pw.chromium.launch(headless=True)
    except Exception:  # noqa: 10
        return pw.chromium.launch(channel="msedge", headless=True)


def start_headless_server(binary: Path) -> tuple[subprocess.Popen[str], str]:
    """Start rocket_auto_designer_desktop headless server and return (process, base_url)."""
    proc = subprocess.Popen(  # noqa: 32
        [str(binary), "--headless-server"],
        cwd=str(REPO_DIR),
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
    )
    deadline = time.monotonic() + 25.0
    while time.monotonic() < deadline and proc.stdout is not None:
        line = proc.stdout.readline().strip()
        if line.startswith("READY "):
            return proc, line.split(" ", 1)[1].strip().rstrip("/")
    proc.terminate()
    raise RuntimeError("RocketAutoDesigner headless server failed to emit READY URL.")


def capture_screenshots(out_dir: Path, binary: Path) -> None:
    """Launch headless RocketAutoDesigner backend and capture multi-viewport screenshots."""
    out_resolved = out_dir.expanduser().resolve()
    out_resolved.mkdir(parents=True, exist_ok=True)
    proc, url = start_headless_server(binary)
    try:
        with sync_playwright() as pw:
            browser = launch_browser(pw)
            ctx = browser.new_context(viewport={"width": 1280, "height": 800}, device_scale_factor=1)
            page = ctx.new_page()
            page.goto(url, wait_until="domcontentloaded")
            page.wait_for_selector("[data-testid='opt.run_search']", timeout=25000)
            page.click("[data-testid='opt.run_search']")
            page.wait_for_function(SEARCH_DONE, timeout=180000)
            page.wait_for_timeout(600)
            page.screenshot(path=str(out_resolved / "01_optimize.png"), full_page=False)

            page.click("[id='nav.studio']")
            page.wait_for_timeout(900)
            page.screenshot(path=str(out_resolved / "02_studio.png"), full_page=False)

            page.click("[id='nav.cfd']")
            page.wait_for_timeout(1400)
            page.screenshot(path=str(out_resolved / "03_aero_cfd.png"), full_page=False)

            page.click("[id='nav.heritage']")
            page.wait_for_timeout(900)
            page.screenshot(path=str(out_resolved / "04_heritage.png"), full_page=False)

            page.click("[id='nav.trade']")
            page.wait_for_timeout(900)
            page.screenshot(path=str(out_resolved / "05_scale_trade.png"), full_page=False)

            page.click("[id='nav.cfd']")
            page.click("[data-testid='main.toggle_theme']")
            page.wait_for_timeout(600)
            page.screenshot(path=str(out_resolved / "06_aero_cfd_light.png"), full_page=False)
            ctx.close()

            mob_ctx = browser.new_context(viewport={"width": 360, "height": 780}, device_scale_factor=1)
            mob_page = mob_ctx.new_page()
            mob_page.goto(url, wait_until="domcontentloaded")
            mob_page.wait_for_selector("[data-testid='opt.run_search']", timeout=25000)
            mob_page.wait_for_timeout(700)
            mob_page.screenshot(path=str(out_resolved / "07_mobile_dark.png"), full_page=False)
            mob_ctx.close()
            browser.close()
    finally:
        proc.terminate()
        try:
            proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            proc.kill()


def main() -> int:
    """Parse CLI args and write visual verification screenshots."""
    parser = argparse.ArgumentParser(description="Capture RocketAutoDesigner desktop UI screenshots.")
    parser.add_argument("--out-dir", type=Path, default=REPO_DIR / "assets" / "screenshots")
    parser.add_argument("--binary", type=Path, default=None, help="Path to rocket_auto_designer_desktop executable")
    args = parser.parse_args()
    binary = _find_binary(args.binary)
    capture_screenshots(args.out_dir, binary)
    sys.stdout.write(f"Saved screenshots into {args.out_dir}\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
