//! Typed tags from grammar v1.0 sections 1.1 and 1.2.

/// Allowed `resonance` values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resonance {
    Tension,
    Euphoria,
    Chaos,
    Calm,
    Melancholy,
}

impl Resonance {
    pub fn as_str(self) -> &'static str {
        match self {
            Resonance::Tension => "tension",
            Resonance::Euphoria => "euphoria",
            Resonance::Chaos => "chaos",
            Resonance::Calm => "calm",
            Resonance::Melancholy => "melancholy",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "tension" => Some(Resonance::Tension),
            "euphoria" => Some(Resonance::Euphoria),
            "chaos" => Some(Resonance::Chaos),
            "calm" => Some(Resonance::Calm),
            "melancholy" => Some(Resonance::Melancholy),
            _ => None,
        }
    }
}

/// Allowed `cadence` values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cadence {
    Staccato,
    Legato,
    Pulse,
    Rubato,
    Ambient,
}

impl Cadence {
    pub fn as_str(self) -> &'static str {
        match self {
            Cadence::Staccato => "staccato",
            Cadence::Legato => "legato",
            Cadence::Pulse => "pulse",
            Cadence::Rubato => "rubato",
            Cadence::Ambient => "ambient",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "staccato" => Some(Cadence::Staccato),
            "legato" => Some(Cadence::Legato),
            "pulse" => Some(Cadence::Pulse),
            "rubato" => Some(Cadence::Rubato),
            "ambient" => Some(Cadence::Ambient),
            _ => None,
        }
    }
}

/// Descriptive entropy bands from grammar section 1.2.B.
/// Values inside `[0.0, 1.0]` that fall in a gap (`0.2 < x < 0.3` or
/// `0.6 < x < 0.7`) are `Unbanded`. The range check is the hard rule;
/// the bands do not reject.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntropyBand {
    Structured,
    Balanced,
    Volatile,
    Unbanded,
}

/// Parsed entropy: original lexeme plus numeric value.
#[derive(Clone, Debug, PartialEq)]
pub struct Entropy {
    pub lexeme: String,
    pub value: f64,
    pub band: EntropyBand,
}

impl Entropy {
    pub fn band_of(value: f64) -> EntropyBand {
        if (0.0..=0.2).contains(&value) {
            EntropyBand::Structured
        } else if (0.3..=0.6).contains(&value) {
            EntropyBand::Balanced
        } else if (0.7..=1.0).contains(&value) {
            EntropyBand::Volatile
        } else {
            EntropyBand::Unbanded
        }
    }
}

/// One parsed resonance-grammar tag.
#[derive(Clone, Debug, PartialEq)]
pub enum Tag {
    Resonance(Resonance),
    Entropy(Entropy),
    Cadence(Cadence),
}

impl Tag {
    /// Canonical re-encoding: `[attribute: value]` with a single space
    /// after the colon. Entropy keeps the accepted lexeme.
    pub fn canonical(&self) -> String {
        match self {
            Tag::Resonance(r) => format!("[resonance: {}]", r.as_str()),
            Tag::Entropy(e) => format!("[entropy: {}]", e.lexeme),
            Tag::Cadence(c) => format!("[cadence: {}]", c.as_str()),
        }
    }
}
