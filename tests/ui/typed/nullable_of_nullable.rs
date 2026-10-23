//! Test: a nullable of a nullable has no expression type.
//! Justification: `T | null | null` is not a type anyone means; `Nullable<P>` requires a non-null
//! `P`, so the second level is refused where the type is named.

fn needs_ex(
  _: &squillo_tsgen::domain::typed::ex::Ex<
    '_,
    squillo_tsgen::domain::typed::nullable::Nullable<
      squillo_tsgen::domain::typed::nullable::Nullable<
        squillo_tsgen::domain::typed::element::Element,
      >,
    >,
  >,
) {
}

fn main() {}
