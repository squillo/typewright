//! An export of a narrowed module namespace takes its declared parameter type only: `origin_key` takes a string.
//!
//! Revision History
//! - 2026-12-05T09:37:26Z @AI(typewright-v1 16-module-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.

fn call<'s>(
  b: &mut typewright::rust::block::Block<'s, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>,
  shim: &typewright::rust::ex::Ex<'s, typewright::rust::namespace::Namespace<typewright::examples::popup_module::PopupModule>>,
) {
  let Ok(key) = shim.export::<typewright::examples::popup_module::OriginKey>() else { return };
  let _ = key.call1(&b.number(1.0));
}

fn main() {}
