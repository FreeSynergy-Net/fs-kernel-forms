//! The limits of a pane of a `split` frame, spelled in the `set` of the pane like the contract's other sizes: `min-width`,
//! `max-width`, `min-height`, `max-height` (a length) and `overflow` (what the pane does when it is narrower than its content).
//!
//! Only the spelling lives here (one parse, used by the load check and by the host); how a length turns into pixels is the host's.
//!
//! Pattern: Value Object (a length and an overflow word, each with its one parse).

/// A length in the units the contract already uses for its sizes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Length {
    /// Pixels.
    Px(f64),
    /// The font size of the frame.
    Em(f64),
    /// Percent of the frame along the divider.
    Percent(f64),
}

impl Length {
    /// Reads `16em`, `240px` or `30%`: a finite number, not negative, then one of the three units; `None` otherwise.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        let (number, make): (&str, fn(f64) -> Self) = if let Some(n) = text.strip_suffix("px") {
            (n, Self::Px)
        } else if let Some(n) = text.strip_suffix("em") {
            (n, Self::Em)
        } else {
            (text.strip_suffix('%')?, Self::Percent)
        };
        let value: f64 = number.trim().parse().ok()?;
        (value.is_finite() && value >= 0.0).then(|| make(value))
    }

    /// The length in pixels, where one em is `em` pixels and one hundred percent is `whole` pixels.
    #[must_use]
    pub fn pixels(self, em: f64, whole: f64) -> f64 {
        match self {
            Self::Px(n) => n,
            Self::Em(n) => n * em,
            Self::Percent(n) => n / 100.0 * whole,
        }
    }
}

/// What a pane does when it is narrower than its own content (the CSS words).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overflow {
    /// A scrollbar where the content does not fit (the default).
    Auto,
    /// A scrollbar always.
    Scroll,
    /// The content is cut.
    Hidden,
    /// The content paints beyond the pane: refused beside a neighbour.
    Visible,
}

impl Overflow {
    /// Reads `auto`, `scroll`, `hidden` or `visible`.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        match word {
            "auto" => Some(Self::Auto),
            "scroll" => Some(Self::Scroll),
            "hidden" => Some(Self::Hidden),
            "visible" => Some(Self::Visible),
            _ => None,
        }
    }
}

/// The names of the five attributes of a pane limit.
pub const PANE_LIMIT_NAMES: [&str; 5] = [
    "min-width",
    "max-width",
    "min-height",
    "max-height",
    "overflow",
];
