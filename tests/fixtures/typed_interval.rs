//! A document click starts a two-tick interval. A second click restarts its delay.
//!
//! Revision History
//! - 2026-12-04T03:26:42Z @AI(typewright-v1 12-interval, on the owner's ruling "Later slice, IntervalId (Recommended)"): Build the same interval program for the compiler and Boa.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

pub fn program() -> Result<
  typewright::domain::ts_module::module::TsModule,
  typewright::error::build_error::BuildError,
> {
  typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let cell = b.interval_cell("timer")?;
      let document = b.document();
      b.add_event_listener(
        &document,
        typewright::rust::click::Click,
        "event",
        false,
        |listener, _| {
          listener.restart_interval(&cell, &listener.number(10.0), |tick| {
            let storage = tick.local_storage()?;
            let key = tick.string("ticks");
            let read = typewright::rust::dom::files_storage::storage::StorageMembers::get_item(
              &storage, &key,
            )?;
            let last = tick.constant("last", &read)?;
            let first = tick.string("first");
            let second = last.strict_eq_value(&first);
            let value = last.is_null().choose(
              &first,
              &second.choose(&tick.string("second"), &tick.string("extra")),
            );
            let write = typewright::rust::dom::files_storage::storage::StorageMembers::set_item(
              &storage, &key, &value,
            )?;
            tick.run(&write)?;
            tick.if_(&second, |done| done.cancel_interval(&cell))
          })
        },
      )
    },
  )
}
