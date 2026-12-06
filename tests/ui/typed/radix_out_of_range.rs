//! A base outside 2..=36 has no spelling.
//!
//! Revision History
//! - 2026-12-05T02:11:44Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.

fn build(b: &mut typewright::rust::block::Block<'_, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>) {
  let n = b.number(1.0);
  let _ = n.to_string_radix(typewright::rust::radix::Radix::R37);
}

fn main() {}
