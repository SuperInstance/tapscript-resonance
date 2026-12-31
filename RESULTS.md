# RESULTS — tapscript-resonance 0.1.0

Measured on 2026-12-31 from `/home/proart/tmp/grok7-build/tapscript-resonance`.
Every rate is printed with its denominator.

The grammar document is the spec. This crate is a strict validator.

## Gates

| Gate | Result |
|---|---|
| `cargo test` (stable rustc 1.99.1) | 21/21 passed (5 unit, 15 integration, 1 doctest) |
| `cargo +1.70.0 test` | 21/21 passed (5 unit, 15 integration, 1 doctest) |
| `cargo clippy --all-targets -- -D warnings` | clean |
| `cargo fmt --check` | clean |
| `PRE-REGISTRATION.md` sha256 re-check | `b3a250e9ee7dbce34e82de573be8281ed5c984e3be6895861b2e0acb3ba3a527` matches `PRE-REGISTRATION.sha256` |

MSRV run used `CARGO_TARGET_DIR=target-msrv`. `Cargo.lock` was moved aside for the 1.70.0 invocation and restored afterward.

## Fixture corpus

| Fixture | Result | Reason |
|---|---|---|
| `tavern_argument.tapscript` | parsed | tags `chaos` / `0.85` / `staccato` |
| `sample_input.tap` | rejected | `UnknownResonance` at line 1: value `tension=high, cohesion=high` is not an allowed resonance type |

| Rate | Value |
|---|---|
| parsed / fixtures | 1/2 |
| rejected / fixtures | 1/2 |

The rejected fixture was recorded, not dropped.

Canonical tag digest for `tavern_argument.tapscript`: `d7e1e9e17ddf619fd9267850e372f9861b53e1438f6ee33df98d95d5af7ddd60`

## Kill battery

A kill holds when the parser refuses the frozen input with the named error.

| Kill | Input | Named error | Result |
|---|---|---|---|
| K1 | `[resonance: joy]` | UnknownResonance | REFUSED |
| K2 | `[entropy: 1.01]` | EntropyOutOfRange | REFUSED |
| K3 | `[entropy: -0.1]` | EntropyOutOfRange | REFUSED |
| K4 | `[cadence: allegro]` | UnknownCadence | REFUSED |
| K5 | `[resonance tension]` | MalformedTag | REFUSED |
| K6 | `[resonance: tension` | MalformedTag | REFUSED |
| K7 | `[entropy: high]` | InvalidEntropy | REFUSED |
| K8 | `[tempo: fast]` | UnknownAttribute | REFUSED |
| K9 | `[resonance: ]` | EmptyValue | REFUSED |

| Rate | Value |
|---|---|
| kills refused / kills registered | 9/9 |

Clean boundary tags `0.0`, `1.0`, `melancholy`, and `rubato` parsed.

## Limits

- Grammar section 4 engine fallbacks are not implemented. Invalid tags are refused.
- The parser does not execute tapscript opcodes.
- Resonance labels are grammar tokens. They are not treated as emotion measurements.
