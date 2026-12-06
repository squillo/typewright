//! A data record's number field takes a finite `JsonNumber`, never a raw number.
//!
//! Revision History
//! - 2026-12-05T03:18:19Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"; and G8 "Guard NaN and blank (Recommended)"): NEW.

typewright::data_record! {
  #[derive(serde::Deserialize,serde::Serialize)]
  pub struct Expiry { pub at_ms: f64 }
}

fn build(b: &mut typewright::rust::block::Block<'_, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>) {
  let Ok(mut writes) = b.record_writes::<Expiry>() else { return };
  let at = b.number(0.5);
  let _ = writes.field::<f64>(&at);
}

fn main() {}
