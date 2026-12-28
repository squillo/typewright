//! `autosave`: save a draft once, 300 milliseconds after the last change, and show where the draft stands.
//!
//! The problem: an editor must not write to storage on every change, yet must not lose work. This page
//! program keeps a state text in the element `state`: `new` on a first visit, `restored` when an earlier
//! visit left a draft behind, `unsaved` after a change, `saved` once the draft is written. Every change
//! restarts a 300 millisecond timer held in the sealed timer cell, so a burst of changes writes once, 300
//! milliseconds after the LAST one. The write stores the time of the save, `String(Date.now())`, under the
//! storage key `draft_saved_at`; the next visit finds that key and says `restored`.
//!
//! The host cannot type. The Boa host this crate is tested against has no `input.value` and dispatches no
//! key or input events, so ONE CLICK on the element `change` stands for ONE CHANGE to the draft. A real page
//! would listen to the editing control itself; the timer logic, the storage write and the state text are
//! the same.
//!
//! A page for this program provides two elements, `change` and `state` (a `span`), and the globals
//! `localStorage`, `setTimeout`, `clearTimeout` and `Date`. A page without `change`, or whose `state` is
//! not a `span`, is left alone. The program publishes nothing: it reports through the element text,
//! through storage and through the timer.
//!
//! Layer and what covers it: the program is built only through the typed layer (`rust`). Its printed
//! TypeScript is pinned byte for byte, with the JavaScript as that pin minus its annotation spellings, in
//! `tests/suite/examples_tour.rs`, which also writes its labelled corpus pair for the independent oracle;
//! its behaviour vectors, on virtual time, are in `harness/tests/suite/examples_tour.rs`, and its reload
//! chains in `harness/tests/suite/end_to_end.rs`. No real-browser run stands behind it. The untyped L0
//! original that this program replaced is retired. GENERIC ONLY (the design book ch15 §478).
//!
//! Revision History
//! - 2026-11-05T14:25:39Z @AI(typewright-v1 D0): NEW.
//! - 2026-11-05T14:35:49Z @AI(typewright-v1 D0): de-duplication. The element lookup is the kit's `by_id`
//!   and the result alias is the kit's `Made<T>`; the printed program is unchanged.
//! - 2026-11-06T01:06:03Z @AI(typewright-v1 D0): data contracts. The listener is registered by event type (`l0::listen::<Click>`) and the host members are the `host_member` consts; no event or member name is a string literal here.
//! - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): the test files its comments name moved to `tests/suite/`, each a module of the crate's one test binary; comments only.
//! - 2026-12-03T20:55:02Z @AI(typewright-v1 tour rebuild, on the owner's ruling "Rebuild on typed layer"): Build and check the typed tour replacement.
//! - 2026-12-04T04:13:16Z @AI(typewright-v1 tour retirement, on the owner's ruling "Approve, retire old later (Recommended)"): the untyped L0 original and its private helpers are retired; the typed program is the example, and the module documentation says so.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// Build the autosave tour program through the typed layer.
///
/// # Errors
/// Returns the typed builder's scope or declaration refusal.
#[cfg(all(
  feature = "dom-html",
  feature = "dom-ui-events",
  feature = "dom-window",
  feature = "dom-files-storage"
))]
pub fn typed_autosave()
-> std::result::Result<crate::rust::program::Program, crate::examples::l0::Failure> {
  Ok(crate::rust::script::Script::iife(
    crate::domain::artifact::script_kind::ScriptKind::Classic,
    crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let doc = b.document();
      let change = b.constant("change", &doc.get_element_by_id(&b.string("change"))?)?;
      let change = b.guard_not_null(&change)?;
      let state = b.constant("state", &doc.get_element_by_id(&b.string("state"))?)?;
      let state = b
        .guard_instance_of::<_, crate::rust::dom::html::html_span_element::HtmlSpanElement>(
          &state,
        )?;
      let storage = b.local_storage()?;
      let stored = crate::rust::dom::files_storage::storage::StorageMembers::get_item(
        &storage,
        &b.string("draft_saved_at"),
      )?;
      state.set_text_content(
        b,
        &stored
          .is_null()
          .choose(&b.string("new"), &b.string("restored")),
      )?;
      let timer = b.timer_cell("timer")?;
      b.listen(
        &*change,
        crate::rust::click::Click,
        "event",
        false,
        |b, _| {
          state.set_text_content(b, &b.string("unsaved"))?;
          b.restart(&timer, &b.number(300.0), |b| {
            let storage = b.local_storage()?;
            let now = b.date_now()?;
            let text = b.string_of(&now)?;
            let write = crate::rust::dom::files_storage::storage::StorageMembers::set_item(
              &storage,
              &b.string("draft_saved_at"),
              &text,
            )?;
            b.run(&write)?;
            state.set_text_content(b, &b.string("saved"))
          })
        },
      )
    },
  )?)
}
