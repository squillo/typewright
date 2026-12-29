//! Each arm of a value try gives the arrow's own type: a number from the catch of an arrow that gives a string is
//! refused.
//!
//! Revision History
//! - 2026-12-29T00:15:39Z @AI(typewright-v1 0.2.0 value try, on the owner's rulings "Try as a body's tail (Recommended)" and "TryGiven (Recommended)"): NEW.

type S = typewright::rust::ts_string::TsString;

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::rust::script_kind::ScriptKind::Classic,
    typewright::rust::print_style::PrintStyle::SingleQuote,
    |b| {
      let check = b.arrow1_given::<S, S, _>("text", |body, text| {
        body.try_give(|_| Ok((**text).clone()), |r| Ok(r.number(0.0)))
      })?;
      b.constant("check", &check).map(|_| ())
    },
  );
}
