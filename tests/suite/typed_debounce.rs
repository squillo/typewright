//! A debounce written through the typed timer door and the sealed timer cell (tour gaps G5 and G6, on the owner's rulings
//! "Arrow-only, sealed id (Recommended)" and "Sealed timer cell (Recommended)").
//!
//! The program has the shape of the tour's `autosave`: a timer cell, a click listener that restarts it, and a callback
//! that writes `localStorage`. Each click clears the timeout the click before it scheduled and schedules another, so a
//! burst of clicks runs the callback once, 300 ms after the last. The callback records whether it has run before:
//! it reads `draft_saved` and writes `'once'` when the key is absent and `'again'` when it is present, so a second run
//! is visible in what it leaves.
//!
//! ```text
//! (function () {
//!   let timer: number = 0;
//!   document.addEventListener('click', (event: MouseEvent): void => {
//!     clearTimeout(timer);
//!     timer = setTimeout((): void => {
//!       const saved = localStorage.getItem('draft_saved');
//!       localStorage.setItem('draft_saved', saved === null ? 'once' : 'again');
//!     }, 300);
//!   }, false);
//! })();
//! ```
//!
//! The tour's own text writes and `String(Date.now())` are other slices' work; this program uses only what the typed
//! layer has. It is byte-pinned in both projections and in its audit projection, and written to the corpus with its
//! typed-layer label. The harness runs the same program (`harness/tests/suite/typed_debounce.rs`, which pins the same
//! JavaScript) and checks that two quick clicks run the callback once. The module is built only with
//! `dom-window` and `dom-files-storage` (`tests/suite/main.rs` gates it), because `localStorage` and its members are generated.
//!
//! Revision History
//! - 2026-12-01T19:29:51Z @AI(typewright-v1 tour gaps G5 and G6, on the owner's rulings "Arrow-only, sealed id (Recommended)" and "Sealed timer cell (Recommended)"): NEW.
//! - 2026-12-03T20:29:30Z @AI(typewright-v1 G5/G6, on the owner's ruling "Sealed timer cell (Recommended)"): Integrate the typed timer door and cell on the current scoped builder.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// The TypeScript projection of the program.
const PRINTED_TS: &str = "(function () {\n  let timer: number = 0;\n  document.addEventListener('click', (event: MouseEvent): void => {\n    clearTimeout(timer);\n    timer = setTimeout((): void => {\n      const saved = localStorage.getItem('draft_saved');\n      localStorage.setItem('draft_saved', saved === null ? 'once' : 'again');\n    }, 300);\n  }, false);\n})();\n";

/// The JavaScript projection: the TypeScript with `: number`, `: MouseEvent` and both `: void` erased.
const PRINTED_JS: &str = "(function () {\n  let timer = 0;\n  document.addEventListener('click', (event) => {\n    clearTimeout(timer);\n    timer = setTimeout(() => {\n      const saved = localStorage.getItem('draft_saved');\n      localStorage.setItem('draft_saved', saved === null ? 'once' : 'again');\n    }, 300);\n  }, false);\n})();\n";

/// The audit projection: the TypeScript with the callback's `const` typed as the typed layer derived it.
const AUDITED: &str = "(function () {\n  let timer: number = 0;\n  document.addEventListener('click', (event: MouseEvent): void => {\n    clearTimeout(timer);\n    timer = setTimeout((): void => {\n      const saved: string | null = localStorage.getItem('draft_saved');\n      localStorage.setItem('draft_saved', saved === null ? 'once' : 'again');\n    }, 300);\n  }, false);\n})();\n";

/// The program: a timer cell `timer`; a click listener on the document that restarts it with a 300 ms callback; the
/// callback writes `'once'` under `draft_saved` when the key is absent and `'again'` when it is present.
fn debounce() -> std::result::Result<
  typewright::rust::program::Program,
  typewright::error::build_error::BuildError,
> {
  typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let timer = b.timer_cell("timer")?;
      let document = b.document();
      b.add_event_listener(
        &document,
        typewright::rust::click::Click,
        "event",
        false,
        |listener, _event| {
          let delay = listener.number(300.0);
          listener.restart(&timer, &delay, |callback| {
            let storage = callback.local_storage()?;
            let key = callback.string("draft_saved");
            let read = typewright::rust::dom::files_storage::storage::StorageMembers::get_item(
              &storage, &key,
            )?;
            let saved = callback.constant("saved", &read)?;
            let once = callback.string("once");
            let again = callback.string("again");
            let write = typewright::rust::dom::files_storage::storage::StorageMembers::set_item(
              &storage,
              &key,
              &saved.is_null().choose(&once, &again),
            )?;
            callback.run(&write)
          })
        },
      )
    },
  )
}

#[test]
fn a_debounce_restarts_its_timer_cell_on_each_click_and_is_emitted_for_the_oracle()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: the program prints `let timer: number = 0;`, then a click listener whose body is the restart,
  // `clearTimeout(timer);` and `timer = setTimeout((): void => { ... }, 300);`; the JavaScript erases the four
  // annotations; the audit projection types `saved` as `string | null`; and the pair the corpus holds, with its
  // typed-layer label, is the pair compiled.
  // Justification: the tour's `autosave` moves its debounce to the timer cell, so the cell must print lib's
  // `number`, the restart must clear the pending timeout before it keeps the new id, and the callback must print as a
  // typed void arrow; the oracle and the pinned TypeScript compiler check the written pair independently.
  let module = debounce()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), PRINTED_TS);
  std::assert_eq!(artifact.js(), PRINTED_JS);
  std::assert_eq!(artifact.audit_ts(), AUDITED);
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("typed_debounce", module.module())?;
  std::assert_eq!(std::fs::read_to_string(&typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(&javascript)?, artifact.js());
  std::assert_eq!(
    std::fs::read_to_string(typescript.with_extension("audit.ts"))?,
    artifact.audit_ts()
  );
  std::assert_eq!(
    std::fs::read_to_string(typescript.with_extension("layer"))?,
    "typed\n"
  );
  std::result::Result::Ok(())
}
