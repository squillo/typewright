//! A `Set<string>` takes strings only.
//!
//! Revision History
//! - 2026-12-05T02:11:44Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.

fn build(b: &mut typewright::rust::block::Block<'_, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>) {
  let seen = b.set_of::<typewright::rust::ts_string::TsString>("seen").unwrap();
  let n = b.number(1.0);
  let _ = seen.add(&n);
}

fn main() {}
