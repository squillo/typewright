//! An overlay's motion (the owner's rulings "Lib-derived keyframes", "Generated, with duration (Recommended)" and
//! "Drop no-op keys, 438 (Recommended)"): a `div` animated through two typed keyframes, once with its options and
//! once with a duration, byte-pinned in both projections and the audit projection, and written to the corpus with its
//! typed-layer label, so the strict TypeScript check and the oracle read it.
//!
//! Revision History
//! - 2026-12-28T18:31:20Z @AI(typewright-v1 0.2.0 overlay animate, on the owner's rulings "Generated, with duration (Recommended)" and "Drop no-op keys, 438 (Recommended)"): NEW.

/// The TypeScript projection of the overlay's motion.
const PRINTED_TS: &str = "(function () {\n  const card = document.createElement('div');\n  const frames: Keyframe[] = [({ opacity: '0', transform: 'translateY(4px)' } as Keyframe), ({ offset: 1, opacity: '1' } as Keyframe)];\n  const fade = card.animate(frames, ({ duration: 200, easing: 'ease-out' } as KeyframeAnimationOptions));\n  const pulse = card.animate(frames, 300);\n})();\n";

/// The JavaScript projection: the TypeScript with its annotation and its two `as` erased.
const PRINTED_JS: &str = "(function () {\n  const card = document.createElement('div');\n  const frames = [({ opacity: '0', transform: 'translateY(4px)' }), ({ offset: 1, opacity: '1' })];\n  const fade = card.animate(frames, ({ duration: 200, easing: 'ease-out' }));\n  const pulse = card.animate(frames, 300);\n})();\n";

/// The audit projection: the TypeScript with each `const` annotated.
const PRINTED_AUDIT: &str = "(function () {\n  const card: HTMLDivElement = document.createElement('div');\n  const frames: Keyframe[] = [({ opacity: '0', transform: 'translateY(4px)' } as Keyframe), ({ offset: 1, opacity: '1' } as Keyframe)];\n  const fade: Animation = card.animate(frames, ({ duration: 200, easing: 'ease-out' } as KeyframeAnimationOptions));\n  const pulse: Animation = card.animate(frames, 300);\n})();\n";

#[test]
fn an_element_is_animated_through_typed_keyframes_with_its_options_or_a_duration()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: two keyframes set CSS keys (`opacity`, `transform`) and the keyframe's own `offset`; a `div` is animated
  // through them once with options of a number of milliseconds and an easing, and once with a bare duration.
  // Justification: these are the overlay's two motions; the pinned TypeScript compiler checks the written pair under
  // --strict, so `animate` takes what the generated keyframes and options give it.
  type Frame = typewright::rust::dom::core::keyframe::Keyframe;
  type Options = typewright::rust::dom::core::keyframe_animation_options::KeyframeAnimationOptions;
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let card = b.build_element("card", typewright::rust::dom::tags::DivTag)?;
      let start = Frame::new()
        .opacity(&b.string("0"))
        .transform(&b.string("translateY(4px)"))
        .build()?;
      let end = Frame::new()
        .offset(&b.number(1.0))
        .opacity(&b.string("1"))
        .build()?;
      let frames = b.constant("frames", &b.array(&start, &[&end])?)?;
      let options = Options::new()
        .duration(&b.number(200.0))
        .easing(&b.string("ease-out"))
        .build()?;
      let fade = typewright::rust::dom::core::animatable::AnimatableMembers::animate(
        &card.element(),
        &frames,
        &options,
      )?;
      b.constant("fade", &fade)?;
      let pulse = typewright::rust::dom::core::animatable::AnimatableMembers::animate(
        &card.element(),
        &frames,
        &b.number(300.0),
      )?;
      b.constant("pulse", &pulse)?;
      std::result::Result::Ok(())
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), PRINTED_TS);
  std::assert_eq!(artifact.js(), PRINTED_JS);
  std::assert_eq!(artifact.audit_ts(), PRINTED_AUDIT);
  let (typescript, javascript) = crate::corpus_typed::emit_typed("typed_animate", module.module())?;
  std::assert_eq!(std::fs::read_to_string(&typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(&javascript)?, artifact.js());
  std::result::Result::Ok(())
}
