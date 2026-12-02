# Changelog

## 1.0.0 — source candidate

- Native desktop GUI and separate headless CLI.
- Cross-platform inventory and memory estimator with explicit uncertainty.
- Ollama, LM Studio and llama.cpp benchmark adapters.
- Manual community export, session history and cross-platform CI/release packaging.
- Pending real builds and hardware validation; no compiled artifacts supplied here.

### Distribution update (unverified source)
- Add per-user Windows setup installers (Inno Setup), macOS DMG bundles, and Linux Debian packages with application-menu integration.
- Retain portable archives for x64 and ARM64 on all three platforms.
- Build packages in GitHub Actions, validate expected artifacts and SHA-256 hashes, and create a draft release for maintainer review.
- Add installation and release guides. Native binaries, real installations, signing and notarization are not yet verified.
