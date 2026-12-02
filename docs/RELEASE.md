# Release guide for maintainers

## Preview packages (no publishing)
Push this repository to GitHub. Open Actions > Build installers and portable releases > Run workflow. Download the per-platform artifacts after the workflow finishes. Preview builds resolve dependencies if no lockfile is present. Public repositories normally have access to the six configured runner labels; account policies may restrict availability. Each build runs tests first. Windows installer compilation runs on the x64 Windows runner for both architectures.

## Publish a release
1. Install Rust on your development machine and run `cargo generate-lockfile`, `cargo test --all-features`, then commit Cargo.lock. The tagged workflow rejects a missing lockfile and enforces that the tag matches Cargo.toml.
2. Verify preview builds and install/uninstall each installer on real target systems. See TESTING.md and INSTALL.md.
3. Push a matching tag (for this source, `git tag v1.0.0` and `git push origin v1.0.0`).
4. The workflow builds all targets, creates 12 packages and SHA256SUMS.txt and uploads them to a **draft** GitHub Release. Check the artifacts, add release notes, and publish the draft manually when ready. Do not label an unverified build stable.
5. Signing/notarization is not configured; do not claim trusted publisher signatures. Use your own protected signing credentials if you add signing later. Do not commit certificates or passwords.

## Local package build
Requires Python 3.11+ only for packaging, not for users. `cargo build --release --target <target> --bins --all-features` then `python scripts/package.py <target>`. The script uses hdiutil/codesign on macOS and dpkg-deb on Linux. On Windows, run `scripts/windows-installer.ps1 -Arch x64 -PortableZip dist/localai-doctor-windows-x64-portable.zip` with Inno Setup 6.3+ installed. Build on each native OS; cross-building GUI and signing on Linux is not assumed supported.

The package scripts have structural checks, not a substitute for testing a real Rust build, launching the GUI, driver checks, or installing on all supported systems.
