"""Generate the 1280x640 RocketAutoDesigner Open Graph social preview PNG."""

from __future__ import annotations

import base64
from pathlib import Path
import re
import sys

from playwright.sync_api import sync_playwright

sys.path.insert(0, str(Path(__file__).resolve().parent))
from capture_screenshots import launch_browser  # noqa: E402

REPO_DIR = Path(__file__).resolve().parent.parent


def _b64_png(path: Path) -> str:
    return base64.b64encode(path.read_bytes()).decode("ascii")


def _load_palette() -> dict[str, str]:
    theme_src = (REPO_DIR / "src" / "src" / "theme.ts").read_text(encoding="utf-8")
    return dict(re.findall(r'(\w+):\s*"(#[0-9A-Fa-f]{6})"', theme_src))


def build_html(icon_b64: str, shot_b64: str) -> str:
    """Build self-contained 1280x640 HTML matching the portfolio social preview card."""
    pal = _load_palette()
    return f"""<!doctype html>
<html lang="en"><head><meta charset="utf-8"><style>
*{{box-sizing:border-box;margin:0;padding:0}}
body{{width:1280px;height:640px;overflow:hidden;font-family:-apple-system,BlinkMacSystemFont,"Segoe UI",Roboto,sans-serif;background:linear-gradient(135deg,{pal["blueprint950"]} 0%,{pal["blueprint900"]} 55%,{pal["blueprint800"]} 100%);color:{pal["slate50"]};position:relative}}
.stripe{{position:absolute;left:0;top:0;bottom:0;width:8px;background:linear-gradient(180deg,{pal["sky400"]},{pal["sky600"]})}}
.wrap{{display:flex;align-items:center;justify-content:space-between;width:100%;height:100%;padding:48px 48px 48px 54px;gap:36px}}
.left{{width:470px;display:flex;flex-direction:column;gap:22px}}
.brand{{display:flex;align-items:center;gap:18px}}
.icon{{width:72px;height:72px;border-radius:16px;border:1px solid {pal["slate700"]};box-shadow:0 8px 24px rgba(0,0,0,.45)}}
.name{{font-size:44px;font-weight:800;letter-spacing:-.02em;color:{pal["slate50"]}}}
.hero{{font-size:23px;line-height:1.35;color:{pal["slate300"]};font-weight:500}}
.chips{{display:flex;flex-wrap:wrap;gap:10px}}
.chip{{padding:8px 14px;border-radius:999px;font-size:15px;font-weight:600;color:{pal["sky300"]};background:{pal["blueprint800"]};border:1px solid {pal["sky600"]}}}
.url{{align-self:flex-start;display:inline-flex;align-items:center;gap:10px;padding:10px 18px;border-radius:12px;background:{pal["slate900"]};border:1px solid {pal["slate700"]};font-size:17px;font-weight:600;color:{pal["slate200"]}}}
.dot{{width:10px;height:10px;border-radius:50%;background:{pal["sky400"]}}}
.right{{flex:1;display:flex;justify-content:flex-end}}
.frame{{width:668px;border-radius:14px;overflow:hidden;border:1px solid {pal["slate700"]};background:{pal["blueprint900"]};box-shadow:0 24px 60px rgba(0,0,0,.6)}}
.bar{{height:28px;background:{pal["blueprint800"]};border-bottom:1px solid {pal["slate800"]};display:flex;align-items:center;gap:7px;padding:0 12px}}
.bdot{{width:10px;height:10px;border-radius:50%}}
.shot{{display:block;width:100%;height:auto}}
</style></head><body>
<div class="stripe"></div>
<div class="wrap">
  <div class="left">
    <div class="brand">
      <img class="icon" src="data:image/png;base64,{icon_b64}" alt="">
      <div class="name">RocketAutoDesigner</div>
    </div>
    <p class="hero">Size a launch vehicle for your payload and orbit.</p>
    <div class="chips">
      <span class="chip">Windows, macOS, Linux, Web</span>
      <span class="chip">Runs offline</span>
      <span class="chip">MIT</span>
    </div>
    <div class="url"><span class="dot"></span>dontkwo.github.io/RocketAutoDesigner</div>
  </div>
  <div class="right">
    <div class="frame">
      <div class="bar"><span class="bdot" style="background:{pal["red500"]}"></span><span class="bdot" style="background:{pal["amber500"]}"></span><span class="bdot" style="background:{pal["emerald500"]}"></span></div>
      <img class="shot" src="data:image/png;base64,{shot_b64}" alt="">
    </div>
  </div>
</div>
</body></html>"""


def main() -> int:
    """Render assets/social-preview.png and sync src/public/social-preview.png."""
    icon = REPO_DIR / "src-tauri" / "assets" / "icon.png"
    shot = REPO_DIR / "assets" / "screenshots" / "01_main.png"
    out = REPO_DIR / "assets" / "social-preview.png"
    html = build_html(_b64_png(icon), _b64_png(shot))
    with sync_playwright() as pw:
        browser = launch_browser(pw)
        page = browser.new_page(viewport={"width": 1280, "height": 640}, device_scale_factor=1)
        page.set_content(html, wait_until="load")
        page.screenshot(path=str(out), full_page=False)
        browser.close()
    pub = REPO_DIR / "src" / "public" / "social-preview.png"
    pub.parent.mkdir(parents=True, exist_ok=True)
    pub.write_bytes(out.read_bytes())
    print(f"Wrote {out} and {pub}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
