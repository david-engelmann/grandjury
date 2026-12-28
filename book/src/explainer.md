# Why a recorded jury, an explainer

This page walks through the problem grandjury solves, the mechanism, and results you can reproduce with the commands shown. Every output block was captured by running the command in a clone at this commit. Nothing here is estimated.

## The problem

A question put to several models, or to the same model several times, comes back as a pile of answers. Some answers pick an option, some abstain, and some name an option nobody offered. Reading that pile by eye does not scale, and a script that counts the easy cases tends to drop the awkward ones without saying so.

## Why it matters now

Teams use model panels as judges and as second opinions. The count is only worth quoting if the record behind it can be checked later. That needs the abstentions and the malformed answers kept in view, and it needs the same file to print the same lines on every machine.

## The mechanism

A poll file holds one question, the answers offered, and one recorded response per juror. Each response holds the answer chosen and a one line reason, and marks an abstention. Grandjury loads the file whole or not at all, then prints a reading over it. Nothing is sampled, nothing calls a model, and nothing is written back.

## Result 1, the tally keeps abstentions in the count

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

The poll recorded 100 responses. Fifty chose an answer and fifty abstained, so the tally reports `valid, 50` and `abstained, 50` and does not fold the abstentions into either option. A smaller poll shows a split result.

```sh
./target/release/grandjury tally examples/full_poll.json
```

```text
question, Should the post office counter open an hour earlier on market days?
responses, 8
valid, 3
spoiled, 0
abstained, 5
open an hour earlier, 2, 66.7%
keep the current hours, 1, 33.3%
```

## Result 2, every juror's reason stays attached

The stadium reading draws the tally as a bar chart and then lists each juror's one line reason. Its first lines over the recorded poll are below, and the reading runs to 108 lines in all.

```sh
./target/release/grandjury stadium examples/recorded_poll.json
```

```text
question, Should the village library open on Sunday mornings?
responses, 100
open on Sundays |########################################| 50, 100.0%
stay closed on Sundays || 0, 0.0%
```

## Result 3, models are read apart

The compare reading sets two recorded waves side by side and reports each model route on its own. For the first question in the pilot and wave sets, one route abstained on all 5 of its responses in each wave and the other abstained on none, which a pooled count would blur. The first lines are below.

```sh
./target/release/grandjury compare examples/pilot examples/wave
```

```text
question, Should the village library open on Sunday mornings?
jury, jev-1.13.0
first wave, recorded 5, valid 0, abstained 5, spoiled 0
  open on Sundays, 0, 0, 0.0%
  stay closed on Sundays, 0, 0, 0.0%
plurality, first wave, none
second wave, recorded 5, valid 0, abstained 5, spoiled 0
  open on Sundays, 0, 0, 0.0%
  stay closed on Sundays, 0, 0, 0.0%
plurality, second wave, none
movement, jev-1.13.0, not counted
jury, openai/gpt-6-luna
first wave, recorded 5, valid 5, abstained 0, spoiled 0
  open on Sundays, 5, 1, 100.0%
  stay closed on Sundays, 0, 0, 0.0%
plurality, first wave, open on Sundays
```

## Result 4, a malformed poll is refused whole, with every defect listed

```sh
bad_poll="$(mktemp)"
cat > "$bad_poll" <<'EOF'
{"question": "Open on Sundays?", "answers": ["yes", "no", "yes"], "responses": [{"juror": "a", "model": "m", "answer": "yes", "reason": "x"}, {"juror": "b", "model": "m", "answer": "no"}]}
EOF
./target/release/grandjury tally "$bad_poll"
echo "exit=$?"
rm -f "$bad_poll"
```

```text
invalid poll
defect duplicate answer yes
defect response 1 is missing field reason
exit=1
```

The loader reports both defects in one pass and prints no tally.

## Result 5, spend is reported only where a price is stated

```sh
./target/release/grandjury cost examples/recorded_poll.json examples/prices.json
```

```text
question, Should the village library open on Sunday mornings?
responses, 100
priced, 50 responses, 0.002600 dollars
unpriced, 50 responses
unpriced model, jev-1.13.0, 50 responses
```

The price table covers one route, so the other route's 50 responses are reported as unpriced and are not guessed.

## Result 6, the same file prints the same lines

```sh
./target/release/grandjury tally examples/recorded_poll.json | (shasum -a 256 2>/dev/null || sha256sum)
./target/release/grandjury tally examples/recorded_poll.json | (shasum -a 256 2>/dev/null || sha256sum)
```

Both runs printed the same digest on the machine used for this page, `d6588b8915afb07efce53a053a2d4a53a6c49d7d294e2bc39b18044f7c442486`. The committed golden files extend the same check to every reading, and `bash examples/verify.sh` reruns all of them.

## Footprint

The release binary measures `928.0 KiB` (`950,288` bytes) in [performance.md](performance.md), built with `cargo build --release --locked` on Apple silicon. Size varies with toolchain and platform. See [performance.md](performance.md) for the benchmark reading.

## What grandjury does not do

- It does not call a model or any network service.
- It does not run an investigation or sample new answers. It reads answers already recorded.
- It does not edit the poll files it reads.

## Where to go next

- [guide.md](guide.md) for install routes and every command.
- [examples/README.md](https://github.com/david-engelmann/grandjury/blob/main/examples/README.md) for each recorded input and the command behind each golden file.
- [formats.md](formats.md) for the poll file format.
- [architecture.md](architecture.md) for the processing stages.
