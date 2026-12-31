# tapscript-resonance

A strict parser for the tapscript resonance grammar: the three metadata
tags `resonance`, `entropy`, and `cadence`.

The grammar document is the spec. This crate reads those tags, refuses
anything the grammar does not allow, and re-encodes accepted tags in a
canonical form. It does not run a Resonance Engine, and it does not
clamp or default invalid values.

## What a stranger can verify

```text
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

Those commands re-derive:

- that a well-formed tag block parses, re-encodes, and hashes the same
  way twice;
- that each frozen malformed tag is refused with a named error;
- that every shipped fixture is attempted, and that a rejected fixture
  is recorded with the reason rather than dropped.

```rust
use tapscript_resonance::{corpus_partition, parse_document};

let src = "[resonance: tension]\n[entropy: 0.85]\n[cadence: staccato]\n";
let doc = parse_document(src).expect("spec example parses");
assert_eq!(doc.tags.len(), 3);
assert_eq!(
    doc.canonical_tags(),
    "[resonance: tension]\n[entropy: 0.85]\n[cadence: staccato]\n"
);
assert_eq!(doc.digest_hex().len(), 64);

let (parsed, total) = corpus_partition();
assert_eq!((parsed, total), (1, 2));
```

## Grammar

Tag form: `[<attribute>: <value>]`

| Attribute | Allowed values |
|---|---|
| `resonance` | `tension`, `euphoria`, `chaos`, `calm`, `melancholy` |
| `entropy` | decimal float in `[0.0, 1.0]` |
| `cadence` | `staccato`, `legato`, `pulse`, `rubato`, `ambient` |

Entropy bands from the spec (`0.0–0.2`, `0.3–0.6`, `0.7–1.0`) are
reported on a successful parse. A value inside `[0.0, 1.0]` that sits
in a gap is still accepted and marked unbanded.

## Named errors

`MalformedTag`, `UnknownAttribute`, `UnknownResonance`, `UnknownCadence`,
`InvalidEntropy`, `EntropyOutOfRange`, `EmptyValue`.

Grammar section 4 describes Resonance Engine fallbacks: ignore an
unknown attribute, clamp entropy, default unknown resonance to `calm`.
This crate is a validator. It refuses those cases instead.

## Fixture corpus

Two local fixtures ship under `docs/source/`:

| Fixture | Result |
|---|---|
| `tavern_argument.tapscript` | parses: `chaos` / `0.85` / `staccato` |
| `sample_input.tap` | rejected: `UnknownResonance` because the value is `tension=high, cohesion=high`, which is not an allowed resonance type |

Parsed fixtures: **1/2**. The rejected file stays in the corpus.

## Provenance

`docs/source/` holds verbatim copies of:

- `tapscript_resonance_spec.md`
- `sample_input.tap`
- `tavern_argument.tapscript`

## License

MIT OR Apache-2.0.
