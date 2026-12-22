//! The rights of the sample module: everything is allowed except what the spec forbids.
//!
//! Pattern: Strategy (`RightsRules`) built from a Specification (`Forbid`, a wish of the spec); nothing is hidden.

use fs_kernel_interfaces::decision::{Decide, Ruling};
use fs_kernel_interfaces::module::{Allowed, Ask, Context, Denied, HiddenReason, RightsRules};

use crate::spec::Forbid;

/// The rules of `SampleModule`: a command is denied when a `Forbid` of the spec names it (for that record, or everywhere).
#[derive(Clone, Debug, Default)]
pub struct SampleRules {
    forbid: Vec<Forbid>,
}

impl SampleRules {
    /// Rules that deny what `forbid` names.
    #[must_use]
    pub fn new(forbid: Vec<Forbid>) -> Self {
        Self { forbid }
    }
}

impl Decide<Ask<'_>> for SampleRules {
    type Yes = Allowed;
    type No = Denied;

    fn decide(&self, ask: &Ask<'_>) -> Ruling<Allowed, Denied> {
        let denied = self.forbid.iter().any(|f| {
            // A spec names the bare word (`move`); the asked command is the declared key (`event.move`).
            let named = f.command == ask.command
                || ask
                    .command
                    .rsplit_once('.')
                    .is_some_and(|(_, bare)| bare == f.command);
            named && f.record.as_deref().is_none_or(|r| ask.record == Some(r))
        });
        if denied {
            Ruling::No(Denied::fixed("sample.forbidden"))
        } else {
            Ruling::Yes(Allowed::new())
        }
    }
}

impl RightsRules for SampleRules {
    fn hidden(&self, _who: &Context, _record: &str, _field: &str) -> Option<HiddenReason> {
        None
    }
}
