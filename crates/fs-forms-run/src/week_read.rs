//! The person's first day of the week (`fs.shell.week-start`) as the locale of a window: the READER of that setting.
//!
//! Pattern: Decorator (the locale in, the same locale with the choice hung on it out) over `Settings::get`; Null object (no settings,
//! no choice, a value that is no weekday: the locale stays and the region decides). The layers decide which value is effective
//! (program over person over the default `auto`); this file only reads it. The week is its own axis: nothing is derived from the
//! language, so `de` with `sun` is a German calendar that starts on Sunday.
//!
//! The date names of the window (`date_names`) honour the extension `-u-fw-<day>` of the locale, so the calendar grid
//! (`dates.first_weekday()`) and the date picker start the week where the person said.

use fs_components_words::{Locale, with_week_start};
use fs_settings::{Settings, ShellSettings, Value, WEEK_START};

/// The choice (`auto`, `mon` … `sun`) the settings hold for the first day of the week; `None` without settings or key.
#[must_use]
pub(crate) fn week_start_of(settings: Option<&Settings>) -> Option<String> {
    let key = ShellSettings::key(WEEK_START).ok()?;
    match settings?.get(&key)?.value {
        Value::Choice(id) => Some(id),
        _ => None,
    }
}

/// `locale` with the first weekday of `settings`; the locale as it is when nothing is chosen (`auto`) or there are no settings.
#[must_use]
pub(crate) fn with_week_of(locale: &Locale, settings: Option<&Settings>) -> Locale {
    match week_start_of(settings) {
        Some(choice) => with_week_start(locale, &choice),
        None => locale.clone(),
    }
}

#[cfg(test)]
#[path = "week_read_tests.rs"]
mod tests;
