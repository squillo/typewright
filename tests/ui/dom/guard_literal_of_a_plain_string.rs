//! `guard_literal` narrows to a literal set only: a plain string type is not one.
//!
//! Revision History
//! - 2026-12-05T21:59:19Z @AI(typewright-v1 21-literal-guard, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.

fn guard<'s>(
  b: &mut typewright::rust::block::Block<'s, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>,
  text: &typewright::rust::var::Var<'s, typewright::rust::ts_string::TsString>,
) {
  let _ = b.guard_literal::<typewright::rust::ts_string::TsString>(text);
}

fn main() {}
