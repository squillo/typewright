//! `TsString`: TypeScript's `string`.
//!
//! `ts_type` is `string` (`TsType::String`). Until the model's type was in HEAD this marker reported "no spelling
//! yet" and a string parameter was refused as `Unannotatable`; Scott's word "Yes, spell all three" (2026-11-19) made
//! the one-line change, with `number` and `boolean`. `concat` joins two strings with `+`; it takes a string only, so
//! `'a' + 1`, which JavaScript would coerce, has no constructor.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): NEW.
//! - 2026-11-19T01:07:53Z @AI(PRD-875-EXT TW-11, record read, on Scott's word "Yes, spell all three"): `ts_type` is `Some(TsType::String)`, the model's type being in HEAD; the test pins the spelling (it pinned `None`, as its justification said it would until this wiring).
//! - 2026-11-19T14:55:20Z @AI(PRD-875-EXT, the typed layer's move, on Scott's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-12-01T01:35:14Z @AI(PRD-875-EXT tour gap G1, on Scott's ruling "`Ex<TsString>::concat` (Recommended)"): `concat`, `left + right` on two strings, appended LAST; its tests, appended LAST.

/// TypeScript's `string`.
#[derive(Debug)]
pub enum TsString {}

impl crate::rust::seal::Seal for TsString {}

impl crate::rust::ty::Ty for TsString {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    std::option::Option::Some(crate::domain::ts_module::types::TsType::String)
  }
}

impl crate::rust::non_null::NonNull for TsString {}

impl<'s> crate::rust::ex::Ex<'s, TsString> {
  /// `self + other`: the two strings joined, `self` first.
  ///
  /// Both operands are strings, so `+` is concatenation and never addition or a coercion. The value reads every
  /// declaration either operand reads, `self`'s first.
  pub fn concat(
    &self,
    other: &crate::rust::ex::Ex<'s, TsString>,
  ) -> crate::rust::ex::Ex<'s, TsString> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::binary(
        crate::domain::ts_module::binary_op::BinaryOp::Add,
        self.expr().clone(),
        other.expr().clone(),
      ),
      [self.refs(), other.refs()].concat(),
    )
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_string_is_spelled_string() {
    // Test: the marker spells `string`.
    // Justification: every annotation of a string (a parameter, a `let`, a record's values) is derived from here.
    std::assert_eq!(
      <super::TsString as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::String)
    );
  }

  #[test]
  fn concat_prints_a_plus_with_the_left_operand_first_and_keeps_a_right_grouping()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `a.concat(&b)` prints `a + b`, left operand first; a chain built to the left prints with no parentheses and
    // one built to the right keeps them.
    // Justification: the joined text depends on the order, and the printer must keep the tree the builder made; `+`
    // is left-associative, so only a right-nested join needs its parentheses.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let visitor = b.constant("visitor", &b.string("Ada"))?;
        b.constant("greeting", &b.string("Hello, ").concat(&visitor))?;
        b.constant(
          "left",
          &b.string("a").concat(&b.string("b")).concat(&b.string("c")),
        )?;
        b.constant(
          "right",
          &b.string("a").concat(&b.string("b").concat(&b.string("c"))),
        )?;
        std::result::Result::Ok(())
      },
    )?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(&module).js(),
      "(function () {\n  const visitor = 'Ada';\n  const greeting = 'Hello, ' + visitor;\n  const left = 'a' + 'b' + 'c';\n  const right = 'a' + ('b' + 'c');\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_joined_string_keeps_the_reads_of_both_operands() {
    // Test: a string joined in an `if` body from that body's `inner`, kept and declared after the body closed, is
    // `OutOfScope` naming `inner`, whether `inner` is the left or the right operand.
    // Justification: the value prints both operands, so it carries each one's reads to every statement it reaches; a
    // join that dropped one would let a statement outside the body print a name it cannot see.
    for left in [true, false] {
      let built = crate::rust::script::Script::iife(
        crate::domain::artifact::script_kind::ScriptKind::Classic,
        crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
        |b| {
          let mut kept = std::option::Option::None;
          b.if_(&b.boolean(true), |inner| {
            let read = inner.constant("inner", &inner.string("x"))?;
            let plain = inner.string("y");
            kept = std::option::Option::Some(if left {
              read.concat(&plain)
            } else {
              plain.concat(&read)
            });
            std::result::Result::Ok(())
          })?;
          b.constant("joined", &kept.expect("the body runs once"))?;
          std::result::Result::Ok(())
        },
      );
      std::assert_eq!(
        built.err(),
        std::option::Option::Some(crate::error::build_error::BuildError::OutOfScope {
          ident: std::string::String::from("inner"),
        }),
        "left {left}"
      );
    }
  }
}
