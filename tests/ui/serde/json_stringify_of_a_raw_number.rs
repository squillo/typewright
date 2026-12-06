//! `JSON.stringify` takes JSON data only: a raw number may be `NaN` or an infinity, which it writes as `null`.
//!
//! Revision History
//! - 2026-12-05T03:18:19Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"; and G8 "Guard NaN and blank (Recommended)"): NEW.

fn build(b: &mut typewright::rust::block::Block<'_, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>) {
  let ratio = b.number(0.5);
  let _ = b.json_stringify(&ratio);
}

fn main() {}
