//! Test: a dictionary's optional member, read through its read trait, is not a value of the member's own type.
//! Justification: `EffectTiming.delay` is `delay?: number`, so a dictionary without it reads `undefined`; the read is
//! `OrUndefined<TsNumber>`, which `guard_defined` must narrow before it is a `number`.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      b.add_event_listener(&document, typewright::rust::click::Click, "event", true, |h, event| {
        let raw = event.target()?;
        let target = h.constant("target", &raw)?;
        let animation = h.guard_instance_of::<_, typewright::rust::dom::animation::Animation>(&target)?;
        let read = typewright::rust::dom::animation::AnimationMembers::effect(&*animation)?;
        let maybe = h.constant("effect", &read)?;
        let effect = h.guard_not_null(&maybe)?;
        let timing = typewright::rust::dom::animation::animation_effect::AnimationEffectMembers::get_computed_timing(&*effect)?;
        let delay: typewright::rust::ex::Ex<'_, typewright::rust::ts_number::TsNumber> =
          typewright::rust::dom::core::effect_timing::EffectTimingMembers::delay(&timing)?;
        h.constant("delay", &delay)?;
        std::result::Result::Ok(())
      })
    },
  );
}

// Revision History
// - 2026-11-23T01:07:24Z @AI(typewright-v1 TW-7 (c) dictionaries, on the owner's ruling "Read trait"): NEW.
