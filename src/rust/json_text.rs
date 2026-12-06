//! `JsonText`: the types `JSON.stringify` takes back, sealed to those whose text round-trips: a `JsonValue`, with
//! `serde-trace` a data model (`Data<R>`), a string, a boolean, a finite `JsonNumber` (never a raw `TsNumber`: `NaN`
//! and the infinities stringify to `null`), and a list of any of them. An arbitrary `Ex` is not one (pinned by `tests/ui`), so a
//! function, `undefined` or a DOM node never reaches `JSON.stringify`.
//!
//! Revision History
//! - 2026-12-05T02:11:44Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-05T03:13:17Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `TsString`, `TsBoolean`, the finite `JsonNumber` and a list of `JsonText` are `JsonText`; a raw `TsNumber` is not.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A type whose values `JSON.stringify` turns into JSON text.
pub trait JsonText: crate::rust::ty::Ty {}

impl JsonText for crate::rust::json_value::JsonValue {}

#[cfg(feature = "serde-trace")]
impl<R: crate::rust::serde_trace::schema::Schema> JsonText
  for crate::rust::serde_trace::data::Data<R>
{
}

impl JsonText for crate::rust::ts_string::TsString {}

impl JsonText for crate::rust::ts_boolean::TsBoolean {}

impl JsonText for crate::rust::json_number::JsonNumber {}

impl<T: JsonText> JsonText for crate::rust::ts_array::TsArray<T> {}
