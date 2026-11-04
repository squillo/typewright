//! `Precedence`: how tightly each expression binds, the one input to the printer's parentheses.
//!
//! The model has no parenthesis node: the printer adds parentheses exactly where the grammar needs
//! them to read the tree back, decided from this order alone, so one value has one printed form
//! (SQUILLO_BOOK ch15 §151, injective) and a caller never formats grouping. The levels follow
//! ECMA-262's expression grammar, weakest first; `derive(PartialOrd, Ord)` orders them by
//! declaration. This is the TypeScript/JavaScript printer's table (crate-private); the Python printer
//! (W5-HERMES) owns its own.
//!
//! A node binds the same in both projections: an erased slot (an annotation) never sits where it
//! could change grouping, so the table takes no projection. There is no type-assertion row because
//! the model has no `as` node (F3). If one is ever added, note that TypeScript parses `as` at
//! relational precedence (`a === x as T` is `a === (x as T)`); a row ranking it lower would only add
//! parentheses, never remove them.
//!
//! Revision History
//! - 2026-10-15T19:50:00Z @AI(PRD-875 M1A + M1B partial, the subset the first generated seam needs):
//!   NEW. Eight levels, `Precedence::of` (projection-aware for a type assertion) and `of_binary`.
//! - 2026-10-15T20:30:00Z @AI(PRD-875 M1A + M1B partial, review fix): the type-assertion arm and
//!   `of`'s `projection` parameter are gone with `Expr::TypeAssertion`, and so is the false claim that
//!   TypeScript binds `as` like an assignment. `Expr::DomClass` binds as a primary.
//! - 2026-10-20T00:00:00Z @AI(PRD-608-EXT ONS-6, the verify-card seam): `Additive` inserted between
//!   `Relational` and `Unary` (the grammar's place for `+`; this enum is crate-private and ordered
//!   by declaration, so the insertion is the correctness, not a break), `of_binary(Add)`, and
//!   `Expr::Object` as a primary.
//! - 2026-11-01T15:14:57Z @AI(PRD-875-EXT P11 step A1): `Conditional` inserted between `Assignment` and `LogicalOr` (the grammar's place for
//!   `a ? b : c`: tighter than an assignment or an arrow, looser than every binary operator; the enum is
//!   crate-private and ordered by declaration, so the insertion is the correctness, as `Additive`'s was), and
//!   `Precedence::of` for `Expr::Conditional`. No existing assertion changed.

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
  /// `instanceof`.
  Relational,
  /// `+`.
  Additive,
  /// A prefix operator, and a negative number literal (its `-` is a prefix).
  Unary,
  /// A call or a member access.
  Call,
  /// A name, a literal, a non-finite number's global read, a DOM class read.
  Primary,
}

impl Precedence {
  /// The binding strength of `expr` as the printer writes it.
  pub(crate) fn of(expr: &crate::domain::ts_module::expr::Expr) -> Precedence {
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
      | crate::domain::ts_module::expr::Expr::Call { .. } => Precedence::Call,
      crate::domain::ts_module::expr::Expr::Arrow { .. }
      | crate::domain::ts_module::expr::Expr::Assign { .. } => Precedence::Assignment,
      crate::domain::ts_module::expr::Expr::Conditional { .. } => Precedence::Conditional,
      crate::domain::ts_module::expr::Expr::Unary { .. } => Precedence::Unary,
      crate::domain::ts_module::expr::Expr::Binary { op, .. } => Precedence::of_binary(*op),
    }
  }

  /// The binding strength of an infix operator (ECMA-262's expression grammar).
  pub(crate) const fn of_binary(op: crate::domain::ts_module::binary_op::BinaryOp) -> Precedence {
    match op {
      crate::domain::ts_module::binary_op::BinaryOp::StrictEquals
      | crate::domain::ts_module::binary_op::BinaryOp::StrictNotEquals => Precedence::Equality,
      crate::domain::ts_module::binary_op::BinaryOp::And => Precedence::LogicalAnd,
      crate::domain::ts_module::binary_op::BinaryOp::Or => Precedence::LogicalOr,
      crate::domain::ts_module::binary_op::BinaryOp::InstanceOf => Precedence::Relational,
      crate::domain::ts_module::binary_op::BinaryOp::Add => Precedence::Additive,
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
      | crate::domain::ts_module::literal::Literal::Null => Precedence::Primary,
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
}
