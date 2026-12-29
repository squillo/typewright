//! `KeyframeAnimationOptions` takes its `duration` as a number of milliseconds only: a duration given as a string
//! does not compile.
//!
//! Revision History
//! - 2026-12-28T18:31:20Z @AI(typewright-v1 0.2.0 overlay animate, on the owner's ruling "Generated, with duration (Recommended)"): NEW.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::rust::script_kind::ScriptKind::Classic,
    typewright::rust::print_style::PrintStyle::SingleQuote,
    |b| {
      let _ = typewright::rust::dom::core::keyframe_animation_options::KeyframeAnimationOptions::new()
        .duration(&b.string("200ms"))
        .build()?;
      std::result::Result::Ok(())
    },
  );
}
