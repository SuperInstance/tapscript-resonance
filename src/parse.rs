//! Strict document parser for tapscript resonance tags.

use crate::error::ParseError;
use crate::sha::sha256_hex;
use crate::tag::{Cadence, Entropy, Resonance, Tag};

/// A parsed tapscript document.
#[derive(Clone, Debug, PartialEq)]
pub struct Document {
    pub tags: Vec<Tag>,
    pub body: Vec<String>,
}

impl Document {
    /// Canonical tag block: one canonical tag per line, trailing newline
    /// if any tag is present. Body lines are not part of this encoding.
    pub fn canonical_tags(&self) -> String {
        let mut out = String::new();
        for tag in &self.tags {
            out.push_str(&tag.canonical());
            out.push('\n');
        }
        out
    }

    /// SHA-256 hex of `canonical_tags`.
    pub fn digest_hex(&self) -> String {
        sha256_hex(self.canonical_tags().as_bytes())
    }
}

/// Parse a full document. The first grammar violation is returned.
pub fn parse_document(input: &str) -> Result<Document, ParseError> {
    let mut tags = Vec::new();
    let mut body = Vec::new();
    for (idx, raw) in input.lines().enumerate() {
        let line_no = idx + 1;
        let line = raw.trim();
        if line.is_empty() {
            body.push(raw.to_string());
            continue;
        }
        if line.starts_with('[') {
            tags.push(parse_tag_line(line, line_no)?);
        } else {
            body.push(raw.to_string());
        }
    }
    Ok(Document { tags, body })
}

/// Parse one tag line. `line` must already be trimmed.
pub fn parse_tag_line(line: &str, line_no: usize) -> Result<Tag, ParseError> {
    if !line.starts_with('[') || !line.ends_with(']') {
        return Err(ParseError::MalformedTag {
            line: line_no,
            text: line.to_string(),
        });
    }
    let inner = &line[1..line.len() - 1];
    let colon = inner.find(':').ok_or_else(|| ParseError::MalformedTag {
        line: line_no,
        text: line.to_string(),
    })?;
    let attribute = inner[..colon].trim();
    let value = inner[colon + 1..].trim();
    if attribute.is_empty() {
        return Err(ParseError::MalformedTag {
            line: line_no,
            text: line.to_string(),
        });
    }
    if value.is_empty() {
        return Err(ParseError::EmptyValue {
            line: line_no,
            attribute: attribute.to_string(),
        });
    }
    match attribute {
        "resonance" => match Resonance::parse(value) {
            Some(r) => Ok(Tag::Resonance(r)),
            None => Err(ParseError::UnknownResonance {
                line: line_no,
                value: value.to_string(),
            }),
        },
        "cadence" => match Cadence::parse(value) {
            Some(c) => Ok(Tag::Cadence(c)),
            None => Err(ParseError::UnknownCadence {
                line: line_no,
                value: value.to_string(),
            }),
        },
        "entropy" => parse_entropy(value, line_no),
        other => Err(ParseError::UnknownAttribute {
            line: line_no,
            attribute: other.to_string(),
        }),
    }
}

fn parse_entropy(value: &str, line_no: usize) -> Result<Tag, ParseError> {
    if !is_decimal_lexeme(value) {
        return Err(ParseError::InvalidEntropy {
            line: line_no,
            value: value.to_string(),
        });
    }
    let parsed: f64 = value.parse().map_err(|_| ParseError::InvalidEntropy {
        line: line_no,
        value: value.to_string(),
    })?;
    if !parsed.is_finite() {
        return Err(ParseError::InvalidEntropy {
            line: line_no,
            value: value.to_string(),
        });
    }
    if !(0.0..=1.0).contains(&parsed) {
        return Err(ParseError::EntropyOutOfRange {
            line: line_no,
            value: value.to_string(),
        });
    }
    Ok(Tag::Entropy(Entropy {
        lexeme: value.to_string(),
        value: parsed,
        band: Entropy::band_of(parsed),
    }))
}

/// Decimal lexeme: optional leading minus, digits, optional fraction.
/// `nan` / `inf` / scientific notation are refused as InvalidEntropy.
fn is_decimal_lexeme(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.is_empty() {
        return false;
    }
    let mut i = 0;
    if bytes[0] == b'-' {
        i = 1;
        if i == bytes.len() {
            return false;
        }
    }
    let mut saw_digit = false;
    let mut saw_dot = false;
    while i < bytes.len() {
        match bytes[i] {
            b'0'..=b'9' => saw_digit = true,
            b'.' if !saw_dot => saw_dot = true,
            _ => return false,
        }
        i += 1;
    }
    saw_digit
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tag::EntropyBand;

    #[test]
    fn parses_spec_example_high_tension() {
        let src = "[resonance: tension]\n[entropy: 0.85]\n[cadence: staccato]\n";
        let doc = parse_document(src).expect("parse");
        assert_eq!(doc.tags.len(), 3);
        assert_eq!(
            doc.canonical_tags(),
            "[resonance: tension]\n[entropy: 0.85]\n[cadence: staccato]\n"
        );
        match &doc.tags[1] {
            Tag::Entropy(e) => {
                assert_eq!(e.band, EntropyBand::Volatile);
                assert_eq!(e.lexeme, "0.85");
            }
            other => panic!("expected entropy, got {other:?}"),
        }
    }

    #[test]
    fn parses_spec_example_ambient_calm() {
        let src = "[resonance: calm]\n[entropy: 0.1]\n[cadence: ambient]\n";
        let doc = parse_document(src).expect("parse");
        match &doc.tags[1] {
            Tag::Entropy(e) => assert_eq!(e.band, EntropyBand::Structured),
            other => panic!("expected entropy, got {other:?}"),
        }
    }

    #[test]
    fn digest_is_stable() {
        let src = "[resonance: chaos]\n[entropy: 0.85]\n[cadence: staccato]\n";
        let a = parse_document(src).unwrap();
        let b = parse_document(src).unwrap();
        assert_eq!(a.digest_hex(), b.digest_hex());
        assert_eq!(a.digest_hex().len(), 64);
    }
}
