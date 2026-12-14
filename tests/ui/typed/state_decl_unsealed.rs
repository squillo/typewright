//! `StateDecl` is sealed: an `impl` written by hand, whose shape, literal and field handles `state_record!` would
//! have written from one list of fields, does not compile.
//!
//! Revision History
//! - 2026-12-14T14:03:55Z @AI(typewright-v1 0.2.0 Phase C F, on the owner's ruling "Seal, keep backstop (Recommended)"): NEW.

struct Visit<
  C: typewright::rust::state_carrier::StateCarrier = typewright::rust::state_mark::StateMark,
> {
  url: <C as typewright::rust::state_carrier::StateCarrier>::Of<typewright::rust::ts_string::TsString>,
}

impl typewright::rust::state_decl::StateDecl for Visit {
  type With<C: typewright::rust::state_carrier::StateCarrier> = Visit<C>;

  fn shape(
    shape: &mut typewright::rust::state_shape::StateShape,
  ) -> std::result::Result<(), typewright::error::build_error::BuildError> {
    shape.field::<typewright::rust::ts_string::TsString>("url")
  }

  fn literal<'s>(
    value: &Visit<typewright::rust::state_value::StateValue<'s>>,
    literal: &mut typewright::rust::state_literal::StateLiteral,
  ) {
    literal.field::<typewright::rust::ts_string::TsString>("url", &value.url);
  }

  fn places<'s>(
    object: &typewright::rust::ex::Ex<'s, typewright::rust::state::State<Visit>>,
  ) -> std::result::Result<
    Visit<typewright::rust::state_places::StatePlaces<'s>>,
    typewright::error::build_error::BuildError,
  > {
    std::result::Result::Ok(Visit {
      url: typewright::rust::state_field::StateField::of::<Visit>(object, "url")?,
    })
  }
}

fn main() {}
