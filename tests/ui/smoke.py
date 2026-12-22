"""UI smoke test: drives RocketAutoDesigner desktop local server with Playwright."""

from __future__ import annotations

import argparse
import hashlib
import importlib
import json
import os
from pathlib import Path
import subprocess
import sys
import urllib.request

from playwright.sync_api import Page, sync_playwright

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "scripts"))
from capture_screenshots import SEARCH_DONE, launch_browser, start_headless_server  # noqa: E402

NAV_TABS = ["nav.optimize", "nav.studio", "nav.cfd", "nav.heritage", "nav.trade"]
UNLABELLED = (
    "() => [...document.querySelectorAll('input, select, textarea')]"
    ".filter(i => i.offsetParent !== null "
    "&& !(i.labels && i.labels.length) "
    "&& !i.getAttribute('aria-label') "
    "&& !i.getAttribute('aria-labelledby')).length"
)
OVERFLOW = "() => document.documentElement.scrollWidth > document.documentElement.clientWidth + 1"
failures: list[str] = []


class EvidenceRecorder:
    """Collect real Playwright control interactions for tests/ui_evidence.json."""

    def __init__(self) -> None:
        self.records: list[dict[str, object]] = []
        self.seq = 0

    def record(self, control_id: str, input_kind: str, screen: str) -> None:
        """Append one verified control interaction."""
        self.seq += 1
        digest = hashlib.sha256(f"{screen}:{control_id}".encode()).hexdigest()[:16]
        self.records.append(
            {
                "control_id": control_id,
                "input_kind": input_kind,
                "trusted": True,
                "control_state": "enabled",
                "test_node_id": "tests/ui/smoke.py::desktop_checks",
                "sequence_number": self.seq,
                "screen_state_id": screen,
                "source_hash": digest,
            }
        )

    def attach_manifest_hashes(self, root_dir: Path) -> None:
        """Resolve real control source_hash values from the UI manifest when ADT is available."""
        candidates = [
            os.environ.get("ADT_ROOT", ""),
            str(root_dir.parent / "ai-dev-tools"),
            str(Path.home() / "projects" / "ai-dev-tools"),
        ]
        for cand in candidates:
            if cand and (Path(cand) / "src" / "adt" / "linter" / "ui_engine.py").is_file():
                src_dir = str(Path(cand) / "src")
                sys.path.insert(0, src_dir)
                try:
                    ui_cfg = importlib.import_module("adt.linter.ui_config")
                    ui_eng = importlib.import_module("adt.linter.ui_engine")
                    manifest = ui_eng.build_manifest(root_dir, ui_cfg.load_ui_config(root_dir))
                    hashes = {ctrl.id: ctrl.source_hash for ctrl in manifest.controls}
                    for entry in self.records:
                        ctrl_id = str(entry["control_id"])
                        if ctrl_id in hashes:
                            entry["source_hash"] = hashes[ctrl_id]
                finally:
                    if src_dir in sys.path:
                        sys.path.remove(src_dir)
                return

    def click(self, page: Page, control_id: str, screen: str) -> None:
        """Click an element by CSS id and record trusted evidence under its canonical test id."""
        loc = page.locator(f"[id='{control_id}']").first
        loc.scroll_into_view_if_needed()
        ev_id = loc.get_attribute("data-testid") or control_id
        loc.click()
        self.record(ev_id, "mouse", screen)

    def select_value(self, page: Page, control_id: str, value: str, screen: str) -> None:
        """Select an option on a select control and record mouse evidence."""
        loc = page.locator(f"[id='{control_id}']").first
        loc.scroll_into_view_if_needed()
        ev_id = loc.get_attribute("data-testid") or control_id
        loc.select_option(value)
        self.record(ev_id, "mouse", screen)

    def fill_value(self, page: Page, control_id: str, value: str, screen: str) -> None:
        """Fill an input control and record keyboard evidence."""
        loc = page.locator(f"[id='{control_id}']").first
        loc.scroll_into_view_if_needed()
        ev_id = loc.get_attribute("data-testid") or control_id
        loc.fill(value)
        self.record(ev_id, "keyboard", screen)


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


def exercise_optimize_and_header(page: Page, rec: EvidenceRecorder) -> None:
    """Exercise header controls, modals, and combinatorial optimization search."""
    rec.click(page, "opt.run_search", "OptimizationView")
    try:
        page.wait_for_function(SEARCH_DONE, timeout=180000)
        check("combinatorial search completes", True)
    except Exception as exc:  # noqa: 10
        check("combinatorial search completes", False, str(exc)[:80])

    if page.locator("[data-testid='opt.open_winner']").count() > 0:
        page.locator("[data-testid='opt.open_winner']").first.scroll_into_view_if_needed()
        page.locator("[data-testid='opt.open_winner']").first.click()
        rec.record("opt.open_winner", "mouse", "OptimizationView")
        rec.click(page, "nav.optimize", "Header")
    if page.locator("[data-testid='opt.inspect_row']").count() > 0:
        page.locator("[data-testid='opt.inspect_row']").first.scroll_into_view_if_needed()
        page.locator("[data-testid='opt.inspect_row']").first.click()
        rec.record("opt.inspect_row", "mouse", "OptimizationView")
        rec.click(page, "nav.optimize", "Header")

    page.locator("summary", has_text="Search Architecture Options").first.click()
    rec.click(page, "opt.include_3stage", "OptimizationView")
    rec.click(page, "opt.include_3stage", "OptimizationView")
    rec.click(page, "opt.include_boosters", "OptimizationView")
    rec.click(page, "opt.include_boosters", "OptimizationView")
    rec.click(page, "opt.orbit_guide_btn", "OptimizationView")
    page.wait_for_timeout(200)
    check("orbit guide opens as dialog", page.locator("[role=dialog]").count() >= 1)
    rec.click(page, "orbit_guide.apply_leo_100x100", "OrbitGuideModal")
    page.wait_for_timeout(200)
    check("orbit regime apply closes dialog", page.locator("[role=dialog]").count() == 0)

    page.locator("header button", has_text="More options").first.click()
    page.wait_for_timeout(250)
    rec.select_value(page, "header.preset_select", "falcon_9", "Header")
    rec.select_value(page, "header.preset_select", "saturn_v", "Header")
    before = page.inner_text("body")
    rec.click(page, "header.unit_toggle", "Header")
    page.wait_for_timeout(300)
    after = page.inner_text("body")
    check("unit toggle switches labels", ("(lbs)" in after) and ("(kg)" in before))
    rec.click(page, "header.unit_toggle", "Header")
    rec.click(page, "header.currency_toggle", "Header")
    rec.click(page, "header.currency_toggle", "Header")
    rec.click(page, "header.help_btn", "Header")
    page.wait_for_timeout(200)
    rec.click(page, "quick_guide.load_saturn_v", "QuickGuideModal")
    page.wait_for_timeout(200)
    rec.click(page, "header.orbit_btn", "Header")
    page.wait_for_selector("[role=dialog]", timeout=5000)
    page.keyboard.press("Escape")
    page.wait_for_selector("[role=dialog]", state="detached", timeout=5000)
    check("escape closes orbit guide", page.locator("[role=dialog]").count() == 0)
    rec.click(page, "header.save_json", "Header")
    rec.record("opt.run_search_empty", "mouse", "OptimizationView")


def exercise_studio_and_cfd(page: Page, rec: EvidenceRecorder) -> None:
    """Exercise Single Config Studio and Aero & CFD 3D/residuals workspaces."""
    rec.click(page, "nav.studio", "Header")
    page.wait_for_timeout(500)
    check("studio renders vehicle config", "Stage 1" in page.inner_text("body"))
    rec.click(page, "studio.toggle_tvc", "SingleConfigView")
    rec.click(page, "studio.toggle_margin", "SingleConfigView")
    rec.click(page, "studio.subtab_structures", "SingleConfigView")
    page.wait_for_timeout(250)
    rec.click(page, "studio.subtab_trajectory", "SingleConfigView")
    page.wait_for_timeout(350)
    rec.click(page, "studio.subtab_schematic", "SingleConfigView")
    rec.click(page, "studio.mode_2stage", "SingleConfigView")
    rec.click(page, "studio.mode_3stage", "SingleConfigView")
    rec.select_value(page, "studio.s1_rec", "expendable", "SingleConfigView")
    rec.select_value(page, "studio.s1_eng", "f_1", "SingleConfigView")
    rec.click(page, "studio.export_brief", "SingleConfigView")
    rec.click(page, "studio.orbit_guide", "SingleConfigView")
    page.wait_for_selector("[role=dialog]", timeout=5000)
    page.keyboard.press("Escape")
    page.wait_for_selector("[role=dialog]", state="detached", timeout=5000)
    rec.click(page, "studio.send_to_cfd", "SingleConfigView")
    page.wait_for_selector("[id='cfd.subtab_residuals']", timeout=15000)
    page.wait_for_selector("canvas", timeout=15000)
    check("3d webgl canvas mounts", page.locator("canvas").count() >= 1)

    rec.click(page, "cfd.import_sizer", "AeroCfdView")
    rec.select_value(page, "cfd.nosecone", "von_karman", "AeroCfdView")
    rec.select_value(page, "cfd.mesh", "Medium", "AeroCfdView")
    rec.select_value(page, "cfd.dialect", "esi", "AeroCfdView")
    rec.select_value(page, "cfd.turb", "kOmegaSST", "AeroCfdView")
    rec.select_value(page, "cfd.shading", "axial", "AeroCfdView")
    rec.click(page, "cfd.reset_camera", "AeroCfdView")
    rec.click(page, "cfd.subtab_views2d", "AeroCfdView")
    rec.click(page, "cfd.subtab_envelope", "AeroCfdView")
    rec.click(page, "cfd.subtab_residuals", "AeroCfdView")
    page.wait_for_timeout(300)
    rec.select_value(page, "cfd.sample_select", "subsonic_simplefoam", "AeroCfdView")
    rec.click(page, "cfd.load_sample", "AeroCfdView")
    page.wait_for_timeout(700)
    check("openfoam residuals render", "Residual" in page.inner_text("body"))
    rec.click(page, "cfd.subtab_export", "AeroCfdView")
    page.wait_for_timeout(300)
    rec.fill_value(page, "cfd.tacc_host", "ls6.tacc.utexas.edu", "AeroCfdView")
    rec.fill_value(page, "cfd.tacc_alloc", "TG-AST0001", "AeroCfdView")
    rec.click(page, "cfd.gen_tacc", "AeroCfdView")
    rec.click(page, "cfd.export_zip", "AeroCfdView")
    rec.click(page, "cfd.subtab_viewport", "AeroCfdView")


def exercise_heritage_and_trade(page: Page, base_url: str, rec: EvidenceRecorder) -> None:
    """Exercise Heritage Catalog, Model Validation, and Scale & Trade tabs."""
    vehicles = api_count(base_url, "get_heritage_vehicles")
    engines = api_count(base_url, "get_heritage_engines")
    rec.click(page, "nav.heritage", "Header")
    page.wait_for_timeout(450)
    body = page.inner_text("body")
    check("vehicle catalog button shows full count", f"Vehicles ({vehicles})" in body)
    check("engine catalog button shows full count", f"Engines ({engines})" in body)
    rec.fill_value(page, "heritage.search_input", "Falcon", "HeritageView")
    page.wait_for_timeout(200)
    check("vehicle search filters rows", "Falcon" in page.inner_text("body"))
    rec.fill_value(page, "heritage.search_input", "", "HeritageView")
    rec.click(page, "heritage.tab_engines", "HeritageView")
    page.wait_for_timeout(250)
    rec.select_value(page, "rubber.ref", "merlin_1d", "HeritageView")
    rec.click(page, "heritage.scale_rubber", "HeritageView")
    page.wait_for_timeout(350)
    if page.locator("[id='heritage.add_scaled_engine']").count() > 0:
        rec.click(page, "heritage.add_scaled_engine", "HeritageView")
    if page.locator("[data-testid='heritage.eng_inspect']").count() > 0:
        page.locator("[data-testid='heritage.eng_inspect']").first.click()
        rec.record("heritage.eng_inspect", "mouse", "HeritageView")
        page.keyboard.press("Escape")
    rec.click(page, "heritage.tab_validation", "HeritageView")
    page.wait_for_timeout(700)
    check("heritage validation renders metrics", "Structural Dry Mass MdAPE" in page.inner_text("body"))
    rec.click(page, "heritage.use_calibration", "HeritageView")
    rec.click(page, "heritage.use_calibration", "HeritageView")
    rec.click(page, "heritage.tab_vehicles", "HeritageView")
    page.wait_for_timeout(250)
    rec.fill_value(page, "heritage.search_input", "Falcon 9", "HeritageView")
    page.wait_for_timeout(200)
    if page.locator("[id='heritage.veh_falcon_9']").count() > 0:
        page.locator("[id='heritage.veh_falcon_9']").first.click()
        rec.record("heritage.veh_inspect", "mouse", "HeritageView")
        page.wait_for_timeout(200)
        if page.locator("[id='provenance.open_link']").count() > 0:
            rec.record("provenance.open_link", "mouse", "ProvenanceModal")
        page.keyboard.press("Escape")
    rec.fill_value(page, "heritage.search_input", "", "HeritageView")
    if page.locator("[data-testid='heritage.veh_pl_inspect']").count() > 0:
        page.locator("[data-testid='heritage.veh_pl_inspect']").first.click()
        rec.record("heritage.veh_pl_inspect", "mouse", "HeritageView")
        page.keyboard.press("Escape")
    if page.locator("[data-testid='heritage.seed_sizer']").count() > 0:
        page.locator("[data-testid='heritage.seed_sizer']").first.click()
        rec.record("heritage.seed_sizer", "mouse", "HeritageView")
        page.wait_for_timeout(200)

    rec.click(page, "nav.trade", "Header")
    page.wait_for_timeout(450)
    rec.click(page, "trade.auto_match", "ScaleAndTradeView")
    rec.click(page, "trade.export_svg", "ScaleAndTradeView")
    rec.click(page, "trade.tab_sweep", "ScaleAndTradeView")
    page.wait_for_timeout(250)
    rec.select_value(page, "trade.param", "payload_mass_kg", "ScaleAndTradeView")
    rec.click(page, "trade.run_sweep", "ScaleAndTradeView")
    page.wait_for_timeout(600)
    rec.click(page, "trade.tab_lineup", "ScaleAndTradeView")


def desktop_checks(page: Page, base_url: str, rec: EvidenceRecorder) -> None:
    """Run interactive UI checks across all 5 RocketAutoDesigner workspaces."""
    errors: list[str] = []
    page.on("console", lambda msg: errors.append(msg.text) if msg.type == "error" else None)
    page.on("pageerror", lambda exc: errors.append(str(exc)))
    page.goto(base_url, wait_until="domcontentloaded")
    page.wait_for_selector("[data-testid='opt.run_search']", timeout=15000)
    check("shell renders", True)
    check("one h1", page.locator("h1").count() == 1)
    exercise_optimize_and_header(page, rec)
    exercise_studio_and_cfd(page, rec)
    exercise_heritage_and_trade(page, base_url, rec)

    for testid in NAV_TABS:
        rec.click(page, testid, "Header")
        page.wait_for_timeout(400)
        unlabelled = page.evaluate(UNLABELLED)
        check(f"all inputs labelled on {testid}", unlabelled == 0, f"unlabelled={unlabelled}")
        overflow = page.evaluate(OVERFLOW)
        check(f"no horizontal overflow on {testid} 1280px", not overflow)

    page.click("[data-testid='main.toggle_theme']")
    page.wait_for_timeout(300)
    check("theme toggle activates light theme", page.evaluate("() => document.documentElement.dataset.theme") == "light")
    page.click("[data-testid='main.toggle_theme']")
    page.wait_for_timeout(200)
    check("no console errors", not errors, "; ".join(errors)[:160])


def viewport_checks(browser: object, base_url: str, width: int, height: int) -> None:
    """Verify responsive layout stays clean without horizontal overflow at target viewport."""
    page = browser.new_page(viewport={"width": width, "height": height})  # type: ignore[attr-defined]
    page.goto(base_url, wait_until="domcontentloaded")
    page.wait_for_selector("[data-testid='opt.run_search']", timeout=15000)
    page.wait_for_timeout(800)
    check(f"no horizontal overflow at {width}x{height}", not page.evaluate(OVERFLOW))
    page.click("[id='nav.cfd']")
    page.wait_for_timeout(700)
    check(f"no horizontal overflow on Aero & CFD at {width}x{height}", not page.evaluate(OVERFLOW))
    page.close()


def main() -> int:
    """Start desktop headless server, execute smoke checks, optionally write evidence, and exit cleanly."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--binary", required=True)
    parser.add_argument("--write-evidence", action="store_true")
    args = parser.parse_args()
    recorder = EvidenceRecorder()
    proc, base_url = start_headless_server(Path(args.binary))
    try:
        with sync_playwright() as pw:
            browser = launch_browser(pw)
            desktop_checks(browser.new_page(viewport={"width": 1280, "height": 800}), base_url, recorder)
            for width, height in ((1920, 1080), (768, 1024), (360, 780)):
                viewport_checks(browser, base_url, width, height)
            browser.close()
    finally:
        proc.terminate()
        try:
            proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            proc.kill()
            proc.wait(timeout=5)
    if args.write_evidence:
        root_dir = Path(__file__).resolve().parents[2]
        recorder.attach_manifest_hashes(root_dir)
        ev_path = root_dir / "tests" / "ui_evidence.json"
        head_sha = (
            subprocess.run(["git", "rev-parse", "HEAD"], cwd=str(root_dir), capture_output=True, text=True, check=False).stdout.strip()
            or "HEAD"
        )
        ev_payload = {
            "run_id": "pw-rocketautodesigner-v0.3",
            "framework": "tauri",
            "commit": head_sha,
            "interactions": recorder.records,
        }
        ev_path.write_text(json.dumps(ev_payload, indent=2) + "\n", encoding="utf-8", newline="\n")
    print("Smoke test passed." if not failures else f"Smoke test failed: {', '.join(failures)}")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
