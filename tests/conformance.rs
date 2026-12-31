//! Fixture conformance and pre-registered malformed-tag kills.

use std::fs;
use std::path::PathBuf;
use tapscript_resonance::{
    corpus_partition, corpus_reports, parse_document, parse_tag_line, sha256_hex, Cadence,
    ParseError, Resonance, Tag,
};

fn crate_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read_source(name: &str) -> String {
    fs::read_to_string(crate_root().join("docs/source").join(name)).expect(name)
}

#[test]
fn preregistration_hash_matches_frozen_file() {
    let text = fs::read(crate_root().join("PRE-REGISTRATION.md")).expect("PRE-REGISTRATION.md");
    let recorded = fs::read_to_string(crate_root().join("PRE-REGISTRATION.sha256"))
        .expect("PRE-REGISTRATION.sha256");
    let recorded = recorded.split_whitespace().next().expect("hash token");
    assert_eq!(sha256_hex(&text), recorded);
}

#[test]
fn tavern_argument_parses() {
    let src = read_source("tavern_argument.tapscript");
    let doc = parse_document(&src).expect("tavern_argument.tapscript must parse");
    assert_eq!(doc.tags.len(), 3);
    assert_eq!(doc.tags[0], Tag::Resonance(Resonance::Chaos));
    match &doc.tags[1] {
        Tag::Entropy(e) => {
            assert_eq!(e.lexeme, "0.85");
            assert!((e.value - 0.85).abs() < 1e-12);
        }
        other => panic!("expected entropy, got {other:?}"),
    }
    assert_eq!(doc.tags[2], Tag::Cadence(Cadence::Staccato));
    assert_eq!(
        doc.canonical_tags(),
        "[resonance: chaos]\n[entropy: 0.85]\n[cadence: staccato]\n"
    );
}

#[test]
fn sample_input_tap_is_rejected_and_recorded() {
    let src = read_source("sample_input.tap");
    let err = parse_document(&src).expect_err("sample_input.tap must be refused");
    assert_eq!(err.name(), "UnknownResonance");
    assert_eq!(err.line(), 1);
    match err {
        ParseError::UnknownResonance { value, .. } => {
            assert_eq!(value, "tension=high, cohesion=high");
        }
        other => panic!("expected UnknownResonance, got {other:?}"),
    }
}

#[test]
fn corpus_partition_is_one_of_two() {
    assert_eq!(corpus_partition(), (1, 2));
    let reports = corpus_reports();
    assert_eq!(reports.len(), 2);
    assert!(!reports[0].parsed);
    assert_eq!(reports[0].name, "sample_input.tap");
    assert_eq!(reports[0].error_name, Some("UnknownResonance"));
    assert!(reports[1].parsed);
    assert_eq!(reports[1].name, "tavern_argument.tapscript");
}

#[test]
fn kill_unknown_resonance() {
    let err = parse_tag_line("[resonance: joy]", 1).unwrap_err();
    assert_eq!(err.name(), "UnknownResonance");
}

#[test]
fn kill_entropy_above_range() {
    let err = parse_tag_line("[entropy: 1.01]", 1).unwrap_err();
    assert_eq!(err.name(), "EntropyOutOfRange");
}

#[test]
fn kill_entropy_below_range() {
    let err = parse_tag_line("[entropy: -0.1]", 1).unwrap_err();
    assert_eq!(err.name(), "EntropyOutOfRange");
}

#[test]
fn kill_unknown_cadence() {
    let err = parse_tag_line("[cadence: allegro]", 1).unwrap_err();
    assert_eq!(err.name(), "UnknownCadence");
}

#[test]
fn kill_missing_colon() {
    let err = parse_tag_line("[resonance tension]", 1).unwrap_err();
    assert_eq!(err.name(), "MalformedTag");
}

#[test]
fn kill_unclosed_bracket() {
    let err = parse_tag_line("[resonance: tension", 1).unwrap_err();
    assert_eq!(err.name(), "MalformedTag");
}

#[test]
fn kill_entropy_not_a_float() {
    let err = parse_tag_line("[entropy: high]", 1).unwrap_err();
    assert_eq!(err.name(), "InvalidEntropy");
}

#[test]
fn kill_unknown_attribute() {
    let err = parse_tag_line("[tempo: fast]", 1).unwrap_err();
    assert_eq!(err.name(), "UnknownAttribute");
}

#[test]
fn kill_empty_value() {
    let err = parse_tag_line("[resonance: ]", 1).unwrap_err();
    assert_eq!(err.name(), "EmptyValue");
}

#[test]
fn clean_boundary_entropy_passes() {
    parse_tag_line("[entropy: 0.0]", 1).expect("0.0");
    parse_tag_line("[entropy: 1.0]", 1).expect("1.0");
    parse_tag_line("[resonance: melancholy]", 1).expect("melancholy");
    parse_tag_line("[cadence: rubato]", 1).expect("rubato");
}

#[test]
fn source_provenance_files_are_present() {
    for name in [
        "tapscript_resonance_spec.md",
        "sample_input.tap",
        "tavern_argument.tapscript",
    ] {
        let p = crate_root().join("docs/source").join(name);
        assert!(p.is_file(), "missing {}", p.display());
        assert!(!fs::read(&p).unwrap().is_empty());
    }
}
