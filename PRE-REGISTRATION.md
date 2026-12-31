# PRE-REGISTRATION — tapscript-resonance 0.1.0

Frozen before the first `cargo test`. Kill text is not retuned after this file is hashed.

The grammar document `docs/source/tapscript_resonance_spec.md` is the spec. This crate is a strict validator. Grammar section 4 engine fallbacks (ignore unknown attribute, clamp entropy, default resonance to `calm`) are out of scope and are refused here.

## Corpus (frozen)

Two fixtures, both attempted:

| Fixture | Expected |
|---|---|
| `tavern_argument.tapscript` | parses; tags `resonance=chaos`, `entropy=0.85`, `cadence=staccato` |
| `sample_input.tap` | refused; `UnknownResonance` on line 1; value `tension=high, cohesion=high` |

Parsed / fixtures: recorded after the run. A rejected fixture is data, not a dropped file.

## Clean accepts (frozen)

- `[resonance: tension]`, `[entropy: 0.85]`, `[cadence: staccato]`
- `[resonance: calm]`, `[entropy: 0.1]`, `[cadence: ambient]`
- boundary entropy `0.0` and `1.0`
- `resonance: melancholy`, `cadence: rubato`

## Kill battery

One kill per grammar violation class. A kill **holds** when the parser **refuses** the frozen input with the named error. A kill **fails** when the input is accepted.

| Kill | Input | Named error |
|---|---|---|
| K1 | `[resonance: joy]` | `UnknownResonance` |
| K2 | `[entropy: 1.01]` | `EntropyOutOfRange` |
| K3 | `[entropy: -0.1]` | `EntropyOutOfRange` |
| K4 | `[cadence: allegro]` | `UnknownCadence` |
| K5 | `[resonance tension]` | `MalformedTag` |
| K6 | `[resonance: tension` | `MalformedTag` |
| K7 | `[entropy: high]` | `InvalidEntropy` |
| K8 | `[tempo: fast]` | `UnknownAttribute` |
| K9 | `[resonance: ]` | `EmptyValue` |

Corpus kill: `sample_input.tap` must be refused with `UnknownResonance`.

## Out of scope (frozen)

- Resonance Engine runtime mapping (palette, jitter, clock)
- Clamping or defaulting invalid tags
- Full tapscript opcode execution
- Any claim that resonance labels measure emotion
