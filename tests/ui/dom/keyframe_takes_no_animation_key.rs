//! A `Keyframe` has a setter for each CSS property a keyframe animates, and none for the `animation` properties, which
//! a keyframe's key cannot change: a keyframe keyed by `animationName` does not compile.
//!
//! Revision History
//! - 2026-12-28T18:31:20Z @AI(typewright-v1 0.2.0 overlay animate, on the owner's ruling "Drop no-op keys, 438 (Recommended)"): NEW.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::rust::script_kind::ScriptKind::Classic,
    typewright::rust::print_style::PrintStyle::SingleQuote,
    |b| {
      let _ = typewright::rust::dom::core::keyframe::Keyframe::new()
        .animation_name(&b.string("fade"))
        .build()?;
      std::result::Result::Ok(())
    },
  );
}
