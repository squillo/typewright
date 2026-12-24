//! `JsonValue`: a value `JSON.parse` returned, or a typed read of one: JSON data whose shape is not known.
//!
//! SEALED: the only builders that make one are `Block::json_parse`, `Block::json_field`, `Block::json_field_at`, and
//! `Block::json_object` and `Block::json_object_of_keys`, which build it from `JsonText` parts (an `Ex` has no public
//! constructor, pinned by `tests/ui`). It is spelled `unknown`, so TypeScript makes the program narrow it, and it is
//! narrowed the ways an `Unknown` is: `unknown` widens it to one, and with `serde-trace` the decoder door
//! (`decode`) checks it against a data model. Because it came from JSON text, `JSON.stringify` takes it back
//! (`Block::json_stringify`) and always gives a string.
//!
//! Revision History
//! - 2026-12-05T02:11:44Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-05T03:13:17Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `Block::json_object` and `Block::json_object_of_keys` also make one, from `JsonText` parts.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-10T13:45:13Z @AI(typewright-v1 G11-G14 for the STC popup, on the owner's word "CODE EVERYTHING WE CAN!"): the builders that make one include `Block::json_field_at` (G15); docs only.
//! - 2026-12-12T18:24:57Z @AI(typewright-v1 0.2.0 Phase B, on the owner's ruling "Contracts only (Recommended)"): `unknown`'s doc names `Ex<Unknown>::narrow` in place of the removed `Block::if_unknown_function`; docs only.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `spelling` in place of `ts_type`.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: its reach is `Everywhere`, since it names no DOM interface that lib.webworker.d.ts lacks, so a foreign global of it can be declared for every place.

/// JSON data of a shape not known yet.
#[derive(Debug)]
pub enum JsonValue {}

impl crate::rust::seal::Seal for JsonValue {}

impl crate::rust::ty::Ty for JsonValue {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(crate::rust::spelling::Spelling::plain(
      crate::domain::ts_module::types::TsType::Unknown,
    ))
  }
}

impl<'s> crate::rust::ex::Ex<'s, JsonValue> {
  /// The same value as an `Unknown`, for the narrowing doors an unknown has (`Block::if_array`, `Ex<Unknown>::narrow`).
  /// Nothing is printed: the two are spelled alike.
  pub fn unknown(&self) -> crate::rust::ex::Ex<'s, crate::rust::unknown::Unknown> {
    crate::rust::ex::Ex::from_parts(self.expr().clone(), self.refs().to_vec())
  }
}

#[diagnostic::do_not_recommend]
impl crate::rust::ambient::Ambient for JsonValue {
  type Reach = crate::rust::everywhere::Everywhere;
}
