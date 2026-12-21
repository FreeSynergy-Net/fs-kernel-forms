//! The overlays of a window (`fs_components_core::overlays::Overlays`, the Blinc one of `fs-components-app`): the context menu of a row, the
//! dialog of a command with fields or a confirmation, the toast with "Undo". One per window, shared by every place (at most one overlay is
//! open). The host gives it its words (`host.refused.<code>`, and the ids of before `menu.refused.<code>` and `reason.<code>` = the host's `host-reason-<code>`, `menu.done.<entry>` =
//! the word of the action and "done", `toast.undo`), the look of the dialog (the style of the window), "Undo" (the standard command
//! `app.undo` through the records) and, with every drawing, the time for the toasts.
//!
//! Pattern: Factory (the window's `BlincOverlays` made once from what the window knows); the words are a Strategy over keys.

use std::sync::Arc;

use fs_components_app::{AskEnv, AskWords, BlincOverlays};
use fs_components_core::overlays::Overlays as _;
use fs_components_fields::Look;
use fs_components_form::secret::SecretSink;
use fs_components_mf2::Mf2Texts;
use fs_components_styles::StyleId;
use fs_components_words::{DateNames, Locale, Localized};

use crate::after_write::AfterWrite;
use crate::choice_records::RecordChoices;
use crate::module_form::ModuleSaid;
use crate::records::Records;
use crate::view::ActionView;

/// The refusal codes the host has a sentence for: the ids `host-reason-<code>` of its word files (the ids are the data), without the
/// general fallbacks (`refusal_id::FALLBACK_CODES`); any other code is shown as itself.
pub(crate) fn codes() -> Vec<String> {
    crate::words::ids_with_prefix("host-reason-")
        .into_iter()
        .filter_map(|id| id.strip_prefix("host-reason-"))
        .filter(|code| !crate::refusal_id::FALLBACK_CODES.contains(code))
        .map(str::to_owned)
        .collect()
}

/// The sentences of the host's refusal codes as `host.refused.<code>` (and `reason.<code>`), for the words of a window: a component asks for its own
/// `<component>.refused.<code>`, and a code it has no word for is answered from these (`place_words`).
pub(crate) fn reasons(texts: &Mf2Texts) -> impl Iterator<Item = (String, String)> + '_ {
    codes().into_iter().flat_map(|code| {
        let said = texts.plain(&format!("host-reason-{code}"));
        // the host's own id, and the one of before (still answered)
        [
            (crate::refusal_id::text_id(&code), said.clone()),
            (format!("reason.{code}"), said),
        ]
    })
}

/// The host's sentence for the refusal `code`; `None` = it has none.
pub(crate) fn reason(texts: &Mf2Texts, code: &str) -> Option<String> {
    codes()
        .iter()
        .any(|c| c == code)
        .then(|| texts.plain(&format!("host-reason-{code}")))
}

/// What a dialog or a toast says for the refusal id `key` (`reason.<code>`, `host.refused.<code>` ...): the sentence of
/// [`ModuleSaid::refusal`] (host, module, general), never the code. `None` = `key` names no code (a ready sentence stays as it is).
fn refusal(texts: &Mf2Texts, locale: &Locale, module: &ModuleSaid, key: &str) -> Option<String> {
    let code = crate::refusal_id::code_in(key).filter(|c| crate::refusal_id::is_code(c))?;
    Some(module.refusal(texts, locale, code))
}

/// The sentence of an overlay key, `None` = no word of the host (the caller shows the key).
fn said(
    texts: &Mf2Texts,
    actions: &[ActionView],
    (locale, module): (&Locale, &ModuleSaid),
    key: &str,
) -> Option<String> {
    if key == "toast.undo" {
        return Some(texts.plain("host-toast-undo"));
    }
    if let Some(sentence) = refusal(texts, locale, module, key) {
        return Some(sentence);
    }
    // `menu.done.<entry>`: the word of the action (its message) and "done"
    let entry = key.strip_prefix("menu.done.")?;
    let word = actions
        .iter()
        .find(|a| a.command == entry && !a.label.is_empty())
        .map_or(entry, |a| a.label.as_str());
    Some(format!("{word}: {}", texts.plain("host-menu-done")))
}

/// The look of a dialog right now: the style of the window and its scheme, both asked again at each opening (never fixed at the making).
pub(crate) fn look_now(style: &Arc<dyn Fn() -> StyleId + Send + Sync>, dark: fn() -> bool) -> Look {
    Look::new(style(), dark())
}

/// The overlays of one window. `style` is asked at each opening; `after` fires after an "Undo" that was taken.
pub(crate) fn overlays(
    locale: &Locale,
    actions: &[ActionView],
    style: Arc<dyn Fn() -> StyleId + Send + Sync>,
    (records, after): (Arc<dyn Records>, AfterWrite),
    dates: Arc<dyn DateNames>,
    secrets: Arc<dyn SecretSink>,
) -> Arc<BlincOverlays> {
    let (texts, actions) = (crate::words::words(locale), actions.to_vec());
    let module = ModuleSaid::new(records.module_words());
    // the dialogs ask a refusal as `reason.<code>` through their own `say`: without it they would show the code
    let dialog_say = {
        let (texts, locale, module) = (crate::words::words(locale), locale.clone(), module.clone());
        Arc::new(move |key: &str| {
            refusal(&texts, &locale, &module, key).unwrap_or_else(|| key.to_owned())
        })
    };
    let say = {
        let locale = locale.clone();
        Arc::new(move |key: &str| {
            said(&texts, &actions, (&locale, &module), key).unwrap_or_else(|| key.to_owned())
        })
    };
    let locale = locale.clone();
    // the overlays say the result of an "Undo" through their own toast: the closure holds them weakly (no cycle overlays - undo - overlays)
    Arc::new_cyclic(|me: &std::sync::Weak<BlincOverlays>| {
        let me = me.clone();
        let show: Arc<dyn Fn(String) + Send + Sync> = Arc::new(move |text: String| {
            if let Some(overlays) = me.upgrade() {
                overlays.toast(&text, false);
            }
        });
        let first = look_now(&style, crate::draw::dark);
        BlincOverlays::new(say)
            .with_dialogs(
                AskEnv::new(first)
                    .words(AskWords::for_locale(&locale))
                    .say(dialog_say)
                    .dates(dates)
                    .choices(Arc::new(RecordChoices(records.clone())))
                    // a secret field's typed text goes ONLY to this sink (the vault input of the host), default: refused
                    .secrets(secrets),
            )
            .with_style(Arc::new(move || look_now(&style, crate::draw::dark)))
            .with_undo(undo_with(records, locale, after, show))
    })
}

/// What the line "Undo" of the toast runs: the standard command `app.undo` through the records, like the menu "Edit" and its shortcut,
/// and what came of it said through `show` (the status line of the history: undone, nothing to undo, or the refusal with its code),
/// never dropped. `after` fires so the menus follow the new depth of the history.
///
/// Pattern: Command (the answer of `history::answer` is the result, `show` the sink).
pub(crate) fn undo_with(
    records: Arc<dyn Records>,
    locale: Locale,
    after: AfterWrite,
    show: Arc<dyn Fn(String) + Send + Sync>,
) -> Arc<dyn Fn() + Send + Sync> {
    Arc::new(move || {
        let said = crate::history::answer(&*records, fs_components_commands::standard::UNDO);
        if let Some(status) = crate::history::status_of(&said, &locale) {
            // `Status` is non-exhaustive: a kind this host does not know is shown as its text if it has one, never dropped
            let text = match status {
                fs_components_app::Status::Info(t) | fs_components_app::Status::Problem(t) => t,
                other => format!("{other:?}"),
            };
            show(text);
        }
        after.fire();
    })
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod look_tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    static DARK: AtomicBool = AtomicBool::new(false);
    fn dark_now() -> bool {
        DARK.load(Ordering::SeqCst)
    }

    #[test]
    fn the_look_of_a_dialog_follows_the_style_and_the_scheme_at_each_opening() {
        let cell = Arc::new(std::sync::Mutex::new(StyleId::Admin));
        let c = cell.clone();
        let style: Arc<dyn Fn() -> StyleId + Send + Sync> = Arc::new(move || *c.lock().unwrap());
        DARK.store(false, Ordering::SeqCst);
        let l = look_now(&style, dark_now);
        assert!(std::ptr::eq(l.style, Look::new(StyleId::Admin, false).style) && !l.dark);
        DARK.store(true, Ordering::SeqCst);
        let l = look_now(&style, dark_now);
        assert!(std::ptr::eq(l.style, Look::new(StyleId::Admin, true).style) && l.dark);
        *cell.lock().unwrap() = StyleId::Craft;
        let l = look_now(&style, dark_now);
        assert!(std::ptr::eq(l.style, Look::new(StyleId::Craft, true).style) && l.dark);
    }
}
