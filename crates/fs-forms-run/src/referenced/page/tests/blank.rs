//! The component below the page in the tests: draws nothing.
//!
//! Pattern: Null Object.

use super::*;

/// The component below: draws nothing.
pub(super) struct Blank;

impl Mounted for Blank {
    fn refresh(&self, _input: FormInput) {}
}

impl BlincMounted for Blank {
    fn build(&self, _width: f32, _height: f32) -> Div {
        div()
    }
}
