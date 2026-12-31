//! Strict parser for tapscript resonance / entropy / cadence tags.
//!
//! Grammar v1.0 is the spec. This crate refuses grammar violations with
//! named errors. It does not clamp entropy or default an unknown
//! resonance type.

#![forbid(unsafe_code)]
#![doc = include_str!("../README.md")]

mod error;
mod parse;
mod sha;
mod tag;

pub use error::ParseError;
pub use parse::{parse_document, parse_tag_line, Document};
pub use sha::{hex, sha256, sha256_hex};
pub use tag::{Cadence, Entropy, EntropyBand, Resonance, Tag};

/// Outcome of parsing one corpus fixture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FixtureReport {
    pub name: &'static str,
    pub parsed: bool,
    pub error_name: Option<&'static str>,
    pub detail: String,
}

/// Parse the two local conformance fixtures shipped under `docs/source`.
pub fn corpus_reports() -> Vec<FixtureReport> {
    let fixtures: [(&str, &str); 2] = [
        (
            "sample_input.tap",
            include_str!("../docs/source/sample_input.tap"),
        ),
        (
            "tavern_argument.tapscript",
            include_str!("../docs/source/tavern_argument.tapscript"),
        ),
    ];
    fixtures
        .into_iter()
        .map(|(name, src)| match parse_document(src) {
            Ok(doc) => FixtureReport {
                name,
                parsed: true,
                error_name: None,
                detail: format!("tags={} digest={}", doc.tags.len(), doc.digest_hex()),
            },
            Err(err) => FixtureReport {
                name,
                parsed: false,
                error_name: Some(err.name()),
                detail: err.to_string(),
            },
        })
        .collect()
}

/// `(parsed, total)` for the shipped corpus.
pub fn corpus_partition() -> (usize, usize) {
    let reports = corpus_reports();
    let parsed = reports.iter().filter(|r| r.parsed).count();
    (parsed, reports.len())
}
