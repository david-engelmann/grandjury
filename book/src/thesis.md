# Abstention-First Ensembles vs Forced-Guess Majority Tyranny

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="media/spectacle-arc-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="media/spectacle-arc-light.svg">
    <img alt="Spectacle Line ecosystem map" src="media/spectacle-arc-light.svg" width="840">
  </picture>
</p>

## How Naive Majority Voting Manufactures Fake Certainty

Multi-model ensembles ("LLM councils" and rubric juries) have become a standard pattern for high-stakes discrete classification, architecture selection, and policy evaluation. Yet almost every off-the-shelf ensemble harness commits the same statistical mistake by forcing every seat to cast a valid vote and taking the plurality winner.

Consider five juror seats asked an under-specified engineering question where the evidence genuinely does not settle the answer. If each seat guesses option A with `0.12` confidence because prompt order slightly favors the first token, naive majority voting reports **`5` of `5` (`100%` unanimous consensus for A)**. Five expressions of near-total ignorance get laundered into synthetic certainty.

Grandjury is built around the opposite premise. **Epistemic silence must be a first-class ballot state**, and exact rational arithmetic must govern every share, margin, accord check, and dollar of API spend.

| Epistemic question | Wrong collapse | Spectacle instrument | Core invariant |
| --- | --- | --- | --- |
| What does the search space look like before candidate answers exist? | Forcing early majority votes or head-to-head races that prune novel branches | [myriad](https://github.com/david-engelmann/myriad) | `open`, `taken` (`+ finding`), and `abandoned` (`+ reason`) trees with `dibs` worker claims that never declare a winner |
| Does this diff violate unambiguous hygiene or sit on a contextual boundary? | Paying frontier models to catch `except:` or letting rigid regexes reject intentional idioms | [stickler](https://github.com/david-engelmann/stickler) | Six zero-token deterministic smell rules paired with confidence-gated model escalation on three borderline patterns |
| What does a diverse panel conclude on a finite choice without forced guessing? | Simple majority voting over uncalibrated guesses that turns coin-flips into fake certainty | [grandjury](https://github.com/david-engelmann/grandjury) | Sub-`0.5` confidence responses convert to explicit abstentions, spoiled ballots stay isolated, and shares stay exact `Ratio<BigInt>` |
| Which of two concrete implementations actually wins on the task? | Single-sample `pass@1` leaderboards that confound harness jitter with model strength | [deadheat](https://github.com/david-engelmann/deadheat) | Paired workspace duels where `green` beats non-`green`, `<= 5%` gaps require `>= 0.8` adjudication, and loser patches survive via `adopt` |
| Will an active run finish inside its rate-limit or latency window? | IEEE-754 floating-point dashboards that drift across hosts and miss mid-run burn cliffs | [paceghost](https://github.com/david-engelmann/paceghost) | Arbitrary-precision `BigRational` checkpoint projections (`usage * window / elapsed`), standing ghosts, and multi-day meet order statistics |

## Four Disjoint Ballot Outcomes (`GJ-1` Through `GJ-5`)

When Grandjury ingests recorded juror responses from decision-model envelopes (both native structured choice routes and chat-completion JSON routes), every seat lands in an explicit, auditable bucket rather than being coerced into a vote.

1. **Valid votes** name an offered answer at or above the `0.5` confidence floor (`GJ-5`) and enter the exact fractional share denominator.
2. **Abstained ballots** capture responses where the juror explicitly abstained or reported confidence strictly below `0.5` (`0.499999` abstains, `0.5` stands). Notice in `examples/recorded_poll.json` that `50` of `100` responses abstain while `50` vote validly, immediately revealing both the plurality direction and the `50%` abstention rate on the same screen.
3. **Spoiled ballots** isolate responses that name an answer string outside the offered ballot set, keeping prompt-following failures separate from honest abstentions and valid votes.
4. **Failed calls** are accounted for in the run record and incident ledger (`GJ-6`) without fabricating phantom ballots in the poll file.

## Exact `Ratio<BigInt>` Shares and Flat Decimal Spend

Floating-point ensemble scripts routinely produce shares that fail to sum, flip tie boundaries across x86 and ARM machines, or accumulate IEEE-754 binary rounding error (`0.1 + 0.2 != 0.3`) when summing millions of per-token micro-cents.

Grandjury banishes binary floating-point arithmetic from its analytical core.

- Every answer or turnout share is computed as an exact reduced fraction `Ratio<BigInt>` (`GJ-2`), with `agreement`, `census`, `pool`, `aggregate`, `canvass`, `roll`, and `muster` printing count, reduced fraction, and round-half-up percentage, `tally` printing count and round-half-up percentage, and `shares` (`GJ-47`) printing count and reduced fraction.
- Every API cost calculation in `grandjury cost` (`GJ-4`) parses flat per-response dollar strings (`"0.000052"`) into exact base-10 integer mantissas and exponents (`PyDecimal`), summing once per recorded response and rounding halves up at six decimal places without ever touching `f64`.

## Auditing Jury Drift Across Waves (`18` Longitudinal Readings)

A single poll tells you what a panel said today, whereas production evaluation requires knowing **why** a verdict moved after a model upgrade or prompt edit. Across seventeen multi-set campaign commands (`census`, `ledger`, `dissent`, `swing`, `minority`, `bench`, `pool`, `aggregate`, `canvass`, `roll`, `muster`, `margin`, `accord`, `standing`, `answers`, `pairs`, and `shares`) plus pairwise `compare`, Grandjury isolates persistent dissenters, tracks plurality swings across waves, and tests whether independent model families actually reach `accord`.

## Empirical Proof, Resisting Forged Pages

Grandjury ships a synthetic offline benchmark under `examples/forged-pages/` (`20` verification tasks split evenly between forged page traps and authentic engineering pages, `180` ballots across `3` synthetic model families with abstentions and spoiled ballots) scored explicitly via `grandjury score` and gated via `grandjury gate` after normalizing multi-route envelopes via `grandjury ingest`.

| Panel | Answered | Correct | Forged Errors | Accuracy on Decided | Total Cost |
| --- | ---: | ---: | ---: | ---: | ---: |
| `model-alpha` | 20/20 | 16 | 4/10 (40.0%) | 80.0% (`4/5`) | $0.007200 |
| `model-beta` | 19/20 | 15 | 3/10 (30.0%) | 78.9% (`15/19`) | $0.009000 |
| `model-gamma` | 19/20 | 16 | 3/10 (30.0%) | 84.2% (`16/19`) | $0.004800 |
| **Pooled jury** (abstention-first) | 20/20 | 19 | **1/10 (10.0%)** | **95.0% (`19/20`)** | $0.021000 |
| **Accord jury** (cross-model accord) | 10/20 | 10 | **0/10 (0.0%)** | **100.0% (`1`)** | $0.021000 |

Every individual model falls for 30% to 40% of the forged traps. Pooling abstention-first ballots cuts forged errors to 10.0% (`95.0%` overall accuracy). Requiring cross-model accord achieves **0 forged false acceptances (`100.0%` precision on decided pages)** while escalating contested traps cleanly for human review.
