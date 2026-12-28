# Examples

Every file in this directory is synthetic and written for this repository. The JSON inputs hold recorded polls, decimal price tables, and multi-wave poll sets, and each `*-golden.txt` file holds the exact deterministic output printed by `grandjury`.

## Verify every committed golden output

Build the release binary from the root of a clone and run `examples/verify.sh` to rerun all twenty-six committed golden checks byte for byte.

```sh
cargo build --release --bin grandjury
bash examples/verify.sh
```

```text
26 checked, 0 failed
```

The script exits with status `0` when all twenty-six outputs match, status `1` when any output differs, and status `2` when an explicit `GRANDJURY=/path/to/grandjury` override is not executable or building `grandjury` fails.

## Shipped inputs

| Path | What it holds |
| --- | --- |
| [forged-pages/](forged-pages/) | Synthetic Forged Pages benchmark with `20` verification polls (`10` forged traps, `10` authentic pages), `answer-key.json`, `prices.json`, `sample-question.json`, and multi-route `sample-envelopes/` |
| [recorded_poll.json](recorded_poll.json) | Village library Sunday-opening poll with `100` recorded responses (`50` valid, `50` abstained) |
| [pilot_poll.json](pilot_poll.json) and [full_poll.json](full_poll.json) | Single-question polls with `10` and `8` recorded juror responses |
| [constructed-pool.json](constructed-pool.json) | Compact five-response poll exercising pooled plurality rules |
| [prices.json](prices.json), [pilot-prices.json](pilot-prices.json), [full-prices.json](full-prices.json) | Flat per-response decimal price tables for `grandjury cost` |
| [pilot/](pilot/), [full/](full/), [wave/](wave/), [resampled/](resampled/) | Sequential `poll-01.json`, `poll-02.json`, ... set directories (`12`, `40`, `12`, and `12` polls) with questions and run records |

## Golden output mapping

| Golden file | Command |
| --- | --- |
| [stadium-golden.txt](stadium-golden.txt) | `grandjury stadium examples/recorded_poll.json` |
| [cost-golden.txt](cost-golden.txt) | `grandjury cost examples/recorded_poll.json examples/prices.json` |
| [pilot-stadium-golden.txt](pilot-stadium-golden.txt) | `grandjury stadium examples/pilot_poll.json` |
| [pilot-cost-golden.txt](pilot-cost-golden.txt) | `grandjury cost examples/pilot_poll.json examples/prices.json` |
| [full-stadium-golden.txt](full-stadium-golden.txt) | `grandjury stadium examples/full_poll.json` |
| [full-cost-golden.txt](full-cost-golden.txt) | `grandjury cost examples/full_poll.json examples/full-prices.json` |
| [full-agreement-golden.txt](full-agreement-golden.txt) | `grandjury agreement examples/full/poll-*.json` |
| [wave-comparison-golden.txt](wave-comparison-golden.txt) | `grandjury compare examples/pilot examples/wave` |
| [forged-pages-score-golden.txt](forged-pages-score-golden.txt) | `grandjury score examples/forged-pages examples/forged-pages/answer-key.json --prices examples/forged-pages/prices.json` |

The seventeen multi-set readings (`accord`, `aggregate`, `answers`, `bench`, `canvass`, `census`, `dissent`, `ledger`, `margin`, `minority`, `muster`, `pairs`, `pool`, `roll`, `shares`, `standing`, and `swing`) each produce `<command>-golden.txt` when invoked with `pilot examples/pilot full examples/full wave examples/wave`. See [FORMATS.md](../FORMATS.md) for the normative version 1 schemas.
