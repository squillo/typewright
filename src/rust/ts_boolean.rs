//! `TsBoolean`: TypeScript's `boolean`, and the logical operators over it.
//!
//! `ts_type` is `boolean` (`TsType::Boolean`); see `ts_string` for why it once had none. `or` and
//! `and` take and return booleans only, so `1 || 2` has no constructor. `choose` is the one value conditional: its test
//! is a boolean, so a truthiness test (`name ? a : b` on a string) has no constructor either. `not` negates a boolean
//! only, so `!name` on a string has none.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW. `or` and `and`.
//! - 2026-10-23T14:25:04Z @AI(typewright-v1 production readiness): tests for and/or operators and nested grouping (and had none).
//! - 2026-11-19T01:07:53Z @AI(typewright-v1 TW-11, record read, on the owner's word "Yes, spell all three"): `ts_type` is `Some(TsType::Boolean)`, the model's type being in HEAD; the test pins the spelling (it pinned `None`, as its justification said it would until this wiring).
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-20T06:29:23Z @AI(typewright-v1 TW-10 E3, the typed environment typestate): the test helper names its block's place, `InPage` (test only).
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-11-30T18:23:01Z @AI(typewright-v1 tour gap G2, on the owner's ruling "`Ex<TsBoolean>::choose` (Recommended)"): `choose`, the value conditional `test ? consequent : alternate`, appended LAST; its tests, appended LAST.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-10T02:52:11Z @AI(typewright-v1 G11-G14 for the STC popup, on the owner's word "CODE EVERYTHING WE CAN!"): `not`, appended LAST: `!x` through `Expr::logical_not`, a compound operand kept in its group; its two tests, appended LAST.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `spelling` in place of `ts_type`.
//! - 2026-12-22T04:03:20Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Where T | null wanted (Recommended)"): `choose`'s alternate is a `&dyn Given<'s, T>`, a `T` or, where `T` is `P | null`, a bare `null`; its consequent stays an exact `&Ex<'s, T>`, which supplies the type, so two bare nulls never make a `P | null`. No printed byte changes; a test of `flag ? name : null`, appended LAST in the tests.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: its reach is `Everywhere`, since it names no DOM interface that lib.webworker.d.ts lacks, so a foreign global of it can be declared for every place.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// TypeScript's `boolean`.
#[derive(Debug)]
pub enum TsBoolean {}

impl crate::rust::seal::Seal for TsBoolean {}

impl crate::rust::ty::Ty for TsBoolean {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(crate::rust::spelling::Spelling::plain(
      crate::domain::ts_module::types::TsType::Boolean,
    ))
  }
}

impl crate::rust::non_null::NonNull for TsBoolean {}

impl<'s> crate::rust::ex::Ex<'s, TsBoolean> {
  /// `self || other`.
  pub fn or(
    &self,
    other: &crate::rust::ex::Ex<'s, TsBoolean>,
  ) -> crate::rust::ex::Ex<'s, TsBoolean> {
    self.logical(crate::domain::ts_module::binary_op::BinaryOp::Or, other)
  }

  /// `self && other`.
  pub fn and(
    &self,
    other: &crate::rust::ex::Ex<'s, TsBoolean>,
  ) -> crate::rust::ex::Ex<'s, TsBoolean> {
    self.logical(crate::domain::ts_module::binary_op::BinaryOp::And, other)
  }

  /// `self op other` for a logical operator.
  fn logical(
    &self,
    op: crate::domain::ts_module::binary_op::BinaryOp,
    other: &crate::rust::ex::Ex<'s, TsBoolean>,
  ) -> crate::rust::ex::Ex<'s, TsBoolean> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::binary(op, self.expr().clone(), other.expr().clone()),
      [self.refs(), other.refs()].concat(),
    )
  }

  /// `self ? consequent : alternate`: one of two values of one type, chosen by this boolean.
  ///
  /// Both arms are a `T`, so the value is a `T` whichever arm runs; an arm of another type is lifted first (a
  /// `Nullable` arm makes the author lift the other). The consequent is a value of `T`, which supplies the type, and
  /// the alternate is given where a `T` is wanted (`Given`): a `T`, or a bare `null` where `T` is `P | null`, so
  /// `flag ? name : null` is a `string | null` (the owner's ruling "Where T | null wanted (Recommended)"). The value
  /// reads every declaration the test and both arms read, in that order, so it can be used only where all of them are
  /// in scope.
  pub fn choose<T: crate::rust::ty::Ty>(
    &self,
    consequent: &crate::rust::ex::Ex<'s, T>,
    alternate: &dyn crate::rust::given::Given<'s, T>,
  ) -> crate::rust::ex::Ex<'s, T> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::conditional(
        self.expr().clone(),
        consequent.expr().clone(),
        alternate.expr().clone(),
      ),
      [self.refs(), consequent.refs(), alternate.refs()].concat(),
    )
  }

  /// `!self`: the other boolean. The operand keeps its group where `!` binds tighter than it (`!(a && b)`), and
  /// the value keeps the operand's reads.
  pub fn not(&self) -> crate::rust::ex::Ex<'s, TsBoolean> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::logical_not(self.expr().clone()),
      self.refs().to_vec(),
    )
  }
}

#[diagnostic::do_not_recommend]
impl crate::rust::ambient::Ambient for TsBoolean {
  type Reach = crate::rust::everywhere::Everywhere;
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_boolean_is_spelled_boolean() {
    // Test: the marker spells `boolean`.
    // Justification: every annotation of a boolean (a parameter, a `let`, a record's values) is derived from here.
    std::assert_eq!(
      <super::TsBoolean as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::Boolean)
    );
  }

  /// A script that binds `build`'s two operands and prints its JavaScript.
  fn printed(
    build: impl for<'s> FnOnce(
      &mut crate::rust::block::Block<
        's,
        '_,
        crate::rust::ts_void::TsVoid,
        crate::rust::in_page::InPage,
      >,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  ) -> std::result::Result<std::string::String, crate::error::build_error::BuildError> {
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      build,
    )?;
    std::result::Result::Ok(
      crate::domain::compile_native::compile_native(module.module())
        .js()
        .to_string(),
    )
  }

  #[test]
  fn and_and_or_print_their_operators_with_the_left_operand_first()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `a && b` and `a || b` print their own operator, left operand first.
    // Justification: `and` had no test at all; the two share one builder and differ only in the
    // operator, so a swapped operator would change every guard built on them.
    let js = printed(|b| {
      let yes = b.boolean(true);
      let no = b.boolean(false);
      b.constant("both", &yes.and(&no))?;
      b.constant("either", &yes.or(&no))?;
      std::result::Result::Ok(())
    })?;
    std::assert_eq!(
      js,
      "(function () {\n  const both = true && false;\n  const either = true || false;\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_nested_logical_expression_keeps_its_grouping()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `(a || b) && c` prints with its parentheses, not as `a || b && c`.
    // Justification: the two groupings mean different programs; the builder hands the printer a tree, so
    // the printer must keep the structure the builder made.
    let js = printed(|b| {
      let yes = b.boolean(true);
      let no = b.boolean(false);
      b.constant("grouped", &yes.or(&no).and(&yes))?;
      std::result::Result::Ok(())
    })?;
    std::assert_eq!(
      js,
      "(function () {\n  const grouped = (true || false) && true;\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn choose_prints_test_then_both_arms_and_groups_only_a_conditional_test()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `a.choose(&b, &c)` prints `a ? b : c`, test first and the consequent before the alternate; a chosen
    // boolean used as the test of another choice is grouped, and a choice in an arm is not.
    // Justification: swapping the arms gives the other value, and `a ? b : c ? d : e` groups to the right, so only a
    // conditional TEST needs parentheses: without them the printed program would choose differently than the tree.
    let js = printed(|b| {
      let yes = b.boolean(true);
      let no = b.boolean(false);
      b.constant("label", &yes.choose(&b.string("on"), &b.string("off")))?;
      b.constant(
        "nested",
        &yes.choose(&no, &yes).choose(&b.number(1.0), &b.number(2.0)),
      )?;
      b.constant(
        "chain",
        &yes.choose(&b.number(1.0), &no.choose(&b.number(2.0), &b.number(3.0))),
      )?;
      std::result::Result::Ok(())
    })?;
    std::assert_eq!(
      js,
      "(function () {\n  const label = true ? 'on' : 'off';\n  const nested = (true ? false : true) ? 1 : 2;\n  const chain = true ? 1 : false ? 2 : 3;\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_chosen_value_keeps_the_reads_of_its_test_and_both_arms() {
    // Test: a value chosen in an `if` body from that body's `inner`, kept and declared after the body closed, is
    // `OutOfScope` naming `inner`, whether `inner` is the test, the consequent or the alternate.
    // Justification: the value prints all three, so it carries each one's reads to every statement it reaches; a
    // choice that dropped one would let a statement outside the body print a name it cannot see.
    for place in 0..3 {
      let built = crate::rust::script::Script::iife(
        crate::domain::artifact::script_kind::ScriptKind::Classic,
        crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
        |b| {
          let mut kept = std::option::Option::None;
          b.if_(&b.boolean(true), |inner| {
            let read = inner.constant("inner", &inner.boolean(false))?;
            let plain = inner.boolean(true);
            kept = std::option::Option::Some(match place {
              0 => read.choose(&plain, &plain),
              1 => plain.choose(&read, &plain),
              _ => plain.choose(&plain, &read),
            });
            std::result::Result::Ok(())
          })?;
          b.constant("chosen", &kept.expect("the body runs once"))?;
          std::result::Result::Ok(())
        },
      );
      std::assert_eq!(
        built.err(),
        std::option::Option::Some(crate::error::build_error::BuildError::OutOfScope {
          ident: std::string::String::from("inner"),
        }),
        "place {place}"
      );
    }
  }

  #[test]
  fn not_prints_a_bang_and_groups_a_compound_operand()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `not` of a literal prints `!true`; of an `and` prints `!(true && false)`; of an `or` prints
    // `!(false || true)`; of a declared name prints `!flag`; twice prints `!!flag`; and a negation used as an operand
    // of `and` is not grouped (`!flag && true`).
    // Justification: `!` binds tighter than `&&` and `||`, so a compound operand printed without its parentheses
    // would negate only its first operand, and a different program would run; a bare operand needs no group.
    let js = printed(|b| {
      let yes = b.boolean(true);
      let no = b.boolean(false);
      b.constant("plain", &yes.not())?;
      b.constant("both", &yes.and(&no).not())?;
      b.constant("either", &no.or(&yes).not())?;
      let flag = b.constant("flag", &b.boolean(true))?;
      b.constant("named", &flag.not())?;
      b.constant("twice", &flag.not().not())?;
      b.constant("operand", &flag.not().and(&yes))?;
      std::result::Result::Ok(())
    })?;
    std::assert_eq!(
      js,
      "(function () {\n  const plain = !true;\n  const both = !(true && false);\n  const either = !(false || true);\n  const flag = true;\n  const named = !flag;\n  const twice = !!flag;\n  const operand = !flag && true;\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_negated_value_keeps_the_reads_of_its_operand() {
    // Test: the negation of a name declared in an `if` body, kept and declared after the body closed, is
    // `OutOfScope` naming that name.
    // Justification: `!inner` prints the name, so the value must carry its read to every statement it reaches; a
    // negation that dropped it would let a statement outside the body print a name it cannot see.
    let built = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let mut kept = std::option::Option::None;
        b.if_(&b.boolean(true), |inner| {
          let read = inner.constant("inner", &inner.boolean(false))?;
          kept = std::option::Option::Some(read.not());
          std::result::Result::Ok(())
        })?;
        b.constant("negated", &kept.expect("the body runs once"))?;
        std::result::Result::Ok(())
      },
    );
    std::assert_eq!(
      built.err(),
      std::option::Option::Some(crate::error::build_error::BuildError::OutOfScope {
        ident: std::string::String::from("inner"),
      })
    );
  }

  #[test]
  fn choose_takes_a_bare_null_as_the_alternate_of_a_nullable()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `flag.choose(&name.or_null(), &b.null())` prints `flag ? name : null`.
    // Justification: a bare `null` is given where a `string | null` is wanted (the owner's ruling "Where T | null
    // wanted (Recommended)"), and the consequent supplies the type, so TypeScript types the `const` `string | null`,
    // as the Rust type says.
    let js = printed(|b| {
      let flag = b.constant("flag", &b.boolean(true))?;
      let name = b.constant("name", &b.string("a"))?;
      b.constant("maybe", &flag.choose(&name.or_null(), &b.null()))?;
      std::result::Result::Ok(())
    })?;
    std::assert_eq!(
      js,
      "(function () {\n  const flag = true;\n  const name = 'a';\n  const maybe = flag ? name : null;\n})();\n"
    );
    std::result::Result::Ok(())
  }
}
