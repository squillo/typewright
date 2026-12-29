//! Each arm of a value try gives the arrow's own type: a number from the catch of an arrow that gives a string is
//! refused.
//!
//! Revision History
//! - 2026-12-29T00:15:39Z @AI(typewright-v1 0.2.0 value try, on the owner's rulings "Try as a body's tail (Recommended)" and "TryGiven (Recommended)"): NEW.
//! - 2026-12-29T06:12:49Z @AI(typewright-v1 0.2.0 gate fix for b402cd0, on the owner's ruling "Try as a body's tail (Recommended)"): the catch arm's number is held in a `Result` and returned, as `value_arrow_wrong_result.rs` does, so the refusal points into this file only and reads alike where the compiler has no `core` source to quote (the M1's Linux VM).

type S = typewright::rust::ts_string::TsString;

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::rust::script_kind::ScriptKind::Classic,
    typewright::rust::print_style::PrintStyle::SingleQuote,
    |b| {
      let check = b.arrow1_given::<S, S, _>("text", |body, text| {
        body.try_give(
          |_| Ok((**text).clone()),
          |r| {
            let recovered: std::result::Result<_, typewright::error::build_error::BuildError> =
              std::result::Result::Ok(r.number(0.0));
            recovered
          },
        )
      })?;
      b.constant("check", &check).map(|_| ())
    },
  );
}
