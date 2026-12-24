//! `TsNull`: TypeScript's `null` as a type of its own, the type of a bare `null` (`Block::null`).
//!
//! TypeScript types `const n = null;` as `null` alone, and even `const n: string | null = null;` narrows every later
//! read to `null`, so a bare `null` is accepted exactly where a `T | null` is wanted (the owner's ruling "Where
//! T | null wanted (Recommended)"): a generated setter or argument (`Assignable`), a value given where a `P | null` is
//! (`Given`: an element of an array after the first, a call argument, the alternate of `choose`, the operand of
//! `strict_eq` or `strict_ne`, a value of a record, a value that `set_field`, `set_slot`, `set_key`, `push` or a map's
//! `set` writes), and a state record's `P | null` field (`NullableInit`). It is not `NonNull` and not a `Nullable<P>`, so `or_null` has nothing to give; it extends
//! nothing, so `widen` cannot make it another type; and it is not `Declarable`, so `constant` of it and an array
//! whose first element is it do not compile. No conversion gives an `Ex<Nullable<P>>` of it, so a bare `null` can
//! never reach a declaration as a `P | null`.
//!
//! Revision History
//! - 2026-12-22T04:05:37Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Where T | null wanted (Recommended)"): NEW. The marker, spelled `null`, and `Ex<TsNull>::strict_eq_value`, the comparison `null === value` the null literal's test prints.
//! - 2026-12-22T17:20:47Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Convert all (Recommended)"): docs only: a value that `set_field`, `set_slot`, `set_key`, `push` or a map's `set` writes is given where a `P | null` is, so a bare `null` passes there too.
//! - 2026-12-22T19:19:41Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Convert all, re-pin (Recommended)"): docs only: the operand of `strict_eq` or `strict_ne` and a record's value take a bare `null` where a `P | null` is wanted.
//! - 2026-12-23T03:57:15Z @AI(typewright-v1 0.2.0 Phase C G merged onto C, on the owner's rulings "Where T | null wanted (Recommended)" and "Make it total (Recommended)"): `TsNull` gives `Ty::spelling`, the one required `Ty` item since C, as the plain type `null`; `ts_type` is the provided item built from it, so `null_spells_the_null_type` holds unchanged.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: its reach is `Everywhere`, since it names no DOM interface that lib.webworker.d.ts lacks, so a foreign global of it can be declared for every place.

/// TypeScript's `null`: the type of a bare `null`, and of nothing else.
#[derive(Debug)]
pub enum TsNull {}

impl crate::rust::seal::Seal for TsNull {}

impl crate::rust::ty::Ty for TsNull {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(crate::rust::spelling::Spelling::plain(
      crate::domain::ts_module::types::TsType::Null,
    ))
  }
}

impl<'s> crate::rust::ex::Ex<'s, TsNull> {
  /// `null === value`, where `value` is never `null`. TypeScript accepts every comparison with `null`; the value
  /// keeps `value`'s reads.
  pub fn strict_eq_value<V: crate::rust::non_null::NonNull>(
    &self,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::binary(
        crate::domain::ts_module::binary_op::BinaryOp::StrictEquals,
        self.expr().clone(),
        value.expr().clone(),
      ),
      [self.refs(), value.refs()].concat(),
    )
  }
}

#[diagnostic::do_not_recommend]
impl crate::rust::ambient::Ambient for TsNull {
  type Reach = crate::rust::everywhere::Everywhere;
}

#[cfg(test)]
mod tests {
  #[test]
  fn null_spells_the_null_type() {
    // Test: the marker's spelling is the model's `Null`.
    // Justification: an arrow's parameter of a bare `null`, and the audit projection of a comparison's operand, are
    // derived from this; another spelling would type a value the program does not hold.
    std::assert_eq!(
      <super::TsNull as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::Null)
    );
  }

  #[test]
  fn a_comparison_with_null_keeps_the_reads_of_its_value()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `null === text`, with `text` a declared constant, prints `null === text` and reads `text` once.
    // Justification: a comparison that lost its value's reads would let a value from a closed scope be compared without
    // the scope check refusing it.
    crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let text = b.constant("text", &b.string("a"))?;
        let same = b.null().strict_eq_value(&text);
        std::assert_eq!(same.refs(), text.refs());
        b.constant("same", &same)?;
        std::result::Result::Ok(())
      },
    )
    .map(|_| ())
  }
}
