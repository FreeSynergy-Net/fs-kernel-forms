//! Which child of a frame that names its children is open at the start: the `active` attribute of the frame, a name or the key of a
//! setting of the program, decided ONCE when the frame is mounted. Fallback: the effective value of the setting, then the default the
//! setting declares, then the first child; every step that was needed is said (`frame-active-unknown`), never a refusal to open.
//!
//! Rules the host keeps here: a description may name only a setting of the program the window opens (`program.<program>.`); only a
//! setting declared as a choice can drive `active`; the notice names the frame and the KEY, never a stored value (the value is named
//! only when it is one of the choices the setting declares). Nothing here writes a setting.
//!
//! Pattern: Specification (one pure decision over the attribute, the program's settings and the names).

use fs_forms_layout::AttrValue;
use fs_settings::{SettingKey, Settings, Value};

use crate::view::Coded;

/// The code of the notice for a start child that had to be replaced.
pub(super) const ACTIVE_UNKNOWN: &str = "frame-active-unknown";

/// What the decision says: the child to open (`None` = the first one) and what was said on the way.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Start {
    pub(super) key: Option<String>,
    pub(super) notices: Vec<Coded>,
}

fn said(frame: &str, cause: &str, what: (&str, &str)) -> Coded {
    Coded::new(ACTIVE_UNKNOWN)
        .with("frame", frame)
        .with("cause", cause)
        .with(what.0, what.1)
}

/// The start child of the frame `frame` (its element id) with the children `names`.
pub(super) fn start(
    frame: &str,
    active: Option<&AttrValue>,
    settings: Option<&Settings>,
    names: &[String],
) -> Start {
    match active {
        None => Start::default(),
        Some(AttrValue::Text(name)) if names.contains(name) => Start {
            key: Some(name.clone()),
            notices: Vec::new(),
        },
        Some(AttrValue::Text(name)) => Start {
            key: None,
            notices: vec![said(frame, "name-unknown", ("value", name))],
        },
        Some(AttrValue::Setting(key)) => from_setting(frame, key, settings, names),
    }
}

fn from_setting(frame: &str, key: &str, settings: Option<&Settings>, names: &[String]) -> Start {
    let first = |cause: &str| Start {
        key: None,
        notices: vec![said(frame, cause, ("key", key))],
    };
    let Some(settings) = settings else {
        return first("no-settings");
    };
    // a description may name only a setting of the program the window opens
    let own = format!("program.{}.", settings.program().as_str());
    let Some(parsed) = key
        .starts_with(&own)
        .then(|| SettingKey::parse(key).ok())
        .flatten()
    else {
        return first(if key.starts_with(&own) {
            "key-invalid"
        } else {
            "foreign-key"
        });
    };
    let Some(declared) = settings.catalog().get(&parsed) else {
        return first("undeclared");
    };
    // only a setting declared as a choice can drive `active`
    let Some(choices) = declared.kind.choices() else {
        return first("not-a-choice");
    };
    let mut notices = Vec::new();
    let stored_unknown = || {
        let mut c = said(frame, "value-unknown", ("key", key));
        // the stored value is named only when it is one the setting declares
        if let Some(Value::Choice(v)) = settings.get(&parsed).map(|e| e.value) {
            if choices.contains(&v) {
                c = c.with("value", &v);
            }
        }
        c
    };
    match settings.get(&parsed).map(|e| e.value) {
        Some(Value::Choice(v)) if names.contains(&v) => {
            return Start {
                key: Some(v),
                notices,
            };
        }
        _ => notices.push(stored_unknown()),
    }
    match &declared.default {
        Value::Choice(d) if names.contains(d) => Start {
            key: Some(d.clone()),
            notices,
        },
        _ => {
            notices.push(said(frame, "default-unknown", ("key", key)));
            Start { key: None, notices }
        }
    }
}
