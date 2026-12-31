# Desktop Installation Guide

Install and launch `RocketAutoDesigner` on your computer without Rust, Cargo, or Node.js setup.

---

## Platform Instructions

### Windows

1. Download `RocketAutoDesigner-Windows.exe` from [Latest Releases](https://github.com/DontKwo/RocketAutoDesigner/releases/latest).
2. Double-click `RocketAutoDesigner-Windows.exe` to open the desktop application window automatically (uses native WebView2 on Windows).
3. If **Microsoft Defender SmartScreen** shows *"Windows protected your PC"*:
   - Click **More info**.
   - Confirm the binary came from `DontKwo/RocketAutoDesigner`, then click **Run anyway** at your own discretion.
4. Alternative unblock method: Right-click `RocketAutoDesigner-Windows.exe` -> **Properties** -> check **Unblock** under Security -> click **Apply** and **OK** -> launch normally.

---

### macOS

1. Download `RocketAutoDesigner-macOS.zip` from [Latest Releases](https://github.com/DontKwo/RocketAutoDesigner/releases/latest).
2. Double-click `RocketAutoDesigner-macOS.zip` to extract the `RocketAutoDesigner.app` universal bundle (Apple Silicon and Intel), then drag it to **Applications** or double-click it to launch.
3. On macOS Sonoma and Sequoia, approve an independently distributed app bundle in **System Settings**:
   - Control-click **Open** once so macOS registers the notice, then click **OK** (or **Done**).
   - Open **System Settings** -> **Privacy & Security** -> scroll to **Security** and click **Open Anyway** at your own discretion.
4. Developer Terminal Alternative: run `xattr -cr ./RocketAutoDesigner.app && open ./RocketAutoDesigner.app`.

---

### Linux

1. Download `RocketAutoDesigner-Linux.tar.gz` from [Latest Releases](https://github.com/DontKwo/RocketAutoDesigner/releases/latest).
2. Extract the archive (`tar -xzf RocketAutoDesigner-Linux.tar.gz`).
3. Ensure execute permission (`chmod +x RocketAutoDesigner-Linux`) and run `./RocketAutoDesigner-Linux` (requires `webkit2gtk-4.1` and GTK 3).

### Headless Operation

Pass `--headless-server --port <N>` when launching from a terminal to expose the embedded local interface on loopback `127.0.0.1` without opening a desktop window.

---

## Safety & Authenticity Warning

- **Official `main` Releases Only**: Download `RocketAutoDesigner` exclusively from [DontKwo/RocketAutoDesigner Releases](https://github.com/DontKwo/RocketAutoDesigner/releases/latest).
- **Fork Warning**: Do **not** download or run executables from forked repositories unless you have verified the source code yourself and confirmed they contain no malware. Only official `main` releases are maintained by the author, and I make no promises.
- **Bypassing Security Prompts**: Because independent open-source executables do not carry paid commercial signing certificates, Windows and macOS will warn that the app is unrecognized or potentially unsafe. Bypassing these prompts is strictly at your own discretion, and the software is provided "AS IS" with zero liability.

---

## Verifying a download

Builds are not code signed yet. Each release includes a `SHA256SUMS.txt` file.

### Windows
Run `Get-FileHash .\RocketAutoDesigner-Windows.exe -Algorithm SHA256` in PowerShell and compare the result with the matching line in `SHA256SUMS.txt`.

### macOS
Run `shasum -a 256 RocketAutoDesigner-macOS.zip` in Terminal and compare.

### Linux
Run `sha256sum -c SHA256SUMS.txt --ignore-missing` in the download folder.

---

## Related Documentation

- [Project Overview](../README.md)
- [User Guide](USER_GUIDE.md)
- [Frequently Asked Questions](FAQ.md)
- [System Architecture](ARCHITECTURE.md)
- [Developer Guide](DEVELOPMENT.md)
- [Security Policy](../SECURITY.md)
