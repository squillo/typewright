//! `autosave`: save a draft once, 300 milliseconds after the last change, and show where the draft stands.
//!
//! The problem: an editor must not write to storage on every change, yet must not lose work. This page
//! program keeps a state text in the element `state`: `new` on a first visit, `restored` when an earlier
//! visit left a draft behind, `unsaved` after a change, `saved` once the draft is written. Every change
//! restarts a 300 millisecond timer, so a burst of changes writes once, 300 milliseconds after the LAST
//! one. The write stores the time of the save under the storage key `draft_saved_at`; the next visit finds
//! that key and says `restored`. The stored value is the absolute time `String(Date.now())`, because the
//! body model has no subtraction: the program records a moment, it never computes an elapsed span.
//!
//! The host cannot type. The Boa host this crate is tested against has no `input.value` and dispatches no
//! key or input events (only `click`, `ended` and `play`), so ONE CLICK on the element `change` stands for
//! ONE CHANGE to the draft. A real page would listen to the editing control itself; the timer logic, the
//! storage write and the state text are the same.
//!
//! A page for this program provides two elements, `change` and `state`, and the globals `localStorage`,
//! `setTimeout`, `clearTimeout` and `Date`. The program publishes nothing: it reports through the element
//! text, through storage and through the timer.
//!
//! Layer and what covers it: this is an L0 program, built from the body model (`domain::ts_module`) through
//! the shared kit `examples::l0`, not from the typed layer. The typed layer's guarantees (well typed by
//! construction, zero `tsc` diagnostics) do NOT cover it. What covers it is the printer's own
//! well-formedness (an independent parser reads the printed text back, and erasing the types from the
//! TypeScript gives the JavaScript) and the behaviour vectors, which run it in an embedded engine on
//! virtual time. No `tsc` run and no real-browser run stands behind it.
//!
//! Its printed bytes are pinned in `tests/suite/examples_tour.rs`; its behaviour vectors are in
//! `harness/tests/suite/examples_tour.rs`. GENERIC ONLY (SQUILLO_BOOK ch15 §478).
//!
//! Revision History
//! - 2026-11-05T14:25:39Z @AI(PRD-875-EXT D0): NEW.
//! - 2026-11-05T14:35:49Z @AI(PRD-875-EXT D0): de-duplication. The element lookup is the kit's `by_id`
//!   and the result alias is the kit's `Made<T>`; the printed program is unchanged.
//! - 2026-11-06T01:06:03Z @AI(PRD-875-EXT D0): data contracts. The listener is registered by event type (`l0::listen::<Click>`) and the host members are the `host_member` consts; no event or member name is a string literal here.
//! - 2026-11-27T23:50:33Z @AI(PRD-875-EXT SPD-4, on Scott's ruling "Root tests into one binary"): the test files its comments name moved to `tests/suite/`, each a module of the crate's one test binary; comments only.
//! - 2026-12-03T20:55:02Z @AI(PRD-875-EXT tour rebuild, on Scott's ruling "Rebuild on typed layer"): Build and check the typed tour replacement.

/// A node of the body model that reads as an expression.
type Expr = crate::domain::ts_module::expr::Expr;

/// A statement of the body model.
type Stmt = crate::domain::ts_module::stmt::Stmt;

/// A type annotation of the body model.
type Ty = crate::domain::ts_module::types::TsType;

/// The first statement after the lookups: the state text starts as `new`, or as `restored` when an
/// earlier visit stored a draft time.
fn restore() -> crate::examples::l0::Made<Stmt> {
  let stored = crate::examples::l0::call(
    crate::examples::l0::id("localStorage")?,
    "getItem",
    std::vec![Expr::string("draft_saved_at")],
  )?;
  let label = Expr::conditional(
    crate::examples::l0::eq(stored, Expr::null()),
    Expr::string("new"),
    Expr::string("restored"),
  );
  crate::examples::l0::set(crate::examples::l0::id("state")?, "textContent", label)
}

/// The timer callback: store the absolute time of the save, then show `saved`.
fn save() -> crate::examples::l0::Made<Expr> {
  let now = crate::examples::l0::call(crate::examples::l0::id("Date")?, "now", std::vec![])?;
  let stamp = crate::examples::l0::apply("String", std::vec![now])?;
  let write = crate::examples::l0::call(
    crate::examples::l0::id("localStorage")?,
    "setItem",
    std::vec![Expr::string("draft_saved_at"), stamp],
  )?;
  crate::examples::l0::arrow(
    std::vec![],
    std::option::Option::Some(Ty::Void),
    std::vec![
      crate::examples::l0::run(write),
      crate::examples::l0::set(
        crate::examples::l0::id("state")?,
        "textContent",
        Expr::string("saved"),
      )?,
    ],
  )
}

/// The click listener: show `unsaved`, cancel the pending save, and schedule a new one 300 milliseconds
/// ahead. The timer id lives in the `timer` cell.
fn changed() -> crate::examples::l0::Made<Expr> {
  let schedule = crate::examples::l0::apply(
    crate::domain::ts_module::host_member::SET_TIMEOUT,
    std::vec![save()?, Expr::number(300.0)],
  )?;
  let cancel = crate::examples::l0::apply(
    crate::domain::ts_module::host_member::CLEAR_TIMEOUT,
    std::vec![crate::examples::l0::id("timer")?],
  )?;
  crate::examples::l0::on_click(std::vec![
    crate::examples::l0::set(
      crate::examples::l0::id("state")?,
      "textContent",
      Expr::string("unsaved"),
    )?,
    crate::examples::l0::run(cancel),
    crate::examples::l0::replace("timer", schedule)?,
  ])
}

/// An editor must not write to storage on every change yet must not lose work: this program shows the
/// draft's state, saves once 300 milliseconds after the LAST change, and says `restored` on the next
/// visit when a saved draft is found.
///
/// The page needs the elements `change` and `state`. The storage key is `draft_saved_at`, the delay is
/// 300 milliseconds, and the state texts are `new`, `restored`, `unsaved` and `saved`. The host cannot
/// type (no `input.value`, no key events), so one click on the `change` control stands for one change.
/// The saved value is the absolute time `String(Date.now())`: the body model has no subtraction.
///
/// This is an L0 program (see the module documentation for what covers it); the doctest asserts
/// structure only, and the byte table lives in `tests/suite/examples_tour.rs`.
///
/// ```
/// let module = typewright::examples::autosave::autosave()?;
/// let artifact = typewright::domain::compile_native::compile_native(&module);
/// let (ts, js) = (artifact.ts(), artifact.js());
/// // The TypeScript carries annotations the JavaScript does not.
/// std::assert_ne!(ts, js);
/// // The JavaScript is the TypeScript with exactly those annotation spellings removed.
/// let erased = ts
///   .replace(": MouseEvent", "")
///   .replace(": number", "")
///   .replace(": void", "");
/// std::assert_eq!(js, erased.as_str());
/// // What makes this the autosave program: its storage key, its delay, its timer calls.
/// std::assert!(js.contains("'draft_saved_at'"));
/// std::assert!(js.contains("}, 300);"));
/// std::assert!(js.contains("clearTimeout(timer);"));
/// // Building it again gives the same value.
/// std::assert_eq!(module, typewright::examples::autosave::autosave()?);
/// # std::result::Result::Ok::<(), std::boxed::Box<dyn std::error::Error>>(())
/// ```
pub fn autosave() -> crate::examples::l0::Built {
  let listener = crate::examples::l0::listen::<crate::examples::l0::Click>(
    crate::examples::l0::id("change")?,
    changed()?,
    false,
  )?;
  std::result::Result::Ok(crate::examples::l0::page(std::vec![
    crate::examples::l0::by_id("change", "change")?,
    crate::examples::l0::by_id("state", "state")?,
    restore()?,
    crate::examples::l0::cell("timer", Ty::Number, Expr::number(0.0))?,
    listener,
  ]))
}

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
pub fn typed_autosave() -> crate::examples::l0::Built {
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
