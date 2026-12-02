# Install LocalAI Doctor

For end users: download an asset from the project's published GitHub Releases. No Rust, Python, Cargo, or Node.js is required. These files are generated only after native builds pass; the source ZIP itself is not an installer.

| Computer | Recommended download | Alternative |
|---|---|---|
| Windows 10/11 x64 | `localai-doctor-windows-x64-setup.exe` | `localai-doctor-windows-x64-portable.zip` |
| Windows 11 ARM64 | `localai-doctor-windows-arm64-setup.exe` | `localai-doctor-windows-arm64-portable.zip` |
| Mac with M-series chip | `localai-doctor-macos-arm64.dmg` | `localai-doctor-macos-arm64-portable.zip` |
| Intel Mac | `localai-doctor-macos-x64.dmg` | `localai-doctor-macos-x64-portable.zip` |
| Ubuntu 24.04-compatible x64 | `localai-doctor-linux-x64.deb` | `localai-doctor-linux-x64-portable.tar.gz` |
| Ubuntu 24.04-compatible ARM64 | `localai-doctor-linux-arm64.deb` | `localai-doctor-linux-arm64-portable.tar.gz` |

## Windows
Run the installer, choose the directory, and launch LocalAI Doctor from Start. The optional desktop shortcut is available during setup. The default installation is per-user and does not require administrator rights. Uninstall through Settings > Apps. For portable use, extract the ZIP and open `localai-doctor-gui.exe`. The CLI is included but not added to PATH by the installer.

## macOS
Open the DMG, drag LocalAI Doctor into Applications, then open it from Applications. The build requests macOS 12+; actual minimum support must be verified. The portable ZIP includes the CLI separately. Uninstall by moving the application to Trash. The disk image is not notarized and the app is only ad-hoc signed; macOS may block it. Verify the release provenance and checksum. Do not disable Gatekeeper globally. An official notarized release requires the maintainer's Apple Developer credentials.

## Linux
For Ubuntu 24.04 and compatible Debian-based systems with glibc >= 2.39, open the DEB using the software installer if one is available, or run `sudo apt install ./localai-doctor-linux-x64.deb` (use the ARM64 name when applicable). Launch from the application menu. Uninstall with `sudo apt remove localai-doctor`. Other distros may use the extracted portable binary `./localai-doctor-gui` if their system libraries and OpenGL/display drivers are compatible. Older distros are not guaranteed to work. The `.deb` is not an RPM or universal Linux installer.

## Verify download
Compare the SHA-256 hash to `SHA256SUMS.txt` from the same trusted release. On Windows use `Get-FileHash <filename> -Algorithm SHA256`; macOS use `shasum -a 256 <filename>`; Linux use `sha256sum <filename>`. Hashes detect corruption but do not authenticate an untrusted publisher. Windows installers are not Authenticode signed; SmartScreen may warn. Do not bypass warnings for unknown sources.

## Benchmark requirements
Hardware scan and advisor work without an inference server. To benchmark, install and start Ollama, LM Studio, or llama.cpp separately and load a model. LocalAI Doctor is not an inference engine and does not bundle models or GPU drivers.
