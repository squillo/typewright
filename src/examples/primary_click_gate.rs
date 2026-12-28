//! `primary_click_gate`: a generic handler that mutes a video on a primary-button click anywhere that
//! contains it, built only through the typed layer.
//!
//! The third shared specimen, and the one that uses the operators the other two do not: `Ex::strict_eq`
//! (`event.button === 0`) and `Ex::and` (`... && target.contains(found)`). Its printed bytes are pinned in
//! `tests/suite/typed_primary_gate.rs`, and the Boa harness runs it against a DOM in `harness/`, where a
//! vector separates `&&` from `||` and `===` from `!==`. GENERIC ONLY (the design book ch15 §478).
//!
//! Revision History
//! - 2026-10-23T15:55:51Z @AI(typewright-v1 P1): NEW. Added when the mutation gate showed that no other example reached
//!   `Ex::and` or `Ex::strict_eq`: a mutant of either survived every vector.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): the test files its comments name moved to `tests/suite/`, each a module of the crate's one test binary; comments only.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// A click handler: on a primary-button click whose target contains the `[data-role="media"] video`,
/// that video is muted. Any other button, a target that does not contain it, or no such video does nothing.
pub fn primary_click_gate(
  kind: crate::domain::artifact::script_kind::ScriptKind,
) -> std::result::Result<crate::rust::program::Program, crate::error::build_error::BuildError> {
  crate::rust::script::Script::iife(
    kind,
    crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let media_selector = b.string("[data-role=\"media\"] video");
      let media = b.constant("MEDIA", &media_selector)?;
      let document = b.document();
      b.add_event_listener(
        &document,
        crate::rust::click::Click,
        "event",
        true,
        |h, event| {
          let raw_target = event.target()?;
          let target = h.constant("target", &raw_target)?;
          let target = h.guard_instance_of::<_, crate::rust::element::Element>(&target)?;
          let looked_up = document.query_selector(&media)?;
          let found = h.constant("found", &looked_up)?;
          let zero = h.number(0.0);
          let primary = event.button()?.strict_eq(&zero);
          let covers = target.contains(&found)?;
          let both = primary.and(&covers);
          h.if_(&both, |h| {
            let film =
              h.guard_instance_of::<_, crate::rust::html_video_element::HtmlVideoElement>(&found)?;
            let on = h.boolean(true);
            film.set_muted(h, &on)
          })
        },
      )
    },
  )
}
