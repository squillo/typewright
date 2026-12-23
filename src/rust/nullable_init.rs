//! `NullableInit<'s, P>`: what a state record's object literal gives its `P | null` field: a value of `P | null`, or a
//! bare `null`.
//!
//! A state record's `const` is annotated with the object type of its fields, so a field that starts `null` keeps its
//! declared `P | null` (the owner's ruling "Where T | null wanted (Recommended)"). Both are made by `into()`:
//! `label: b.null().into()` and `label: text.or_null().into()`. It is no `Ex`, and nothing turns it into one, so a
//! bare `null` it holds reaches no declaration but the record's.
//!
//! Revision History
//! - 2026-12-22T04:05:37Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Where T | null wanted (Recommended)"): NEW.

/// What a state record's literal gives its `P | null` field: a `P | null`, or a bare `null`.
pub struct NullableInit<'s, P: crate::rust::non_null::NonNull> {
  expr: crate::domain::ts_module::expr::Expr,
  refs: std::vec::Vec<crate::rust::decl_ref::DeclRef>,
  brand: std::marker::PhantomData<fn(&'s ()) -> &'s ()>,
  kind: std::marker::PhantomData<fn(P) -> P>,
}

impl<'s, P: crate::rust::non_null::NonNull> NullableInit<'s, P> {
  /// The field's value from its expression and its reads.
  fn of<T: crate::rust::ty::Ty>(value: &crate::rust::ex::Ex<'s, T>) -> NullableInit<'s, P> {
    NullableInit {
      expr: value.expr().clone(),
      refs: value.refs().to_vec(),
      brand: std::marker::PhantomData,
      kind: std::marker::PhantomData,
    }
  }
}

impl<'s, P: crate::rust::non_null::NonNull>
  std::convert::From<crate::rust::ex::Ex<'s, crate::rust::nullable::Nullable<P>>>
  for NullableInit<'s, P>
{
  fn from(
    value: crate::rust::ex::Ex<'s, crate::rust::nullable::Nullable<P>>,
  ) -> NullableInit<'s, P> {
    NullableInit::of(&value)
  }
}

impl<'s, P: crate::rust::non_null::NonNull>
  std::convert::From<crate::rust::ex::Ex<'s, crate::rust::ts_null::TsNull>>
  for NullableInit<'s, P>
{
  fn from(value: crate::rust::ex::Ex<'s, crate::rust::ts_null::TsNull>) -> NullableInit<'s, P> {
    NullableInit::of(&value)
  }
}

impl<'s, P: crate::rust::non_null::NonNull> crate::rust::given_parts::GivenParts
  for NullableInit<'s, P>
{
  fn expr(&self) -> &crate::domain::ts_module::expr::Expr {
    &self.expr
  }

  fn refs(&self) -> &[crate::rust::decl_ref::DeclRef] {
    &self.refs
  }
}

impl<'s, P: crate::rust::non_null::NonNull>
  crate::rust::given::Given<'s, crate::rust::nullable::Nullable<P>> for NullableInit<'s, P>
{
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_field_given_a_value_or_a_bare_null_keeps_its_expression_and_reads()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a `string | null` field given the constant `x` as `x.or_null()` is the expression `x` reading `x`; given a
    // bare `null`, it is `null` reading nothing.
    // Justification: the record's literal prints each field's expression and checks its reads against the open
    // scopes, so a field that lost either would print another value or let a closed scope's value in unchecked.
    crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let x = b.constant("x", &b.string("a"))?;
        let given: super::NullableInit<'_, crate::rust::ts_string::TsString> = x.or_null().into();
        let parts: &dyn crate::rust::given_parts::GivenParts = &given;
        std::assert_eq!(parts.expr(), x.expr());
        std::assert_eq!(parts.refs(), x.refs());
        let null: super::NullableInit<'_, crate::rust::ts_string::TsString> = b.null().into();
        let parts: &dyn crate::rust::given_parts::GivenParts = &null;
        std::assert_eq!(parts.expr(), &crate::domain::ts_module::expr::Expr::null());
        std::assert!(parts.refs().is_empty());
        std::result::Result::Ok(())
      },
    )
    .map(|_| ())
  }
}
