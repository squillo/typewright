//! An interval handle cannot clear a timeout.
//!
//! Revision History
//! - 2026-12-04T03:24:23Z @AI(PRD-875-EXT 12-interval, on Scott's ruling "Later slice, IntervalId (Recommended)"): Pin the crossed handle diagnostic.

fn build(b: &mut typewright::rust::block::Block<'_, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>) {
  let delay = b.number(10.0);
  let id = b.set_interval(&delay, |_| Ok(())).unwrap();
  let _ = b.clear_timeout(&id);
}

fn main() {}
