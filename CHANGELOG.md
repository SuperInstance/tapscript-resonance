# Changelog

## 0.1.0 — 2026-12-31

- Strict parser for the tapscript resonance grammar v1.0 tags: `resonance`, `entropy`, `cadence`.
- Named errors for malformed tags, unknown attributes, unknown values, and out-of-range entropy.
- Canonical tag re-encoding and a SHA-256 digest of that encoding.
- Conformance corpus: `sample_input.tap` and `tavern_argument.tapscript`.
- Pre-registered malformed-tag kills.
- Zero third-party dependencies. MSRV 1.70. `publish = false`.
