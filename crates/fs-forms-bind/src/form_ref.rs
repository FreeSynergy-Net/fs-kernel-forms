//! The text form of a [`FormRef`] (`name@H.N`, optionally `name@H.N.P`) and the check of its name. A form name is part of the id of
//! a window (`module-form/<provider>/<name>@H.N`), so it must be one word: no `/`, no `@`, no space, no control character, not empty.
//! The check is made where a name enters (`FormRef::parse`, `FormRef::checked`), once, with a code as the refusal (parse, don't validate).
//!
//! Pattern: Parse, don't validate – the text becomes a `FormRef` or a code; Value Object (`FormRef`) with the check inside.

use crate::coded::Coded;
use crate::forms::FormRef;

/// The code of a form reference that is not one (`form-ref-invalid{form, why}`); its sentence is in the locales.
pub const FORM_REF_INVALID: &str = "form-ref-invalid";

fn invalid(form: &str, why: &str) -> Coded {
    Coded::new(FORM_REF_INVALID)
        .with("form", form)
        .with("why", why)
}

/// Why a name is not a form name, or `None` when it is one.
fn flaw(name: &str) -> Option<&'static str> {
    if name.is_empty() {
        Some("empty")
    } else if name.contains('/') {
        Some("slash")
    } else if name.contains('@') {
        Some("at")
    } else if name.chars().any(char::is_whitespace) {
        Some("whitespace")
    } else if name.chars().any(char::is_control) {
        Some("control")
    } else {
        None
    }
}

impl FormRef {
    /// This reference when its name is one word.
    ///
    /// # Errors
    /// `form-ref-invalid{form, why}`: the name is empty, or holds `/`, `@`, whitespace or a control character.
    pub fn checked(self) -> Result<Self, Coded> {
        match flaw(&self.name) {
            Some(why) => Err(invalid(&self.name, why)),
            None => Ok(self),
        }
    }

    /// Reads `name@H.N` (a patch part `.P` is ignored: a module declares only the minor).
    ///
    /// # Errors
    /// `form-ref-invalid{form, why}`: no `@`, a version that is not two or three numbers, or a name that is not one word.
    pub fn parse(text: &str) -> Result<Self, Coded> {
        let (name, version) = text
            .rsplit_once('@')
            .ok_or_else(|| invalid(text, "no-version"))?;
        let mut numbers = version.split('.').map(|p| p.parse::<u32>().ok());
        let (Some(Some(major)), Some(Some(minor))) = (numbers.next(), numbers.next()) else {
            return Err(invalid(text, "version"));
        };
        let patch_ok = numbers.all(|p| p.is_some());
        if !patch_ok {
            return Err(invalid(text, "version"));
        }
        Self {
            name: name.to_owned(),
            major,
            minor,
        }
        .checked()
    }
}
