//! Test: `set_timeout` takes no string handler, neither a Rust string nor a typed `string`.
//! Justification: lib.dom.d.ts lets `setTimeout` take a string, which is compiled and run as script, so the door
//! takes only a closure over a fresh `void` block (the owner's ruling "Arrow-only, sealed id (Recommended)").
//!
//! Revision History
//! - 2026-12-01T19:39:30Z @AI(typewright-v1 tour gap G5, on the owner's ruling "Arrow-only, sealed id (Recommended)"): NEW.
//! - 2026-12-03T20:29:30Z @AI(typewright-v1 G5/G6, on the owner's ruling "Sealed timer cell (Recommended)"): Integrate the typed timer door and cell on the current scoped builder.

fn build(b: &mut typewright::rust::block::Block<'_, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>) {
  let delay = b.number(300.0);
  let _ = b.set_timeout(&delay, "document.title = 'late'");
  let code = b.string("document.title = 'late'");
  let _ = b.set_timeout(&delay, &code);
}

fn main() {}
