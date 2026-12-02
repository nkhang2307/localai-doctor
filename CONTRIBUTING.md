# Contributing

Thanks for improving LocalAI Doctor. Open an issue with OS/architecture, exact backend version and steps to reproduce. Never post tokens, serial numbers, local paths or private prompts.

1. Fork and create a branch.
2. Run `cargo fmt`, `cargo check --all-targets`, `cargo test --all-features`.
3. Add tests for parsers or calculations; document platform-specific assumptions.
4. Open a pull request explaining what changed and which systems were actually tested.

Good first issues: fixture-based GPU parser tests, improve keyboard navigation, add a verified platform adapter, support additional model metadata. Keep platform APIs isolated from shared logic. Unknown values should remain unknown rather than guessing. No telemetry or mandatory online service.
