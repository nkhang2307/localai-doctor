# Manual acceptance checklist

- [ ] Clean build and unit tests on Windows x64, macOS ARM64 and Linux x64.
- [ ] Additional builds/tests on Intel macOS and Windows/Linux ARM64.
- [ ] Launch GUI, resize, navigate pages, test light/dark mode.
- [ ] Compare CPU, RAM, GPUs with system tools; check NVIDIA VRAM and AMD sysfs if available.
- [ ] Scan without GPU tools installed; app should show unknown rather than invent a value.
- [ ] Try offline and disconnected backend; an error should appear without freezing the UI.
- [ ] On each backend, discover models and run two short benchmark requests.
- [ ] Compare Ollama decode rate to server metrics; OpenAI-style missing rates should be blank.
- [ ] Cancel between requests and verify partial results appear.
- [ ] Generate preview, save to new file, try saving again (must fail rather than overwrite).
- [ ] Verify release ZIP permissions, GUI start and CLI `--help` on target OS.

CI includes Linux virtual-display launch smoke test; not a substitute for physical-device tests. No checks here have been manually marked as passed.
