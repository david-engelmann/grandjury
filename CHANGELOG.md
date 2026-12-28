# Changelog

All notable product and packaging changes to `grandjury` stand recorded in this file.

## 0.3.0

Released on 2026-12-28.

### Added

- Multi-route envelope ingestion (`grandjury ingest`) and `grandjury::ingest`, extending `grandjury::seats` with Anthropic Messages, Gemini `generateContent`, direct JSON decision, and auto-detected route readers alongside unchanged Jev and chat readers (`LAUNCH-2`).
- Deterministic exact-rational CI policy gating (`grandjury gate`) and `grandjury::gate` supporting `--min-valid`, `--min-margin`, `--min-share`, `--max-abstained`, `--max-spoiled`, `--require-plurality`, `--require-accord`, and `--json`, exiting `3` on policy failure (`LAUNCH-3`).
- Ground-truth scoring (`grandjury score`) and `grandjury::score` comparing individual models, the pooled abstention-first jury, and the cross-model accord jury against an explicit answer key and optional price table (`LAUNCH-4`).
- Opt-in `--json` output on `tally`, `cost`, `agreement`, `gate`, and `score` carrying exact rational fractions and base-ten decimal spend strings (`LAUNCH-5`).
- Synthetic offline Forged Pages benchmark (`examples/forged-pages/`), sample multi-route envelopes, Draft 2020-12 `schemas/answer-key.schema.json`, and committed golden `examples/forged-pages-score-golden.txt` (`LAUNCH-6`).
- Ergonomic `Display` and `From` implementations on `PText`, constructors on `Poll` and `Response`, runnable crate-level rustdoc tests, and `rust/examples/forged_pages_gate.rs` (`LAUNCH-7`).
- Optional `args` input on root composite `action.yml`, updated 25-command completions (`bash`, `zsh`, `fish`, `PowerShell`), and updated `man/grandjury.1`.
- Added `docs/COMMAND_EXAMPLES.md` housing full multi-command transcripts so `README.md` stays crisp and launch-ready.

### Fixed

- Selected platform `TIOCGWINSZ` ioctl constants by target OS in `rust/src/cli.rs` (`0x40087468` on macOS and BSD targets, `0x5413` on Linux) (`LAUNCH-1`).
- Synced `docs/EXPLAINER.md` into `book/src/explainer.md`, `book/src/SUMMARY.md`, `book/src/introduction.md`, and `.github/workflows/docs.yml`, and aligned footprint figures with `docs/PERFORMANCE.md`.
- Removed stale duplicate `docs/STOREFRONT_README_DRAFT.md`.

## 0.2.0

Released on 2026-12-03.

The v0.1.0 tag published on 2026-11-07 is a seed tag without release binaries, and 0.2.0 is the first packaged release.

### Added

- Reproducible six-result explainer at [docs/EXPLAINER.md](docs/EXPLAINER.md) and expanded first-screen storefront walkthrough.
- Added [docs/THESIS.md](docs/THESIS.md), [docs/DEMO.md](docs/DEMO.md) with a real headless `asciinema` and `agg` recording, runnable `cargo run --example quickstart`, and [examples/verify.sh](examples/verify.sh) golden verification.
- Prebuilt five-target release workflow (`release.yml`) bundling shell completions, JSON Schemas, and manual pages into Linux, macOS, and Windows archives alongside a `SHA256SUMS` verification installer (`install.sh`).
- Crate packaging and `cargo-binstall` metadata in `Cargo.toml`, excluding internal gate binaries and handbook build sources so published `.crate` archives stay compact, plus `deny.toml` license and advisory checks.
- Draft 2020-12 JSON Schemas under `schemas/`, static tab-completion scripts under `completions/` (`bash`, `zsh`, `fish`, `PowerShell`), offline `man/grandjury.1` manual page, and root composite GitHub Action (`action.yml`).
- Searchable `mdBook` operator handbook under `book/` paired with GitHub Pages CI (`docs.yml`), clean-room installer verification (`clean-install.yml`), and three-OS matrix validation (`cross-platform.yml`).
- Documentation and visual media suite under `docs/` and `docs/media/` covering the operator guide, five-tool pipeline cookbook, pipeline architecture, Spectacle Line comparison, measured Apple Silicon release benchmarks, social preview cards, animated CLI showcase, and pinned-compatible storefront README draft.

## 0.1.0

### Added

- Poll loader validating version 1 multi model juror responses, offered answer sets, confidence abstentions, spoiled ballots, and duplicate juror guards.
- Exact rational vote tallies, ASCII bar chart and wall of reasons stadium views, flat per response decimal price accounting, and within model agreement readings.
- Juror seat envelope parsers handling structured JSON decision payloads and chat completion responses with automatic sub 0.5 confidence abstention.
- Six multi poll and multi wave directory readings covering wave comparisons, census, respondent ledgers, dissent, swing, and minority.
- Offline pilot, full, and second wave makers reproducing committed poll artifacts byte for byte from recorded envelopes.
