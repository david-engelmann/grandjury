# Grandjury User Guide

Grandjury is a Rust library and command line tool that aggregates recorded answers to a question and prints readings over them.

## Installation

### Prebuilt release binary on Linux and macOS (`v0.3.0`)

Download the `v0.3.0` GitHub Release archive for Linux (`x86_64-unknown-linux-gnu` or `aarch64-unknown-linux-gnu`) or macOS (`x86_64-apple-darwin` or `aarch64-apple-darwin`), verify its digest against `SHA256SUMS`, and install `grandjury` into `${GRANDJURY_INSTALL_DIR:-$HOME/.local/bin}`.

```sh
curl -fsSL https://raw.githubusercontent.com/david-engelmann/grandjury/main/install.sh | sh -s -- --version v0.3.0
export PATH="${GRANDJURY_INSTALL_DIR:-$HOME/.local/bin}:$PATH"
```

Pass `--to <DIR>` to install into another directory, or omit `-s -- --version v0.3.0` to track the latest GitHub Release.

### Build from source (Rust `1.88.0` or newer)

Install directly from GitHub with Cargo, or clone the repository to run the bundled fixtures, golden verifier, and Rust library quickstart. By default `cargo install` places `grandjury` in `~/.cargo/bin` (or `$CARGO_HOME/bin`, or `<DIR>/bin` when `--root`, `CARGO_INSTALL_ROOT`, or Cargo's `install.root` config key is set).

```sh
cargo install --git https://github.com/david-engelmann/grandjury --bin grandjury --locked
```

```sh
git clone https://github.com/david-engelmann/grandjury.git
cd grandjury
cargo install --path . --bin grandjury --locked
export PATH="${CARGO_INSTALL_ROOT:-${CARGO_HOME:-$HOME/.cargo}}/bin:$PATH"
cargo run --quiet --example quickstart
bash examples/verify.sh
```

### Cargo Binstall

`Cargo.toml` carries `package.metadata.binstall` pointing at the GitHub Release archives, and `cargo binstall grandjury` activates once `grandjury` is published to crates.io.

```sh
cargo binstall grandjury
```

## 60-Second Walkthrough

From the root of a `grandjury` repository checkout (`git clone https://github.com/david-engelmann/grandjury.git && cd grandjury`), run the four poll-file commands on `examples/recorded_poll.json` and `examples/prices.json`, compare two 12-question waves (`examples/pilot` vs `examples/wave`), and run multi-set consensus, dissent, accord, and share readings across all three shipped waves.

```sh
grandjury tally examples/recorded_poll.json
grandjury stadium examples/recorded_poll.json
grandjury cost examples/recorded_poll.json examples/prices.json
grandjury agreement examples/recorded_poll.json
grandjury compare examples/pilot examples/wave
grandjury swing pilot examples/pilot full examples/full wave examples/wave
grandjury dissent pilot examples/pilot full examples/full wave examples/wave
grandjury accord pilot examples/pilot full examples/full wave examples/wave
grandjury shares pilot examples/pilot full examples/full wave examples/wave
```

## Reading Grandjury Output Formats

- **Exact fraction + percentage triples (`GJ-8`).** Share lines print the raw valid count, the exact reduced fraction (`count / valid`, with a denominator of `1` rendered as the integer numerator alone such as `1` or `0`), and the half-up percentage to one decimal place (for example `open on Sundays, 50, 1, 100.0%` or `yes, 3, 3/5, 60.0%`).
- **Automatic sub-`0.5` confidence abstention (`GJ-5`).** When `grandjury::seats` ingests raw LLM envelopes, any decision with `confidence < 0.5` is recorded with `"abstained": true` so uncertain seats abstain cleanly instead of injecting low-confidence guesses into pluralities.
- **Sequential wave directories (`GJ-10`, `GJ-12`).** Multi-poll directory commands read `poll-01.json`, `poll-02.json`, ... sequentially in each directory and stop at the first gap. Always number poll files consecutively starting at `poll-01.json`.

## Command Reference Matrix (25 Commands)

All seven version 1 JSON formats (`poll`, `prices`, `questions`, envelopes, `run_record`, `incident`, and `answer_key`) and directory layouts stand documented in [../FORMATS.md](../FORMATS.md).

### Poll-file commands (4 commands)

| Command | Arguments | Purpose |
| --- | --- | --- |
| `tally` | `<poll.json> [--json]` | Total responses, `valid` / `spoiled` / `abstained` counts, and valid vote percentages per offered answer |
| `stadium` | `<poll.json>` | Horizontal `#` bar chart (`MAX_BAR = 40`), `wall of reasons`, and `abstained` / `spoiled` counts (`GJ-3`) |
| `cost` | `<poll.json> <prices.json> [--json]` | Per-model response counts and exact decimal dollar spend from flat per-response prices (`GJ-4`) |
| `agreement` | `<poll.json> [<poll2.json> ...] [--json]` | Breakdown by `model` jury across one or more poll files showing per-model shares and pluralities (`GJ-8`) |

### Ingestion, gating, and scoring commands (3 commands)

| Command | Arguments | Purpose |
| --- | --- | --- |
| `ingest` | `<question_spec.json> <envelopes_dir> [--route ROUTE] [--out FILE]` | Normalize Jev, OpenAI chat, Anthropic Messages, Gemini `generateContent`, or direct envelopes into a validated v1 poll JSON (`LAUNCH-2`) |
| `gate` | `<poll.json> [--min-valid N] [--min-margin N] [--min-share R] [--max-abstained N] [--max-spoiled N] [--require-plurality] [--require-accord] [--json]` | Enforce exact-rational consensus policies in CI. Exits `0` on pass, `3` on policy failure, `1` on invalid input, `2` on usage error (`LAUNCH-3`) |
| `score` | `<poll_or_dir> <answer_key.json> [--prices FILE] [--json]` | Compare single models, pooled abstention-first jury, and cross-model accord jury against an explicit answer key (`LAUNCH-4`) |

### Two-wave directory comparison (1 command)

| Command | Arguments | Purpose |
| --- | --- | --- |
| `compare` | `<first_dir> <second_dir>` | Pairwise wave comparison reporting per-model pluralities and whether each jury `held`, `moved`, or was `not counted` (`GJ-10`) |

### Multi-set campaign commands (17 commands, all take `<label> <dir> [<label2> <dir2> ...]`)

| Category | Commands | What they surface across labelled poll sets |
| --- | --- | --- |
| Cross-wave consensus & courses (6) | `census`, `pool`, `aggregate`, `swing`, `accord`, `margin` | Per-question/per-jury asking histories (`census`), pooled askings (`pool`), grand question totals (`aggregate`), pooled plurality courses `held`/`swung`/`never decided` (`swing`), cross-set `accord, <answer>` vs `accord, none` with closing `in accord` and `divided` counts (`accord`), and winning vote margins (`margin`) |
| Dissent & minority audit (2) | `dissent`, `minority` | Dissenting respondents within each model's own jury (`dissent`) and dissenting respondents against the pooled whole-poll plurality (`minority`) |
| Respondent, jury, & set ledgers (6) | `ledger`, `bench`, `canvass`, `roll`, `muster`, `standing` | Complete per-respondent answer history (`ledger`), model jury presence across sets (`bench`), model-jury aggregations by question, model, and answer (`canvass`, `roll`, `muster`), and per-set question standings (`standing`) |
| Answer & cross-set structure (3) | `answers`, `pairs`, `shares` | Per-answer part counts `held`/`in accord`/`with the pool` (`answers`), pairwise agreement/division between labelled poll sets on shared questions (`pairs`), and each set's fraction of a question's valid responses (`shares`) |

## Multi-Agent Ensemble Triage Recipe

In production multi-agent workflows where discrete classification or triage decisions benefit from multi-model consensus rather than single-model variance, wire `grandjury` as your deterministic ballot box.

1. **Dispatch discrete rubric ballots.** Send the same structured question and offered `answers` (`["approve", "escalate", "reject"]`) to 3 to 5 independent seats across distinct model families.
2. **Normalize envelopes with confidence abstention.** Parse raw route envelopes through `grandjury::seats` into a version 1 `poll.json` file so seats with `confidence < 0.5` record `"abstained": true` automatically (and never emit `"abstained": false`).
3. **Gate automation on consensus, margin, and cost.** Run `grandjury gate poll.json --min-valid 3 --min-share 3/4 --require-accord --json` to exit `0` when the panel agrees and `3` when contested items must route to human review, then run `grandjury stadium poll.json` to inspect the jurors' exact `reason` lines attached to each option. Use `grandjury score` with an explicit answer key to benchmark accuracy and cost per correct verdict offline.
