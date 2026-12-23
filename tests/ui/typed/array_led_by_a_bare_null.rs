//! Test: an array whose first element is a bare `null` does not compile, even when a later element is a `T | null`.
//! Justification: the first element supplies the array's type, so it must be `Declarable`, which a bare `null`
//! (`TsNull`) is not, and the later elements are given where that type is wanted: an `Element | null` is not given
//! where a bare `null` is. The same array with the nullable first, `[element, null]`, builds
//! (`tests/suite/guard_number.rs`), so the order is the one cost of refusing an all-null array at `cargo check` (the
//! owner's ruling "Yes, re-cut as a pin (Recommended)").
//!
//! Revision History
//! - 2026-12-22T04:05:37Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Yes, re-cut as a pin (Recommended)"): NEW. The leading-null array `tests/suite/guard_number.rs` built at run time.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let null = b.null();
      let element = b.document().query_selector(&b.string("div"))?;
      let _ = b.array(&null, &[&element])?;
      std::result::Result::Ok(())
    },
  );
}
