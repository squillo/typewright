//! `click_handler`: a generic click handler, built only through the typed layer.
//!
//! A worked, runnable specimen of the typed layer (`Script::iife`, `Block`, the narrowing guards), and the
//! program the test suites share: its printed bytes are pinned in `tests/suite/typed_script.rs`, and the Boa
//! harness runs it against a DOM in `harness/`. GENERIC ONLY (the design book ch15 §478): the selectors are
//! `data-role` values, not a product's.
//!
//! Revision History
//! - 2026-10-23T15:44:08Z @AI(typewright-v1 P1): NEW. Moved verbatim from `tests/typed_script.rs` so the byte pins and the
//!   behaviour vectors build ONE program, not two.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): the test files its comments name moved to `tests/suite/`, each a module of the crate's one test binary; comments only.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// A generic click handler, built ONLY through the typed layer, as a script of the given kind.
///
/// It listens for `click` on the document (capture phase), finds the nearest `[data-role="trigger"]`
/// ancestor of the target, finds the `[data-role="media"] video`, then either pauses and mutes it (when the
/// trigger has `aria-expanded="true"`, leaving picture-in-picture first) or unmutes it and, for a plain
/// primary-button click with no modifier key, restarts it from 0.
pub fn click_handler(
  kind: crate::domain::artifact::script_kind::ScriptKind,
) -> std::result::Result<crate::rust::program::Program, crate::error::build_error::BuildError> {
  crate::rust::script::Script::iife(
    kind,
    crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let trigger_selector = b.string("[data-role=\"trigger\"]");
      let trigger = b.constant("TRIGGER", &trigger_selector)?;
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
          let found = target.closest(&trigger)?;
          let watch = h.constant("watch", &found)?;
          let watch = h.guard_not_null(&watch)?;
          let looked_up = document.query_selector(&media)?;
          let film = h.constant("film", &looked_up)?;
          let film =
            h.guard_instance_of::<_, crate::rust::html_video_element::HtmlVideoElement>(&film)?;
          let aria = h.string("aria-expanded");
          let yes = h.string("true");
          let open = watch.get_attribute(&aria)?.strict_eq_value(&yes);
          h.if_(&open, |h| {
            let floating = document
              .picture_in_picture_element()?
              .strict_eq_value(&film);
            h.if_(&floating, |h| {
              let exit = document.exit_picture_in_picture()?;
              let swallow = h.void_arrow(|_| std::result::Result::Ok(()))?;
              h.run(&exit.catch(&swallow)?)
            })?;
            h.run(&film.pause()?)?;
            let on = h.boolean(true);
            film.set_muted(h, &on)?;
            h.bail()
          })?;
          let off = h.boolean(false);
          film.set_muted(h, &off)?;
          let zero = h.number(0.0);
          let aside = event
            .button()?
            .strict_ne(&zero)
            .or(&event.meta_key()?)
            .or(&event.ctrl_key()?)
            .or(&event.shift_key()?)
            .or(&event.alt_key()?);
          h.if_(&aside, |h| h.bail())?;
          film.set_current_time(h, &zero)?;
          let started = film.play()?;
          let swallow = h.void_arrow(|_| std::result::Result::Ok(()))?;
          h.run(&started.catch(&swallow)?)
        },
      )
    },
  )
}
