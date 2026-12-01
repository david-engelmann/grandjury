# Examples

Every file here is synthetic and written for this repo. The JSON files are recorded polls, price tables and poll sets, and each `*-golden.txt` file is the exact output one grandjury command prints over them, committed so the readings can be checked byte for byte. Every reading runs offline over these files and makes no live call.

## Run it

From the root of a clone, build the binary and print the tally of the recorded poll.

```sh
cargo build --release
./target/release/grandjury tally examples/recorded_poll.json
```

```text
question, Should the village library open on Sunday mornings?
responses, 100
valid, 50
spoiled, 0
abstained, 50
open on Sundays, 50, 100.0%
stay closed on Sundays, 0, 0.0%
```

Then rerun every committed reading and compare it with its golden file.

```sh
bash examples/verify.sh
```

```text
ok   examples/stadium-golden.txt
ok   examples/cost-golden.txt
...
ok   examples/shares-golden.txt
25 checked, 0 failed
```

The script exits 0 when every reading matches, 1 when any reading differs or any command fails, and 2 when it finds no binary. Set `GRANDJURY` to check a binary built somewhere else.

## Inputs

| Path | What it holds |
| --- | --- |
| [recorded_poll.json](recorded_poll.json) | One question, the village library on Sunday mornings, with 100 recorded responses |
| [pilot_poll.json](pilot_poll.json) | The same question with 10 recorded responses |
| [full_poll.json](full_poll.json) | The post office counter question with 8 recorded responses |
| [constructed-pool.json](constructed-pool.json) | A small constructed poll on the night market gate, 5 responses |
| [prices.json](prices.json), [pilot-prices.json](pilot-prices.json), [full-prices.json](full-prices.json) | Price tables for the cost reading |
| [pilot/](pilot/) | The pilot set, 12 polls, their questions, raw envelopes, run record and incident file |
| [full/](full/) | The full set, 40 polls with the same supporting files |
| [wave/](wave/) | The second wave over the pilot questions, 12 polls, envelopes, run record and incident file |
| [resampled/](resampled/) | 12 resampled polls over the pilot questions |

A set directory holds `poll-01.json`, `poll-02.json` and on in question order. [FORMATS.md](../FORMATS.md) states the rules every input follows.

## Golden outputs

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

The seventeen set readings take label and directory pairs, and each golden is that command over the three recorded sets in the order pilot, full, wave. So `census-golden.txt` is the output of the following command.

```sh
grandjury census pilot examples/pilot full examples/full wave examples/wave
```

The same form gives `accord`, `aggregate`, `answers`, `bench`, `canvass`, `census`, `dissent`, `ledger`, `margin`, `minority`, `muster`, `pairs`, `pool`, `roll`, `shares`, `standing` and `swing`, each in its own `<command>-golden.txt`.

The [guide](../docs/GUIDE.md) walks through what each command reads, and `grandjury --help` lists them all.
