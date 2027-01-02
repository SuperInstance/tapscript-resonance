# Changelog

## 0.1.1 — 2027-01-01

Prose hygiene patch. No code change. Present-tense unpublished claims
are corrected to publication truth: `tapscript-resonance` 0.1.0 is live on crates.io.
Historical build-session measurements and dated HTTP 404 records stay.
`src/` and `tests/` are unchanged.

## 0.1.0 — 2026-12-31

- Strict parser for the tapscript resonance grammar v1.0 tags: `resonance`, `entropy`, `cadence`.
- Named errors for malformed tags, unknown attributes, unknown values, and out-of-range entropy.
- Canonical tag re-encoding and a SHA-256 digest of that encoding.
- Conformance corpus: `sample_input.tap` and `tavern_argument.tapscript`.
- Pre-registered malformed-tag kills.
- Zero third-party dependencies. MSRV 1.70. `publish = false` at the 0.1.0 session; subsequently published on crates.io.
