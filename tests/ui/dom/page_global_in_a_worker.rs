//! Test: a worker's script cannot read the page's global `innerWidth`.
//! Justification: `innerWidth` is `Window`'s alone, so a worker has no such global and reading it is a
//! `ReferenceError`; every global that is not a DOM-free member of `WindowOrWorkerGlobalScope` asks `Has<Dom>`
//! (the owner's ruling "DOM unless shared"), which `InWorker` lacks, so it is a compile error instead.

fn main() {
  let _ = typewright::rust::script::Script::worker_iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let wide = b.inner_width()?;
      b.constant("wide", &wide)?;
      std::result::Result::Ok(())
    },
  );
}

// Revision History
// - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) gated globals, on the owner's ruling "DOM unless shared"): NEW.
