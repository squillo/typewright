//! Test: an array of bare nulls, one or several, does not compile.
//! Justification: TypeScript infers `null[]` for `[null]` and `[null, null]`, so a later write of a value to the array
//! would be refused. The first element supplies the array's type and must be `Declarable`, which a bare `null`
//! (`TsNull`) is not; this replaces the run-time `BuildError::AllNullArray` (`tests/suite/guard_number.rs`).
//!
//! Revision History
//! - 2026-12-22T04:05:37Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Where T | null wanted (Recommended)"): NEW. The two refusals `tests/suite/guard_number.rs` asserted at run time.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let null = b.null();
      let _ = b.array(&null, &[])?;
      let _ = b.array(&null, &[&null])?;
      std::result::Result::Ok(())
    },
  );
}
