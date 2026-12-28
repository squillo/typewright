//! Pin interval projections and send the programs to the corpus oracle.
//!
//! Revision History
//! - 2026-12-04T03:26:42Z @AI(typewright-v1 12-interval, on the owner's ruling "Later slice, IntervalId (Recommended)"): Exercise repeated scheduling and sealed handle operations.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

// The program also runs in the Boa suite.
#[path = "../fixtures/typed_interval.rs"]
mod fixture;

#[test]
fn clicks_restart_a_two_tick_interval() -> Result<(), Box<dyn std::error::Error>> {
  let module = fixture::program()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  assert_eq!(
    artifact.ts(),
    "(function () {\n  let timer: number = 0;\n  document.addEventListener('click', (event: MouseEvent): void => {\n    clearInterval(timer);\n    timer = setInterval((): void => {\n      const last = localStorage.getItem('ticks');\n      localStorage.setItem('ticks', last === null ? 'first' : last === 'first' ? 'second' : 'extra');\n      if (last === 'first') {\n        clearInterval(timer);\n      }\n    }, 10);\n  }, false);\n})();\n"
  );
  crate::corpus_typed::emit_typed("typed_interval_cell", module.module())?;
  Ok(())
}

#[test]
fn an_interval_handle_can_be_bound_compared_contained_and_cleared()
-> Result<(), Box<dyn std::error::Error>> {
  let module = typewright::rust::script::Script::worker_iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let id = b.set_interval(&b.number(10.0), |_| Ok(()))?;
      let kept = b.constant("kept", &id)?;
      b.constant("ids", &b.array(&kept, &[])?)?;
      b.record("handles", &[("tick", &kept)])?;
      b.constant("same", &kept.strict_eq(&kept))?;
      b.clear_interval(&kept)
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  assert_eq!(
    artifact.js(),
    "(function () {\n  const kept = setInterval(() => {}, 10);\n  const ids = [kept];\n  const handles = { tick: kept };\n  const same = kept === kept;\n  clearInterval(kept);\n})();\n"
  );
  assert!(
    artifact
      .audit_ts()
      .contains("const kept: number = setInterval(")
  );
  crate::corpus_typed::emit_typed("typed_interval_handle", module.module())?;
  Ok(())
}
