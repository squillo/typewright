//! `WritesAs<M>`: a typed value that may be written into a data-model field whose marker is `M`.
//!
//! A string, a boolean and a decoded record write as themselves. A number field takes only a `JsonNumber`, never a
//! raw `TsNumber`, so `NaN` or an infinity, which `JSON.stringify` writes as `null`, never reaches the record. A list
//! writes when its items do. Sealed through `Ty`.
//!
//! Revision History
//! - 2026-12-05T03:12:52Z @AI(PRD-875-EXT 14-stc-consumer, on Scott's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"; and G8 "Guard NaN and blank (Recommended)"): NEW.

/// A value written into a field marked `M`.
pub trait WritesAs<M: crate::rust::ty::Ty>: crate::rust::ty::Ty {}

impl WritesAs<crate::rust::ts_string::TsString> for crate::rust::ts_string::TsString {}

impl WritesAs<crate::rust::ts_boolean::TsBoolean> for crate::rust::ts_boolean::TsBoolean {}

impl WritesAs<crate::rust::ts_number::TsNumber> for crate::rust::json_number::JsonNumber {}

impl<M: crate::rust::ty::Ty, V: WritesAs<M>> WritesAs<crate::rust::ts_array::TsArray<M>>
  for crate::rust::ts_array::TsArray<V>
{
}

impl<R: crate::rust::serde_trace::schema::Schema> WritesAs<crate::rust::serde_trace::data::Data<R>>
  for crate::rust::serde_trace::data::Data<R>
{
}
