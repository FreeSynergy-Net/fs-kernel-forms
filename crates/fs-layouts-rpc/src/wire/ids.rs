//! Ids and times on the wire: an `ObjectId` (UUID text) is `Common.Uuid`, `Utc` is `Common.Timestamp`; reading a list of problems.
//!
//! Pattern: Adapter (value <-> wire struct), small total functions.

use fs_forms_layout::{LayoutId, OverlayId};
use fs_kernel_interfaces::common_capnp::{timestamp, uuid};
use fs_kernel_types::{ObjectId, Utc};

/// The all-zero UUID: "no id" in a cursor (`after`).
pub(crate) const NIL: (u64, u64) = (0, 0);

pub(crate) fn write_id(mut out: uuid::Builder<'_>, id: &ObjectId) {
    let v = u128::from_be_bytes(id.0);
    #[allow(clippy::cast_possible_truncation)] // the two halves of a 128 bit value
    {
        out.set_hi((v >> 64) as u64);
        out.set_lo(v as u64);
    }
}

pub(crate) fn write_nil(mut out: uuid::Builder<'_>) {
    out.set_hi(NIL.0);
    out.set_lo(NIL.1);
}

pub(crate) fn read_id(r: uuid::Reader<'_>) -> ObjectId {
    ObjectId(((u128::from(r.get_hi()) << 64) | u128::from(r.get_lo())).to_be_bytes())
}

/// `None` for the all-zero id.
pub(crate) fn read_cursor(r: uuid::Reader<'_>) -> Option<ObjectId> {
    ((r.get_hi(), r.get_lo()) != NIL).then(|| read_id(r))
}

pub(crate) fn layout_id(r: uuid::Reader<'_>) -> LayoutId {
    LayoutId(read_id(r))
}

pub(crate) fn overlay_id(r: uuid::Reader<'_>) -> OverlayId {
    OverlayId(read_id(r))
}

pub(crate) fn write_time(mut out: timestamp::Builder<'_>, at: Utc) {
    out.set_unix_millis(at.millis());
}

pub(crate) fn read_time(r: timestamp::Reader<'_>) -> Utc {
    Utc::from_millis(r.get_unix_millis())
}
