//! A computed record requires a string key and the base record's value type.
//!
//! Revision History
//! - 2026-11-28T21:08:07Z @AI(typewright-v1 TW-11 L8, on the owner's ruling "Run-time computed key"): NEW type refusals.

// Test: a numeric key and a string update to a numeric record each fail to type-check.
// Justification: both mistakes must be refused before a program can print.
fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let n = b.number(1.0);
      let k = b.string("k");
      let scores = b.record("scores", &[("x", &n)])?;
      b.record_with("badKey", Some(&scores), &n, &n)?;
      b.record_with("badValue", Some(&scores), &k, &k)?;
      Ok(())
    },
  );
}
