//! Only a value that may be missing takes a fallback: `unwrap_or` on a plain string is refused, so no `??` prints where
//! its right side could never run.
//!
//! Revision History
//! - 2026-12-29T07:10:16Z @AI(typewright-v1 0.2.0 lane M nullish coalescing, on the owner's rulings "Both kinds (Recommended)" and "unwrap_or + or (Recommended)"): NEW.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::rust::script_kind::ScriptKind::Classic,
    typewright::rust::print_style::PrintStyle::SingleQuote,
    |b| {
      let text = b.string("x");
      let held = text.unwrap_or(&b.string(""));
      b.constant("held", &held).map(|_| ())
    },
  );
}
