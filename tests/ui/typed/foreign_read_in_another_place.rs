//! A foreign global is read only in the places its type names: `foreign_read` of a page contract in a worker, and of
//! each one-place contract in each of the three other places, does not compile.
//!
//! Revision History
//! - 2026-12-22T02:30:50Z @AI(typewright-v1 0.2.0 Phase C D, on the owner's ruling "Yes, all of Phase C (Recommended)"): NEW. Replaces the run-time `BuildError::ForeignGlobal` of `Block::foreign_read`: the worker read of a page contract in `contracts_preserve_names_types_and_scope` and the twelve refused reads of `the_four_typed_places_read_only_their_own_contracts` (`tests/suite/foreign_globals.rs`).

type Text = typewright::rust::ts_string::TsString;
type Number = typewright::rust::ts_number::TsNumber;
type Global<T, P> = typewright::rust::foreign_global::ForeignGlobal<T, P>;
type Script = typewright::rust::script::Script;
const KIND: typewright::domain::artifact::script_kind::ScriptKind =
  typewright::domain::artifact::script_kind::ScriptKind::Classic;
const STYLE: typewright::domain::ts_module::print_style::PrintStyle =
  typewright::domain::ts_module::print_style::PrintStyle::SingleQuote;

fn main() -> Result<(), typewright::error::build_error::BuildError> {
  // Test: read a page-only function in a worker, then read each one-place contract in each place it does not name.
  // Justification: a page and its extension content script have a shared DOM and different globals, and neither
  // worker has the page's; a read in a place the host does not supply the global in fails when the script runs.
  let widget = Global::<typewright::rust::fn1::Fn1<Text, Number>, typewright::rust::in_page::InPage>::function("Widget")?;
  let page = Global::<Text, typewright::rust::in_page::InPage>::value("Widget")?;
  let content_script = Global::<Text, typewright::rust::in_content_script::InContentScript>::value("Widget")?;
  let service_worker = Global::<Text, typewright::rust::in_service_worker::InServiceWorker>::value("Widget")?;
  let worker = Global::<Text, typewright::rust::in_worker::InWorker>::value("Widget")?;
  let _ = Script::worker_iife(KIND, STYLE, |b| b.foreign_read(&widget).map(drop));
  let _ = Script::iife(KIND, STYLE, |b| {
    b.foreign_read(&content_script)?;
    b.foreign_read(&service_worker)?;
    b.foreign_read(&worker).map(drop)
  });
  let _ = Script::content_script_iife(KIND, STYLE, |b| {
    b.foreign_read(&page)?;
    b.foreign_read(&service_worker)?;
    b.foreign_read(&worker).map(drop)
  });
  let _ = Script::service_worker_iife(KIND, STYLE, |b| {
    b.foreign_read(&page)?;
    b.foreign_read(&content_script)?;
    b.foreign_read(&worker).map(drop)
  });
  let _ = Script::worker_iife(KIND, STYLE, |b| {
    b.foreign_read(&page)?;
    b.foreign_read(&content_script)?;
    b.foreign_read(&service_worker).map(drop)
  });
  Ok(())
}
