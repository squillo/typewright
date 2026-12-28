//! `media_listeners`: two generic media listeners (`ended`, `play`), built only through the typed layer.
//!
//! The second shared specimen: its printed bytes are pinned in `tests/suite/typed_listeners.rs`, and the Boa
//! harness runs it against a DOM in `harness/`. GENERIC ONLY (the design book ch15 §478).
//!
//! Revision History
//! - 2026-10-23T15:44:08Z @AI(typewright-v1 P1): NEW. Moved verbatim from `tests/typed_listeners.rs`.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): the test files its comments name moved to `tests/suite/`, each a module of the crate's one test binary; comments only.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-12T18:24:57Z @AI(typewright-v1 0.2.0 Phase B, on the owner's ruling "Contracts only (Recommended)"): the `ended` listener narrows the page's hook to the declared contract `media_hook::MediaHook` and calls its `done` export with the event, inside a `try` whose empty `catch` keeps a page with no hook quiet; the untyped call and its `DONE` constant are gone.
//! - 2026-12-12T23:18:25Z @AI(typewright-v1 0.2.0 Phase B, on the owner's rulings "Contracts only (Recommended)" and "Non-throwing narrow (Recommended)"): the `try` is gone: the hook is narrowed by `narrow_or_null` (`null` when the page has no hook that meets the contract), `guard_not_null` returns on `null`, and `hook.done(event)` is called outside any `try`, so an error the page's `done` throws escapes the listener as it did before Phase B.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// Two generic media listeners (`ended` and `play`), built ONLY through the typed layer.
///
/// Together they use every narrowing form and member the typed layer has: a compound early-return guard,
/// `if (x instanceof C)`, `x === null || ...`, `Reflect.get(globalThis, key)` narrowed to the declared contract
/// `MediaHook` without a throw (`narrow_or_null`), returning on `null`, and its `done` export called, `contains`,
/// `focus`, and the document's `fullscreenElement`, `activeElement` and `exitFullscreen`.
pub fn media_listeners()
-> std::result::Result<crate::rust::program::Program, crate::error::build_error::BuildError> {
  crate::rust::script::Script::iife(
    crate::domain::artifact::script_kind::ScriptKind::Classic,
    crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let area = b.string("[data-role=\"area\"]");
      let area = b.constant("AREA", &area)?;
      let link_selector = b.string("[data-role=\"link\"]");
      let link_selector = b.constant("LINK", &link_selector)?;
      let key = b.string("hook");
      let key = b.constant("KEY", &key)?;
      let document = b.document();
      let global = b.global_this();
      b.add_event_listener(
        &document,
        crate::rust::ended::Ended,
        "event",
        true,
        |h, event| {
          let raw = event.target()?;
          let target = h.constant("target", &raw)?;
          let target = h
            .guard_instance_of_or::<_, crate::rust::html_video_element::HtmlVideoElement, _>(
              &target,
              |video| std::result::Result::Ok(video.closest(&area)?.is_null()),
            )?;
          let fullscreen = document.fullscreen_element()?.strict_eq_value(&target);
          h.if_(&fullscreen, |h| {
            let exit = document.exit_fullscreen()?;
            let swallow = h.void_arrow(|_| std::result::Result::Ok(()))?;
            h.run(&exit.catch(&swallow)?)
          })?;
          let inside = target.contains(&document.active_element()?)?;
          h.if_(&inside, |h| {
            let found = document.query_selector(&link_selector)?;
            let link = h.constant("link", &found)?;
            h.if_instance_of::<_, crate::rust::html_element::HtmlElement, _>(&link, |h, element| {
              h.run(&element.focus()?)
            })
          })?;
          let on = h.boolean(true);
          target.set_muted(h, &on)?;
          let looked = h.reflect_get(&global, &key)?;
          let hook = looked.narrow_or_null::<crate::examples::media_hook::MediaHook>(h, "hook")?;
          let hook = h.guard_not_null(&hook)?;
          let done = hook.export::<crate::examples::media_hook::Done>()?;
          h.run(&done.call1(event))
        },
      )?;
      b.add_event_listener(
        &document,
        crate::rust::play::Play,
        "event",
        true,
        |h, event| {
          let raw = event.target()?;
          let target = h.constant("target", &raw)?;
          let target = h
            .guard_instance_of_or::<_, crate::rust::html_video_element::HtmlVideoElement, _>(
              &target,
              |video| std::result::Result::Ok(video.closest(&area)?.is_null()),
            )?;
          let found = document.query_selector(&link_selector)?;
          let link = h.constant("link", &found)?;
          let attribute = h.string("aria-expanded");
          let open = h.string("true");
          let closed = h.null_or(&link, |link| {
            std::result::Result::Ok(link.get_attribute(&attribute)?.strict_ne_value(&open))
          })?;
          h.if_(&closed, |h| {
            h.run(&target.pause()?)?;
            let on = h.boolean(true);
            target.set_muted(h, &on)
          })
        },
      )
    },
  )
}
