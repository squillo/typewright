//! Test: `clear_timeout` takes no number, only the `TimeoutId` that `set_timeout` gave.
//! Justification: lib.dom.d.ts lets `clearTimeout` take any number, so a script could clear a timer it did not
//! schedule; the sealed id closes that (the owner's ruling "Arrow-only, sealed id (Recommended)").
//!
//! Revision History
//! - 2026-12-01T19:39:30Z @AI(typewright-v1 tour gap G5, on the owner's ruling "Arrow-only, sealed id (Recommended)"): NEW.
//! - 2026-12-03T20:29:30Z @AI(typewright-v1 G5/G6, on the owner's ruling "Sealed timer cell (Recommended)"): Integrate the typed timer door and cell on the current scoped builder.

fn build(b: &mut typewright::rust::block::Block<'_, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>) {
  let id = b.number(1.0);
  let _ = b.clear_timeout(&id);
}

fn main() {}
