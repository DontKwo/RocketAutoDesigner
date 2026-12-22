# OpenFOAM Solver Setup

Install OpenFOAM when running exported `RocketAutoDesigner` CFD bundles locally outside CI or TACC HPC clusters. Case generation, 3D Cp previews, and built-in residual datasets run without OpenFOAM installed.

## Platform Instructions

### Windows

1. Install WSL2 Ubuntu (`wsl --install -d Ubuntu`).
2. Inside WSL, add the OpenFOAM ESI v2412 apt repository and install `openfoam2412`.
3. Source `/usr/lib/openfoam/openfoam2412/etc/bashrc` before running `./Allrun` inside an extracted ZIP folder.

### macOS

Use the official OpenFOAM Docker container image via Docker Desktop:

```bash
docker run --rm -v "$(pwd):/work/case" microfluidica/openfoam:2412 bash -lc "source /usr/lib/openfoam/openfoam2412/etc/bashrc && cd /work/case && ./Allrun"
```

### Linux

Install either ESI OpenFOAM v2412 (`openfoam2412`) or OpenFOAM Foundation v12 (`openfoam12`), source the matching `etc/bashrc`, and execute `./Allrun` inside the extracted case bundle.

## Related Documentation

- [Project Overview](../README.md)
- [User Guide](USER_GUIDE.md)
- [Desktop Installation Guide](INSTALLATION.md)
- [Developer Guide](DEVELOPMENT.md)
