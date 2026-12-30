//! The number operators: `minus_number`, `times_number`, `divided_by_number`, `remainder_number`, `at_least_number`
//! and `at_most_number`, each in one calculation (Phase D step (b), the number operators).
//!
//! Downstream computes with `-`, `*`, `/` and `%` and bounds a number with `>=` and `<=`. The program splits an
//! amount into whole shares, doubles one and checks it against both bounds:
//!
//! ```text
//! (function () {
//!   const invest = 2500;
//!   const share = 7;
//!   const rest = invest % share;
//!   const whole = (invest - rest) / share;
//!   const doubled = whole * 2;
//!   const enough = doubled >= 100;
//!   const within = doubled <= 5000;
//! })();
//! ```
//!
//! The program is byte-pinned in both projections and in its audit projection, and written to the corpus with its
//! typed-layer label.
//!
//! Revision History
//! - 2026-12-30T04:15:00Z @AI(typewright-v1 0.2.0 Phase D step (b), number operators): NEW.

/// The program's TypeScript.
const TYPESCRIPT: &str = "(function () {\n  const invest = 2500;\n  const share = 7;\n  const rest = invest % share;\n  const whole = (invest - rest) / share;\n  const doubled = whole * 2;\n  const enough = doubled >= 100;\n  const within = doubled <= 5000;\n})();\n";

/// The program's JavaScript: the TypeScript without its annotations, which it has none of.
const JAVASCRIPT: &str = TYPESCRIPT;

/// The audit projection: every binding annotated with the type the typed layer gave it.
const AUDITED: &str = "(function () {\n  const invest: number = 2500;\n  const share: number = 7;\n  const rest: number = invest % share;\n  const whole: number = (invest - rest) / share;\n  const doubled: number = whole * 2;\n  const enough: boolean = doubled >= 100;\n  const within: boolean = doubled <= 5000;\n})();\n";

/// The program: an amount split into whole shares, one doubled and bounded.
fn number_operators() -> std::result::Result<
  typewright::rust::program::Program,
  typewright::error::build_error::BuildError,
> {
  typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let invest = b.constant("invest", &b.number(2500.0))?;
      let share = b.constant("share", &b.number(7.0))?;
      let rest = b.constant("rest", &invest.remainder_number(&share))?;
      let whole = b.constant(
        "whole",
        &invest.minus_number(&rest).divided_by_number(&share),
      )?;
      let doubled = b.constant("doubled", &whole.times_number(&b.number(2.0)))?;
      b.constant("enough", &doubled.at_least_number(&b.number(100.0)))?;
      b.constant("within", &doubled.at_most_number(&b.number(5000.0)))?;
      std::result::Result::Ok(())
    },
  )
}

#[test]
fn each_number_operator_prints_its_operands_in_order_and_is_emitted_for_the_oracle()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: the program prints each operator between its operands in order, a difference on the left of `/` in
  // parentheses, byte for byte in both projections; its audit projection types each arithmetic result `number` and
  // each bound `boolean`; and the pair the corpus holds, with its typed-layer label, is the pair compiled.
  // Justification: an operator of two numbers is checked by TypeScript as one, and a grouping lost would compute
  // another amount; the oracle and the pinned TypeScript compiler check the written pair independently.
  let module = number_operators()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), TYPESCRIPT);
  std::assert_eq!(artifact.js(), JAVASCRIPT);
  std::assert_eq!(artifact.audit_ts(), AUDITED);
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("typed_number_operators", module.module())?;
  std::assert_eq!(std::fs::read_to_string(&typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(&javascript)?, artifact.js());
  std::assert_eq!(
    std::fs::read_to_string(typescript.with_extension("audit.ts"))?,
    artifact.audit_ts()
  );
  std::assert_eq!(
    std::fs::read_to_string(typescript.with_extension("layer"))?,
    "typed\n"
  );
  std::result::Result::Ok(())
}
