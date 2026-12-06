//! Test: an expression cannot be built from raw parts outside the typed builders.
//! Justification: `Ex::from_parts` is crate-private; the only way to an `Ex<T>` is a typed builder
//! whose signature carries the typing rule, so a lying `Ex<T>` has no constructor.

fn main() {
  let _ = typewright::rust::ex::Ex::<typewright::rust::ts_string::TsString>::from_parts(
    typewright::domain::ts_module::expr::Expr::null(),
    std::vec::Vec::new(),
  );
}

// Revision History
// - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
