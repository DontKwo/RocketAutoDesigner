"""Container end-to-end proof running Rust-exported cases inside OpenFOAM Docker."""

from __future__ import annotations

import json
import math
import os
from pathlib import Path
import subprocess

import pytest

pytestmark = pytest.mark.skipif(
    os.environ.get("ROCKETAUTODESIGNER_E2E_DOCKER") != "1",
    reason="Set ROCKETAUTODESIGNER_E2E_DOCKER=1 with Docker running to execute OpenFOAM container E2E proof.",
)

_SOLVER_MATRIX: dict[str, tuple[float, int, float]] = {
    "simpleFoam": (80.0, 200, 5.0),
    "rhoSimpleFoam": (200.0, 200, 5.0),
    "rhoPimpleFoam": (320.0, 50, 0.05),
    "rhoCentralFoam": (680.0, 50, 0.05),
}


def _find_cli_binary() -> Path:
    explicit = os.environ.get("ROCKET_CLI_BIN", "").strip()
    if explicit:
        return Path(explicit).resolve()
    root = Path(__file__).resolve().parents[1]
    for rel in ("target/release/rocket-autodesigner", "target/release/rocket-autodesigner.exe"):
        cand = root / rel
        if cand.is_file():
            return cand
    raise FileNotFoundError("Compiled rocket-autodesigner CLI binary not found.")


def test_openfoam_docker_e2e(tmp_path: Path) -> None:
    """Export an OpenFOAM case with rocket-autodesigner, run in Docker, and parse aerodynamic coefficients."""
    solver = os.environ.get("ROCKETAUTODESIGNER_E2E_SOLVER", "simpleFoam").strip() or "simpleFoam"
    if solver not in _SOLVER_MATRIX:
        raise ValueError(f"Unsupported E2E solver '{solver}'.")
    velocity_mps, max_iters, flow_through = _SOLVER_MATRIX[solver]
    dialect = os.environ.get("ROCKETAUTODESIGNER_E2E_DIALECT", "esi").strip() or "esi"
    image = os.environ.get("ROCKETAUTODESIGNER_E2E_IMAGE", "microfluidica/openfoam:2412").strip()
    bashrc = os.environ.get("ROCKETAUTODESIGNER_E2E_BASHRC", "/usr/lib/openfoam/openfoam2412/etc/bashrc").strip()

    cli = _find_cli_binary()
    case_dir = tmp_path / f"case_{dialect}_{solver}"
    subprocess.run(
        [
            str(cli),
            "--export-case",
            str(case_dir),
            "--dialect",
            dialect,
            "--velocity",
            str(velocity_mps),
            "--altitude",
            "0",
            "--alpha",
            "0",
            "--mesh",
            "Coarse",
            "--max-iters",
            str(max_iters),
            "--flow-through",
            str(flow_through),
        ],
        check=True,
    )
    assert (case_dir / "Allrun").is_file()

    mount_spec = f"{case_dir.resolve()}:/work/case"
    docker_cmd = [
        "docker",
        "run",
        "--rm",
        "-v",
        mount_spec,
        image,
        "bash",
        "-lc",
        f"source {bashrc} && cd /work/case && chmod +x Allrun && ./Allrun",
    ]
    subprocess.run(docker_cmd, check=True)

    parsed_proc = subprocess.run(
        [str(cli), "--parse-results", str(case_dir)],
        capture_output=True,
        text=True,
        check=True,
    )
    summary = json.loads(parsed_proc.stdout)
    cd = float(summary["coefficients"]["cd"])
    assert math.isfinite(cd)
    assert 0.05 < cd < 3.0, f"Unexpected Cd={cd} for solver={solver}"
