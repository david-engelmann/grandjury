# Recording the terminal demo

<p align="center">
  <img alt="grandjury recorded terminal session" src="media/money-shot.gif" width="840">
</p>

The animation at [media/money-shot.gif](media/money-shot.gif) is rendered directly from [demo.cast](https://github.com/david-engelmann/grandjury/blob/main/docs/media/demo.cast), a headless recording of [demo-session.sh](https://github.com/david-engelmann/grandjury/blob/main/docs/media/demo-session.sh) running the compiled `grandjury` binary over the synthetic fixtures under `examples/`. Every report line in the frame was printed by `grandjury` during the recording. Nothing in the output is composed by hand.

The session runs three commands.

| Command | What it shows |
| --- | --- |
| `grandjury score examples/forged-pages examples/forged-pages/answer-key.json --prices examples/forged-pages/prices.json` | Forged Pages benchmark showing abstention-first pooled and accord juries cutting forged errors from 30% to 10% and 0% |
| `grandjury gate examples/forged-pages/poll-09.json --min-valid 6 --min-share 3/4 --require-accord` | Exact-rational CI policy gate returning exit `0` when cross-model accord holds |
| `grandjury tally examples/recorded_poll.json --json` | Machine-readable exact rational JSON output with abstentions kept disjoint |

## Tools

The capture uses `asciinema` (`3.2` or newer) and `agg` (`1.8` or newer), both available via Homebrew (`brew install asciinema agg`) or Cargo.

## Record and render

Run these commands from the root of a clone. The recording executes under `env -i` with a minimal `PATH` so no prompt, user name, or host path from the recording machine ever enters `demo.cast`.

```sh
cargo build --release --bin grandjury
TERM=xterm-256color asciinema rec --headless --overwrite --window-size 110x26 --capture-env TERM --idle-time-limit 4 --title "grandjury demo" -c 'env -i TERM=xterm-256color PATH="$PWD/target/release:/usr/bin:/bin" bash docs/media/demo-session.sh' docs/media/demo.cast
agg --quiet --theme github-dark --font-size 14 --last-frame-duration 4 docs/media/demo.cast docs/media/money-shot.gif
cp docs/media/money-shot.gif book/src/media/money-shot.gif
```

To replay the session directly inside a terminal instead of viewing the GIF, run `asciinema play docs/media/demo.cast`.
