//! A timeout handle cannot clear an interval.
//!
//! Revision History
//! - 2026-12-04T03:24:23Z @AI(typewright-v1 12-interval, on the owner's ruling "Later slice, IntervalId (Recommended)"): Pin the crossed handle diagnostic.

fn build(b: &mut typewright::rust::block::Block<'_, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>) {
  let delay = b.number(10.0);
  let id = b.set_timeout(&delay, |_| Ok(())).unwrap();
  let _ = b.clear_interval(&id);
}

fn main() {}
