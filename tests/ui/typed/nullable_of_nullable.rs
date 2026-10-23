//! Test: a nullable of a nullable has no expression type.
//! Justification: `T | null | null` is not a type anyone means; `Nullable<P>` requires a non-null
//! `P`, so the second level is refused where the type is named.

fn needs_ex(
  _: &typewright::domain::typed::ex::Ex<
    '_,
    typewright::domain::typed::nullable::Nullable<
      typewright::domain::typed::nullable::Nullable<
        typewright::domain::typed::element::Element,
      >,
    >,
  >,
) {
}

fn main() {}
