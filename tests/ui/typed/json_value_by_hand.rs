//! A `JsonValue` is made only by `JSON.parse` and a typed read of one: an `Ex` has no public constructor.
//!
//! Revision History
//! - 2026-12-05T02:11:44Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.

fn build<'s>(_b: &mut typewright::rust::block::Block<'s, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>) {
  let _: typewright::rust::ex::Ex<'s, typewright::rust::json_value::JsonValue> =
    typewright::rust::ex::Ex::from_parts(typewright::domain::ts_module::expr::Expr::null(), std::vec::Vec::new());
}

fn main() {}
