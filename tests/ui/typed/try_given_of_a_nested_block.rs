//! A value arrow's body hands back the `TryGiven` of its own block only: one built in an `if_` arm is refused.
//!
//! Revision History
//! - 2026-12-29T00:15:39Z @AI(typewright-v1 0.2.0 value try, on the owner's rulings "Sibling builders (Recommended)" and "TryGiven (Recommended)"): NEW.

type S = typewright::rust::ts_string::TsString;

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::rust::script_kind::ScriptKind::Classic,
    typewright::rust::print_style::PrintStyle::SingleQuote,
    |b| {
      let check = b.arrow1_given::<S, S, _>("text", |body, text| {
        let mut kept = None;
        let yes = body.boolean(true);
        body.if_(&yes, |then| {
          kept = Some(then.try_give(|_| Ok((**text).clone()), |r| Ok(r.string("none")))?);
          Ok(())
        })?;
        kept.ok_or(typewright::error::build_error::BuildError::AfterTryGive)
      })?;
      b.constant("check", &check).map(|_| ())
    },
  );
}
