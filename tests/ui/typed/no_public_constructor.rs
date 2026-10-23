//! Test: an expression cannot be built from raw parts outside the typed builders.
//! Justification: `Ex::from_parts` is crate-private; the only way to an `Ex<T>` is a typed builder
//! whose signature carries the typing rule, so a lying `Ex<T>` has no constructor.

fn main() {
  let _ = squillo_tsgen::domain::typed::ex::Ex::<squillo_tsgen::domain::typed::ts_string::TsString>::from_parts(
    squillo_tsgen::domain::ts_module::expr::Expr::null(),
    std::vec::Vec::new(),
  );
}
