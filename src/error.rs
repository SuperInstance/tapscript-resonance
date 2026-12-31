//! Named parse errors. A grammar violation is refused; it is never clamped
//! or rewritten into a default value.

use std::fmt;

/// Why a tag or document was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseError {
    /// Line starts a tag but does not match `[<attribute>: <value>]`.
    MalformedTag { line: usize, text: String },
    /// Attribute is not `resonance`, `entropy`, or `cadence`.
    UnknownAttribute { line: usize, attribute: String },
    /// `resonance` value is not one of the five allowed types.
    UnknownResonance { line: usize, value: String },
    /// `cadence` value is not one of the five allowed tempos.
    UnknownCadence { line: usize, value: String },
    /// `entropy` value is not a finite decimal float.
    InvalidEntropy { line: usize, value: String },
    /// `entropy` is a float outside `[0.0, 1.0]`.
    EntropyOutOfRange { line: usize, value: String },
    /// Tag value is empty after the colon.
    EmptyValue { line: usize, attribute: String },
}

impl ParseError {
    /// Stable error name used in reports and kill tables.
    pub fn name(&self) -> &'static str {
        match self {
            ParseError::MalformedTag { .. } => "MalformedTag",
            ParseError::UnknownAttribute { .. } => "UnknownAttribute",
            ParseError::UnknownResonance { .. } => "UnknownResonance",
            ParseError::UnknownCadence { .. } => "UnknownCadence",
            ParseError::InvalidEntropy { .. } => "InvalidEntropy",
            ParseError::EntropyOutOfRange { .. } => "EntropyOutOfRange",
            ParseError::EmptyValue { .. } => "EmptyValue",
        }
    }

    /// 1-based line number.
    pub fn line(&self) -> usize {
        match self {
            ParseError::MalformedTag { line, .. }
            | ParseError::UnknownAttribute { line, .. }
            | ParseError::UnknownResonance { line, .. }
            | ParseError::UnknownCadence { line, .. }
            | ParseError::InvalidEntropy { line, .. }
            | ParseError::EntropyOutOfRange { line, .. }
            | ParseError::EmptyValue { line, .. } => *line,
        }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::MalformedTag { line, text } => {
                write!(f, "MalformedTag at line {line}: {text}")
            }
            ParseError::UnknownAttribute { line, attribute } => {
                write!(f, "UnknownAttribute at line {line}: {attribute}")
            }
            ParseError::UnknownResonance { line, value } => {
                write!(f, "UnknownResonance at line {line}: {value}")
            }
            ParseError::UnknownCadence { line, value } => {
                write!(f, "UnknownCadence at line {line}: {value}")
            }
            ParseError::InvalidEntropy { line, value } => {
                write!(f, "InvalidEntropy at line {line}: {value}")
            }
            ParseError::EntropyOutOfRange { line, value } => {
                write!(f, "EntropyOutOfRange at line {line}: {value}")
            }
            ParseError::EmptyValue { line, attribute } => {
                write!(f, "EmptyValue at line {line}: {attribute}")
            }
        }
    }
}

impl std::error::Error for ParseError {}
