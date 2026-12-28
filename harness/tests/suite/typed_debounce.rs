//! The typed debounce run in Boa: a timer cell restarted by each click, with the host's virtual-time timers (tour gaps
//! G5 and G6, on the owner's rulings "Arrow-only, sealed id (Recommended)" and "Sealed timer cell (Recommended)").
//!
//! The program is the one `tests/suite/typed_debounce.rs` pins in the root crate, built here through the same
//! typed-layer calls (the suite’s `dom-window` and `dom-files-storage` dev-dependency features) and pinned to the same JavaScript. Each click
//! runs `clearTimeout(timer); timer = setTimeout(..., 300);`, and the callback writes `draft_saved`: `'once'` when the
//! key is absent, `'again'` when it is present. So what the callback leaves in local storage says how many times it
//! ran: nothing, once, or more than once.
//!
//! Virtual time moves only when a vector advances it (`host_timers.rs`), so each vector names exactly how much time
//! passes between and after its clicks. Expected values are declared from the rule (a timeout runs `300` ms after the
//! click that scheduled it, unless a later click cleared it), never copied from a run.
//!
//! Revision History
//! - 2026-12-01T19:29:51Z @AI(typewright-v1 tour gaps G5 and G6, on the owner's rulings "Arrow-only, sealed id (Recommended)" and "Sealed timer cell (Recommended)"): NEW.
//! - 2026-12-03T20:29:30Z @AI(typewright-v1 G5/G6, on the owner's ruling "Sealed timer cell (Recommended)"): Integrate the typed timer door and cell on the current scoped builder.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T18:00:35Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

type Failure = crate::common::Failure;
type Kickoff = typewright::domain::vectors::kickoff::Kickoff;
type Vector = typewright::domain::vectors::round_trip_vector::RoundTripVector;

/// The JavaScript of the typed program, the bytes `tests/suite/typed_debounce.rs` pins in the root crate.
const PRINTED: &str = "(function () {\n  let timer = 0;\n  document.addEventListener('click', (event) => {\n    clearTimeout(timer);\n    timer = setTimeout(() => {\n      const saved = localStorage.getItem('draft_saved');\n      localStorage.setItem('draft_saved', saved === null ? 'once' : 'again');\n    }, 300);\n  }, false);\n})();\n";

/// The typed program of `tests/suite/typed_debounce.rs`, built through the same typed-layer calls.
fn debounce()
-> Result<typewright::rust::program::Program, typewright::error::build_error::BuildError> {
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

/// A vector of `module` on an empty page: the `kickoffs` run in order, nothing is read, and the run must leave
/// `stored` in local storage.
fn debounce_vector(
  name: &str,
  module: &typewright::domain::ts_module::module::TsModule,
  kickoffs: Vec<Kickoff>,
  stored: &[(&str, &str)],
) -> Result<Vector, Failure> {
  let session = crate::common::round_trip::session_of(Vec::new(), module, kickoffs, &[])?;
  let mut vector = crate::common::round_trip::vector(name, session);
  vector.expected.host.local_storage = crate::common::round_trip::storage_seed(stored);
  Ok(vector)
}

#[test]
fn two_quick_clicks_run_the_typed_debounce_callback_once() -> Result<(), Failure> {
  // Test: the typed program prints the JavaScript the root crate pins. Two clicks 100 ms apart, then 1000 ms: the
  // callback ran once (`draft_saved` is `'once'`). The same clicks, then 299 ms, one short of the delay after the
  // second: it has not run (storage empty). Two clicks 300 ms apart, then 300 ms: it ran twice (`'again'`).
  // Justification: the owner's ruling "Sealed timer cell (Recommended)" exists for this debounce: the restart must clear
  // the timeout the click before scheduled, or the first click's callback would run at 300 ms and the second's at
  // 400, leaving `'again'`; the vector that lets both run shows a second run is visible in what the callback leaves,
  // and the one stopped short shows the delay counts from the LAST click.
  let module = debounce()?;
  std::assert_eq!(
    typewright::domain::compile_native::compile_native(module.module()).js(),
    PRINTED
  );
  let click = || crate::common::round_trip::click_at("document");
  let advance = crate::common::round_trip::advance;
  crate::common::round_trip::accept(vec![
    debounce_vector(
      "typed debounce: two quick clicks, then the timers run: the callback ran once",
      module.module(),
      vec![click()?, advance(100), click()?, advance(1000)],
      &[("draft_saved", "once")],
    )?,
    debounce_vector(
      "typed debounce: one millisecond short of the delay after the last click, nothing has run",
      module.module(),
      vec![click()?, advance(100), click()?, advance(299)],
      &[],
    )?,
    debounce_vector(
      "typed debounce: two clicks further apart than the delay each run the callback",
      module.module(),
      vec![click()?, advance(300), click()?, advance(300)],
      &[("draft_saved", "again")],
    )?,
  ])
}
