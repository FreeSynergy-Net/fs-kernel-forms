//! The same drag over the REAL blocks of the installer's sources page (`grid` and `detail-page`, drawn by `draw::block` over a
//! records double that counts its reads): how often the records are read per divider move.
//!
//! Pattern: Spy (the records double counts `forms()`), over the real mount of the blocks.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use fs_kernel_types::Monotonic;

use super::drag_bench::{Bench, Counts};
use crate::SourceId;
use crate::draw::Ctx;
use crate::draw::place_tests::ctx as tests_ctx;
use crate::form_data::FormData;
use crate::frame_run::DrawChild;
use crate::parts::Part;
use crate::place_info::PlaceInfo;
use crate::records::{Records, SideItem};
use crate::write::fixture::data_with;

/// A source of 30 records that counts how often it is read.
struct Counting {
    forms: Arc<Vec<FormData>>,
    reads: Arc<AtomicUsize>,
}

impl Records for Counting {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }

    fn forms(&self) -> Arc<Vec<FormData>> {
        self.reads.fetch_add(1, Ordering::Relaxed);
        self.forms.clone()
    }
}

fn real_painter(ctx: Ctx, counts: &Arc<Counts>) -> DrawChild {
    let counts = counts.clone();
    Arc::new(move |part, width, height| {
        let Part::Block {
            name, elem, block, ..
        } = part
        else {
            return fs_components::blinc::layout::div::div();
        };
        let first = name.as_deref() == Some("list");
        counts.panes[usize::from(!first)].fetch_add(1, Ordering::Relaxed);
        let name = if first { "grid" } else { "detail-page" };
        let _ = block;
        crate::draw::block(
            name,
            &PlaceInfo::default(),
            (elem, SourceId::UNSAID),
            &ctx,
            width,
            height,
        )
        .unwrap_or_else(fs_components::blinc::layout::div::div)
    })
}

#[test]
fn records_reads_per_divider_move_over_the_real_grid_and_detail_blocks() {
    let iris: Vec<String> = (0..28).map(|n| format!("urn:record:{n}")).collect();
    let refs: Vec<&str> = iris.iter().map(String::as_str).collect();
    let reads = Arc::new(AtomicUsize::new(0));
    let ctx = Ctx {
        records: Arc::new(Counting {
            forms: Arc::new(vec![data_with(&refs)]),
            reads: reads.clone(),
        }),
        ..tests_ctx()
    };
    let counts = Arc::new(Counts::default());
    let painter = real_painter(ctx.clone(), &counts);
    let mut bench = Bench::of(&ctx, &painter, counts.clone());
    reads.store(0, Ordering::Relaxed);
    let moves = 100;
    let start = fs_kernel_types::SystemMonotonic::start();
    for n in 0..moves {
        bench.drag_by(if n % 2 == 0 { 4.0 } else { -4.0 });
    }
    let each = start.elapsed().as_secs_f64() * 1000.0 / f64::from(moves);
    let (grid, detail, _) = counts.take();
    println!(
        "REAL-BLOCKS {moves} moves: {each:.3} ms per move (mean); grid builds {grid}, detail builds {detail}, records reads {} in total",
        reads.load(Ordering::Relaxed)
    );
}
