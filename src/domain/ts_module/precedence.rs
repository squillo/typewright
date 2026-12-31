//! `Precedence`: how tightly each expression binds, the one input to the printer's parentheses.
//!
//! The model has no parenthesis node: the printer adds parentheses exactly where the grammar needs
//! them to read the tree back, decided from this order alone, so one value has one printed form
//! (the design book ch15 §151, injective) and a caller never formats grouping. The levels follow
//! ECMA-262's expression grammar, weakest first; `derive(PartialOrd, Ord)` orders them by
//! declaration. This is the TypeScript/JavaScript printer's table (crate-private); the Python printer
//! (W5-HERMES) owns its own.
//!
//! A node binds the same in both projections: an erased slot (an annotation) never sits where it
//! could change grouping, so the table takes no projection. A type assertion (`Expr::As`) prints inside its own
//! parentheses, so it is a primary to what holds it; inside them its value is grouped at comparison level
//! or looser, because TypeScript parses `as` at relational precedence (`a === x as T` is `a === (x as T)`).
//!
//! Revision History
//! - 2026-10-15T19:50:00Z @AI(typewright-v1 M1A + M1B partial, the subset the first generated seam needs):
//!   NEW. Eight levels, `Precedence::of` (projection-aware for a type assertion) and `of_binary`.
//! - 2026-10-15T20:30:00Z @AI(typewright-v1 M1A + M1B partial, review fix): the type-assertion arm and
//!   `of`'s `projection` parameter are gone with `Expr::TypeAssertion`, and so is the false claim that
//!   TypeScript binds `as` like an assignment. `Expr::DomClass` binds as a primary.
//! - 2026-10-20T00:00:00Z @AI(PRD-608-EXT ONS-6, the verify-card seam): `Additive` inserted between
//!   `Relational` and `Unary` (the grammar's place for `+`; this enum is crate-private and ordered
//!   by declaration, so the insertion is the correctness, not a break), `of_binary(Add)`, and
//!   `Expr::Object` as a primary.
//! - 2026-11-01T15:14:57Z @AI(typewright-v1 P11 step A1): `Conditional` inserted between `Assignment` and `LogicalOr` (the grammar's place for
//!   `a ? b : c`: tighter than an assignment or an arrow, looser than every binary operator; the enum is
//!   crate-private and ordered by declaration, so the insertion is the correctness, as `Additive`'s was), and
//!   `Precedence::of` for `Expr::Conditional`. No existing assertion changed.
//! - 2026-11-08T20:51:44Z @AI(typewright-v1 W6 landing lane E): `of_binary(GreaterThan)` is `Relational` (with `instanceof`); `Precedence::of` ranks `Expr::Construct` at `Call`
//!   (`new Foo()` is a member expression in the grammar, as a call and a member access are) and `Expr::Array` at `Primary`. No level added or moved; no existing assertion changed.
//! - 2026-11-14T15:05:00Z @AI(a consumer calculator seam, the owner 2026-11-14: "Fold it into rung-6"): `Multiplicative`
//!   inserted between `Additive` and `Unary` (the grammar's place for `*`, `/` and `%`; the enum is crate-private and ordered by
//!   declaration, so the insertion is the correctness, as `Additive`'s and `Conditional`'s were); `of_binary(Subtract)` is
//!   `Additive` and `of_binary(Multiply | Divide | Remainder)` is `Multiplicative`; one new test. No existing assertion changed.
//! - 2026-11-15T03:05:00Z @AI(typewright-v1 TW-11 S1, L6): `of_binary` ranks the three comparisons `Relational`; `Precedence::of` ranks a `<` expression `Primary`, because it prints its own parentheses.
//! - 2026-11-15T04:15:00Z @AI(typewright-v1 TW-11 S1, L2): `Expr::AsyncArrow` ranks `Assignment`, like an arrow; `Expr::Await` ranks `Unary`, like `typeof`.
//! - 2026-11-17T01:00:00Z @AI(typewright-v1 TW-11 L3): `Expr::Template` ranks `Primary`.
//! - 2026-11-17T17:00:00Z @AI(typewright-v1 TW-11 L5): `of_binary(Coalesce)` is `LogicalOr`; the printer adds the grouping the grammar demands beside `&&` and `||`.
//! - 2026-11-17T18:00:00Z @AI(typewright-v1 TW-11 L5): the optional link `?.` (`Expr::OptionalMember`).
//! - 2026-11-17T21:40:00Z @AI(typewright-v1 TW-11 L4): a computed member (`Reference::Index`) binds as a member, at `Call`.
//! - 2026-11-17T23:00:00Z @AI(typewright-v1 TW-11 L6): the `Exponentiation` level between `Multiplicative` and `Unary`; `In` is `Relational`.
//! - 2026-11-18T02:00:00Z @AI(typewright-v1 TW-11 L10): `Expr::As` is `Primary`: it prints inside its own parentheses.
//! - 2026-11-18T02:30:00Z @AI(typewright-v1 TW-11 L8): `Expr::This` is `Primary`; the module paragraph that said there is no `as` node now says how `Expr::As` binds.
//! - 2026-11-18T04:40:00Z @AI(typewright-v1 TW-11 L5 follow-up): `Expr::OptionalCall` is `Call`, as the optional link is.
//! - 2026-11-18T21:50:53Z @AI(typewright-v1 TW-11, typed index): `undefined` is a primary.
//! - 2026-11-20T04:25:56Z @AI(typewright-v1 TW-10 E2, the capability audit, on the owner's rulings "Root and chain", "Typed crossing marker", "Stmt marker too" and "Port + two adapters"): `Expr::Crossing` binds as its value does.
//! - 2026-11-20T16:21:14Z @AI(typewright-v1 TW-10 E8 stage 2, on the owner's ruling "Generic now, Page in core"): `Precedence::of` takes an expression in any vocabulary; no level changes.
//! - 2026-11-28T17:33:07Z @AI(typewright-v1 iteration landing I1, on the owner's ruling "Expression body when it can"): `Expr::ValueArrow` binds as an arrow does (`Assignment`), its arm appended last.
//! - 2026-11-28T21:05:19Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): Support consumer-declared globals and constant script URLs.
//! - 2026-11-28T22:15:43Z @AI(typewright-v1 TW-11 typed async, on the owner's ruling "Expression body when it can"): rank the async value arrow as an assignment.
//! - 2026-12-05T01:48:55Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `Expr::DynamicImport` is `Primary`: it prints inside its own parentheses.
//! - 2026-12-05T21:49:13Z @AI(typewright-v1 19-char-class, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `Expr::Regex` is Primary.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-08T14:29:17Z @AI(founder-invite lane, run-time dynamic import): `Expr::DynamicImportComputed` is `Primary`, appended last: it prints inside its own parentheses, as `DynamicImport` does, whatever its specifier binds as; a test, appended last. No level added or moved; no existing assertion changed.
//! - 2026-12-31T03:17:17Z @AI(typewright-v1 0.2.0 Phase D step (b), the optional index the web i18n store asked for (ICONS ask 2), under TW-11's optional chaining): an optional index binds as a call does, as the other links of the chain do.

/// A binding strength, weakest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Precedence {
  /// An assignment and an arrow function.
  Assignment,
  /// `test ? consequent : alternate`.
  Conditional,
  /// `||`.
  LogicalOr,
  /// `&&`.
  LogicalAnd,
  /// `===`, `!==`.
  Equality,
  /// `instanceof` and `>`.
  Relational,
  /// `+`, `-`.
  Additive,
  /// `*`, `/`, `%`.
  Multiplicative,
  /// `**`, right-associative (TW-11 L6; inserted in grammar order, as `Multiplicative` was).
  Exponentiation,
  /// A prefix operator, and a negative number literal (its `-` is a prefix).
  Unary,
  /// A call, a member access or a `new` with arguments.
  Call,
  /// A name, a literal, a non-finite number's global read, a DOM class read, an object literal, an array literal.
  Primary,
}

impl Precedence {
  /// The binding strength of `expr` as the printer writes it.
  pub(crate) fn of<V: crate::domain::ts_module::vocabulary::Vocabulary>(
    expr: &crate::domain::ts_module::expr::Expr<V>,
  ) -> Precedence {
    match expr {
      crate::domain::ts_module::expr::Expr::Literal(literal) => Precedence::of_literal(literal),
      crate::domain::ts_module::expr::Expr::Reference(
        crate::domain::ts_module::reference::Reference::Name(_),
      )
      | crate::domain::ts_module::expr::Expr::DomClass(_)
      | crate::domain::ts_module::expr::Expr::Object(_) => Precedence::Primary,
      crate::domain::ts_module::expr::Expr::Reference(
        crate::domain::ts_module::reference::Reference::Member { .. },
      )
      | crate::domain::ts_module::expr::Expr::Reference(
        crate::domain::ts_module::reference::Reference::Index { .. },
      )
      | crate::domain::ts_module::expr::Expr::Call { .. } => Precedence::Call,
      crate::domain::ts_module::expr::Expr::Arrow { .. }
      | crate::domain::ts_module::expr::Expr::Assign { .. } => Precedence::Assignment,
      crate::domain::ts_module::expr::Expr::Conditional { .. } => Precedence::Conditional,
      crate::domain::ts_module::expr::Expr::Unary { .. } => Precedence::Unary,
      // A `<` comparison prints inside its own parentheses (see `BinaryOp::LessThan`), so it is a primary
      // to whatever holds it and no second pair is ever added.
      crate::domain::ts_module::expr::Expr::Binary {
        op: crate::domain::ts_module::binary_op::BinaryOp::LessThan,
        ..
      } => Precedence::Primary,
      crate::domain::ts_module::expr::Expr::Binary { op, .. } => Precedence::of_binary(*op),
      crate::domain::ts_module::expr::Expr::Construct { .. } => Precedence::Call,
      crate::domain::ts_module::expr::Expr::Array(_) => Precedence::Primary,
      crate::domain::ts_module::expr::Expr::AsyncArrow { .. } => Precedence::Assignment,
      crate::domain::ts_module::expr::Expr::Await(_) => Precedence::Unary,
      crate::domain::ts_module::expr::Expr::Template { .. } => Precedence::Primary,
      crate::domain::ts_module::expr::Expr::OptionalMember { .. } => Precedence::Call,
      // An assertion prints inside its own parentheses (see `Expr::As`), so it is a primary to what holds it.
      crate::domain::ts_module::expr::Expr::As { .. } => Precedence::Primary,
      crate::domain::ts_module::expr::Expr::This => Precedence::Primary,
      crate::domain::ts_module::expr::Expr::OptionalCall { .. } => Precedence::Call,
      // The mark prints nothing, so it binds as its value does.
      crate::domain::ts_module::expr::Expr::Crossing { value, .. } => Precedence::of(value),
      crate::domain::ts_module::expr::Expr::ValueArrow { .. } => Precedence::Assignment,
      crate::domain::ts_module::expr::Expr::ForeignGlobal(_) => Precedence::Primary,
      crate::domain::ts_module::expr::Expr::AsyncValueArrow { .. } => Precedence::Assignment,
      // A dynamic import prints inside its own parentheses (see `Expr::DynamicImport`), as an assertion does.
      crate::domain::ts_module::expr::Expr::DynamicImport(_) => Precedence::Primary,
      crate::domain::ts_module::expr::Expr::Regex(_) => Precedence::Primary,
      // A run-time specifier's import prints inside the same parentheses as a sealed one's (see
      // `Expr::DynamicImportComputed`), whatever its specifier binds as.
      crate::domain::ts_module::expr::Expr::DynamicImportComputed(_) => Precedence::Primary,
      crate::domain::ts_module::expr::Expr::OptionalIndex { .. } => Precedence::Call,
    }
  }

  /// The binding strength of an infix operator (ECMA-262's expression grammar).
  pub(crate) const fn of_binary(op: crate::domain::ts_module::binary_op::BinaryOp) -> Precedence {
    match op {
      crate::domain::ts_module::binary_op::BinaryOp::StrictEquals
      | crate::domain::ts_module::binary_op::BinaryOp::StrictNotEquals => Precedence::Equality,
      crate::domain::ts_module::binary_op::BinaryOp::And => Precedence::LogicalAnd,
      crate::domain::ts_module::binary_op::BinaryOp::Or => Precedence::LogicalOr,
      crate::domain::ts_module::binary_op::BinaryOp::Coalesce => Precedence::LogicalOr,
      crate::domain::ts_module::binary_op::BinaryOp::InstanceOf => Precedence::Relational,
      crate::domain::ts_module::binary_op::BinaryOp::Add => Precedence::Additive,
      crate::domain::ts_module::binary_op::BinaryOp::GreaterThan => Precedence::Relational,
      crate::domain::ts_module::binary_op::BinaryOp::LessThan
      | crate::domain::ts_module::binary_op::BinaryOp::LessThanOrEqual
      | crate::domain::ts_module::binary_op::BinaryOp::GreaterThanOrEqual => Precedence::Relational,
      crate::domain::ts_module::binary_op::BinaryOp::Subtract => Precedence::Additive,
      crate::domain::ts_module::binary_op::BinaryOp::Multiply
      | crate::domain::ts_module::binary_op::BinaryOp::Divide
      | crate::domain::ts_module::binary_op::BinaryOp::Remainder => Precedence::Multiplicative,
      crate::domain::ts_module::binary_op::BinaryOp::Exponent => Precedence::Exponentiation,
      crate::domain::ts_module::binary_op::BinaryOp::In => Precedence::Relational,
    }
  }

  /// A literal binds as a primary, except a negative number, whose `-` is a prefix operator.
  fn of_literal(literal: &crate::domain::ts_module::literal::Literal) -> Precedence {
    match literal {
      crate::domain::ts_module::literal::Literal::Number(value)
        if value.is_sign_negative() && !value.is_nan() =>
      {
        Precedence::Unary
      }
      crate::domain::ts_module::literal::Literal::Number(_)
      | crate::domain::ts_module::literal::Literal::String(_)
      | crate::domain::ts_module::literal::Literal::Boolean(_)
      | crate::domain::ts_module::literal::Literal::Null
      | crate::domain::ts_module::literal::Literal::Undefined => Precedence::Primary,
    }
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_levels_are_ordered_weakest_first() {
    // Test: the derived order runs from assignment up to primary.
    // Justification: the printer compares levels with `<`; the declaration order is the grammar.
    std::assert!(super::Precedence::Assignment < super::Precedence::LogicalOr);
    std::assert!(super::Precedence::LogicalOr < super::Precedence::LogicalAnd);
    std::assert!(super::Precedence::LogicalAnd < super::Precedence::Equality);
    std::assert!(super::Precedence::Equality < super::Precedence::Relational);
    std::assert!(super::Precedence::Relational < super::Precedence::Additive);
    std::assert!(super::Precedence::Additive < super::Precedence::Unary);
    std::assert!(super::Precedence::Unary < super::Precedence::Call);
    std::assert!(super::Precedence::Call < super::Precedence::Primary);
  }

  #[test]
  fn the_comparisons_are_relational_and_a_less_than_is_its_own_group() {
    // Test: `<`, `<=` and `>=` rank their operands at the relational level; a `<` expression itself ranks as a
    // primary, and a `<=` expression at the relational level.
    // Justification: the operand level decides the groups inside; the `<` prints its own parentheses, so a
    // holder must never add a second pair, and the other comparisons group like `>`.
    type Op = crate::domain::ts_module::binary_op::BinaryOp;
    for op in [Op::LessThan, Op::LessThanOrEqual, Op::GreaterThanOrEqual] {
      std::assert_eq!(
        super::Precedence::of_binary(op),
        super::Precedence::Relational
      );
    }
    let operand = || crate::domain::ts_module::expr::Expr::number(1.0);
    let less = crate::domain::ts_module::expr::Expr::binary(Op::LessThan, operand(), operand());
    std::assert_eq!(super::Precedence::of(&less), super::Precedence::Primary);
    let at_most =
      crate::domain::ts_module::expr::Expr::binary(Op::LessThanOrEqual, operand(), operand());
    std::assert_eq!(
      super::Precedence::of(&at_most),
      super::Precedence::Relational
    );
  }

  #[test]
  fn the_operators_bind_in_grammar_order() {
    // Test: `||` < `&&` < `===` = `!==` < `instanceof` < `+`.
    // Justification: a wrong order prints a program that parses into a different tree.
    let level = super::Precedence::of_binary;
    let or = level(crate::domain::ts_module::binary_op::BinaryOp::Or);
    let and = level(crate::domain::ts_module::binary_op::BinaryOp::And);
    let equals = level(crate::domain::ts_module::binary_op::BinaryOp::StrictEquals);
    let not_equals = level(crate::domain::ts_module::binary_op::BinaryOp::StrictNotEquals);
    let instance_of = level(crate::domain::ts_module::binary_op::BinaryOp::InstanceOf);
    let add = level(crate::domain::ts_module::binary_op::BinaryOp::Add);
    std::assert!(or < and && and < equals && equals == not_equals && equals < instance_of);
    std::assert!(
      instance_of < add,
      "`a + b instanceof C` is `(a + b) instanceof C`"
    );
  }

  #[test]
  fn a_negative_number_binds_as_a_prefix_and_nan_as_a_primary() {
    // Test: `-1`, `-0` and `-Infinity` are unary; `1`, `NaN` and `Infinity` are primary.
    // Justification: `(-1).x` needs its parentheses for the sign; `NaN` is a plain global read.
    let level =
      |value: f64| super::Precedence::of(&crate::domain::ts_module::expr::Expr::number(value));
    std::assert_eq!(level(-1.0), super::Precedence::Unary);
    std::assert_eq!(level(-0.0), super::Precedence::Unary);
    std::assert_eq!(level(f64::NEG_INFINITY), super::Precedence::Unary);
    std::assert_eq!(level(1.0), super::Precedence::Primary);
    std::assert_eq!(level(f64::NAN), super::Precedence::Primary);
    std::assert_eq!(level(f64::INFINITY), super::Precedence::Primary);
  }

  #[test]
  fn assignments_and_arrows_bind_loosest_and_a_dom_class_tightest() {
    // Test: an assignment and an arrow are assignment-level; a DOM class read is a primary.
    // Justification: the printer groups an assignment or an arrow wherever it is an operand, a
    // member object or a callee, and never groups a class read.
    let ident = |text: &str| match crate::domain::js_literal::js_ident::JsIdent::new(text) {
      std::result::Result::Ok(ident) => ident,
      std::result::Result::Err(refusal) => std::panic!("fixture name {text:?}: {refusal}"),
    };
    let assign = crate::domain::ts_module::expr::Expr::assign(
      crate::domain::ts_module::reference::Reference::name(ident("a")),
      crate::domain::ts_module::expr::Expr::ident(ident("b")),
    );
    let arrow = crate::domain::ts_module::expr::Expr::arrow(
      std::vec![],
      std::option::Option::None,
      std::vec![],
    );
    let class = crate::domain::ts_module::expr::Expr::dom_class(
      crate::domain::ts_module::dom_interface::DomInterface::Element,
    );
    std::assert_eq!(
      super::Precedence::of(&assign),
      super::Precedence::Assignment
    );
    std::assert_eq!(super::Precedence::of(&arrow), super::Precedence::Assignment);
    std::assert_eq!(super::Precedence::of(&class), super::Precedence::Primary);
  }

  #[test]
  fn a_conditional_binds_tighter_than_an_assignment_and_looser_than_every_operator() {
    // Test: a conditional is `Conditional`, which sits above `Assignment` and below `LogicalOr`, the loosest
    // binary operator.
    // Justification: `a = b ? c : d` assigns the conditional and `a || b ? c : d` tests the `||`; the printer
    // groups from this order alone, so a level in the wrong place prints a different tree.
    let conditional = crate::domain::ts_module::expr::Expr::conditional(
      crate::domain::ts_module::expr::Expr::boolean(true),
      crate::domain::ts_module::expr::Expr::boolean(false),
      crate::domain::ts_module::expr::Expr::null(),
    );
    std::assert_eq!(
      super::Precedence::of(&conditional),
      super::Precedence::Conditional
    );
    std::assert!(super::Precedence::Assignment < super::Precedence::Conditional);
    std::assert!(super::Precedence::Conditional < super::Precedence::LogicalOr);
    std::assert!(
      super::Precedence::Conditional
        < super::Precedence::of_binary(crate::domain::ts_module::binary_op::BinaryOp::Or)
    );
  }

  #[test]
  fn greater_than_is_relational_with_instanceof() {
    // Test: `>` is at the same level as `instanceof`, above equality and below addition.
    // Justification: `a === b > c` groups the `>` (equality is looser), `a + b > c` groups the sum (addition is
    // tighter), and `a instanceof B > c` is left-associative at one level; the printer groups from this order alone.
    let level = super::Precedence::of_binary;
    let greater = level(crate::domain::ts_module::binary_op::BinaryOp::GreaterThan);
    let instance_of = level(crate::domain::ts_module::binary_op::BinaryOp::InstanceOf);
    let equals = level(crate::domain::ts_module::binary_op::BinaryOp::StrictEquals);
    let add = level(crate::domain::ts_module::binary_op::BinaryOp::Add);
    std::assert_eq!(greater, super::Precedence::Relational);
    std::assert_eq!(greater, instance_of);
    std::assert!(equals < greater && greater < add);
  }

  #[test]
  fn a_construct_binds_as_a_call_and_an_array_as_a_primary() {
    // Test: `new Foo()` is `Call` (the level of a call and a member access) and `[a]` is `Primary`; a `Binary` over
    // a `>` reads the relational level through `of`.
    // Justification: the printer never parenthesizes a construct used as a member object or a callee
    // (`new Foo().bar`, `new Foo()()`), and never parenthesizes an array; a construct ranked lower would print
    // `(new Foo()).bar` and one ranked higher than a call could not be a callee.
    let ident = |text: &str| match crate::domain::js_literal::js_ident::JsIdent::new(text) {
      std::result::Result::Ok(ident) => crate::domain::ts_module::expr::Expr::ident(ident),
      std::result::Result::Err(refusal) => std::panic!("fixture name {text:?}: {refusal}"),
    };
    let construct = crate::domain::ts_module::expr::Expr::construct(ident("Foo"), std::vec![]);
    let array = crate::domain::ts_module::expr::Expr::array(std::vec![ident("a")]);
    let greater = crate::domain::ts_module::expr::Expr::binary(
      crate::domain::ts_module::binary_op::BinaryOp::GreaterThan,
      ident("a"),
      ident("b"),
    );
    std::assert_eq!(super::Precedence::of(&construct), super::Precedence::Call);
    std::assert_eq!(super::Precedence::of(&array), super::Precedence::Primary);
    std::assert_eq!(
      super::Precedence::of(&greater),
      super::Precedence::Relational
    );
  }

  #[test]
  fn arithmetic_binds_in_grammar_order() {
    // Test: `-` is at `+`'s level; `*`, `/` and `%` share one level, above addition and below a prefix operator.
    // Justification: `a - b * c` must group the product, `a * -1` must not group the negative literal, and
    // `a - (b - c)` keeps its group because the operators are left-associative at one level; the printer decides
    // every one of those from this order alone.
    let level = super::Precedence::of_binary;
    let add = level(crate::domain::ts_module::binary_op::BinaryOp::Add);
    let subtract = level(crate::domain::ts_module::binary_op::BinaryOp::Subtract);
    let multiply = level(crate::domain::ts_module::binary_op::BinaryOp::Multiply);
    let divide = level(crate::domain::ts_module::binary_op::BinaryOp::Divide);
    let remainder = level(crate::domain::ts_module::binary_op::BinaryOp::Remainder);
    std::assert_eq!(subtract, add);
    std::assert_eq!(multiply, super::Precedence::Multiplicative);
    std::assert_eq!(divide, multiply);
    std::assert_eq!(remainder, multiply);
    std::assert!(add < multiply && multiply < super::Precedence::Unary);
  }

  #[test]
  fn a_computed_dynamic_import_binds_as_a_primary_whatever_its_specifier_binds_as() {
    // Test: the import of `a + b` (additive) and of `a = b` (an assignment, the loosest level) are both `Primary`.
    // Justification: the import prints inside its own parentheses, so an `await` or a member access on it adds no
    // second group; ranked by its specifier instead, `await (import(a + b))` would print a redundant pair.
    type Expr = crate::domain::ts_module::expr::Expr;
    let ident = |text: &str| match crate::domain::js_literal::js_ident::JsIdent::new(text) {
      std::result::Result::Ok(ident) => ident,
      std::result::Result::Err(refusal) => std::panic!("fixture name {text:?}: {refusal}"),
    };
    let sum = Expr::binary(
      crate::domain::ts_module::binary_op::BinaryOp::Add,
      Expr::ident(ident("a")),
      Expr::ident(ident("b")),
    );
    let assigned = Expr::assign(
      crate::domain::ts_module::reference::Reference::name(ident("a")),
      Expr::ident(ident("b")),
    );
    for specifier in [sum, assigned] {
      std::assert_eq!(
        super::Precedence::of(&Expr::dynamic_import_computed(specifier)),
        super::Precedence::Primary
      );
    }
  }
}
