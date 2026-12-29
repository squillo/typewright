//! A fallback is a value of the missing value's own type: a number for a string that may be null is refused, so the
//! result is never a union the author did not write.
//!
//! Revision History
//! - 2026-12-29T07:10:16Z @AI(typewright-v1 0.2.0 lane M nullish coalescing, on the owner's rulings "Both kinds (Recommended)" and "unwrap_or + or (Recommended)"): NEW.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::rust::script_kind::ScriptKind::Classic,
    typewright::rust::print_style::PrintStyle::SingleQuote,
    |b| {
      let maybe = b.string("x").or_null();
      let zero = b.number(0.0);
      let held = maybe.unwrap_or(&zero);
      b.constant("held", &held).map(|_| ())
    },
  );
}
