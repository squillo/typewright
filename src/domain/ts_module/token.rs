//! `Token`: every keyword, punctuator and operator spelling the one printer writes, in one table.
//!
//! The printer never spells a piece of fixed script text inline: punctuators, keywords, the operator
//! spellings of `unary_op::UnaryOp` and `binary_op::BinaryOp`, and the two non-finite global reads
//! all come from this closed table, so each fixed spelling has one home. The DOM interface names have
//! their own one table (`dom_interface::DomInterface::text`), read by the type printer and the
//! `instanceof` class read alike. The operator ENUMS stay language-neutral meanings (the owner's F3);
//! this table is the TypeScript/JavaScript printer's spelling of them, and the Python printer
//! (W5-HERMES) owns its own. The list separator is not here: it is
//! `domain::js_literal::list_separator::LIST_SEPARATOR` (W0-A), the one inline-list home.
//!
//! `NotANumber` and `Infinity` are global READS the number printer writes for a non-finite value;
//! they are safe because no generated binding can shadow them (`JsIdent` refuses both names,
//! `restricted_globals`). No token carries `<` or a line terminator (a test proves it), so the only
//! place a script-data hazard could form between tokens is the writer's boundary, which refuses to.
//! Crate-private: only the printer writes tokens. A new token is a LAST-POSITION variant
//! (the design book ch15 §172).
//!
//! Revision History
//! - 2026-10-15T19:50:00Z @AI(typewright-v1 M1A + M1B partial, the subset the first generated seam needs):
//!   NEW. Punctuators, the statement and literal keywords, `function`, `void`, `as`, the operator
//!   spellings, the sign of a negative number and the two non-finite global reads.
//! - 2026-10-15T20:30:00Z @AI(typewright-v1 M1A + M1B partial, review fix): `As` DELETED with
//!   `Expr::TypeAssertion` (and the keyword test's `as` half with it); `Semicolon`'s doc corrected
//!   (an `if` ends with `}`, like a block); the DOM interface names' own table is named.
//! - 2026-10-20T00:00:00Z @AI(PRD-608-EXT ONS-6, the verify-card seam): four LAST-POSITION tokens the
//!   second generated seam needs: `Plus` (`BinaryOp::Add`), `TypeOf` (`UnaryOp::TypeOf`, a reserved
//!   word), and the three primitive type keywords `StringType`/`NumberType`/`BooleanType` (`TsType::String`/`Number`/`Boolean`,
//!   TypeScript projection only; contextual, not reserved).
//! - 2026-10-23T18:41:00Z @AI(typewright-v1 P1): four LAST-POSITION tokens the ES module form needs:
//!   `Import` and `Export` (reserved words) and `From` and `As` (contextual, so a test pins that
//!   they are NOT reserved).
//! - 2026-11-01T15:13:58Z @AI(typewright-v1 P11 step A1): one LAST-POSITION token, `Question` (`?`, the conditional expression); the
//!   table test lists it (39 tokens); every existing assertion is unchanged.
//! - 2026-11-08T20:52:05Z @AI(typewright-v1 W6 landing lane E): four LAST-POSITION tokens: `GreaterThan` (`>`, `BinaryOp::GreaterThan`), `New` (`new`, a reserved word, `Expr::Construct`),
//!   `OpenBracket` and `CloseBracket` (`[` `]`, `Expr::Array`); the table test lists them (43 tokens) and one new test pins `new` as reserved.
//! - 2026-11-14T15:05:00Z @AI(a consumer calculator seam, the owner 2026-11-14: "Fold it into rung-6"): three LAST-POSITION
//!   tokens, `Star` (`*`, `BinaryOp::Multiply`), `Slash` (`/`, `BinaryOp::Divide`) and `Percent` (`%`, `BinaryOp::Remainder`);
//!   `BinaryOp::Subtract` reuses `Minus`. The table test lists them (46 tokens) and one new test pins the four as one non-word
//!   character each. The printer always spaces a binary operator, so a `/` never meets a `/` or a `*` to open a comment, and a
//!   `-` never meets a `-` to form `--`. Every existing assertion is unchanged.
//! - 2026-11-15T03:05:00Z @AI(typewright-v1 TW-11 S1, L6): three LAST-POSITION tokens, `<`, `<=` and `>=`. The table test is narrowed, with the owner's permission (2026-11-15): `<` is allowed in the two comparison tokens only, and a printer test pins the space after each.
//! - 2026-11-15T04:15:00Z @AI(typewright-v1 TW-11 S1, L2): two LAST-POSITION tokens, `async` and `await`.
//! - 2026-11-15T06:20:00Z @AI(typewright-v1 TW-11 L9): one LAST-POSITION token, `default`.
//! - 2026-11-17T17:00:00Z @AI(typewright-v1 TW-11 L5): one LAST-POSITION token, `??`.
//! - 2026-11-17T18:00:00Z @AI(typewright-v1 TW-11 L5): the optional link `?.` (`Expr::OptionalMember`).
//! - 2026-11-17T19:00:00Z @AI(typewright-v1 TW-11 L7): nine LAST-POSITION tokens for `throw`, `try`/`catch`/`finally`, `for`..`of`, `while`, `break` and `continue`.
//! - 2026-11-17T19:40:00Z @AI(typewright-v1 TW-11 L10): four LAST-POSITION type tokens, `undefined`, `unknown`, `Promise` and `Record`.
//! - 2026-11-17T23:00:00Z @AI(typewright-v1 TW-11 L6): two LAST-POSITION tokens, `**` and `in`.
//! - 2026-11-18T00:00:00Z @AI(typewright-v1 TW-11 L7): two LAST-POSITION tokens, `switch` and `case`.
//! - 2026-11-18T01:00:00Z @AI(typewright-v1 TW-11 L10): one LAST-POSITION token, `any`.
//! - 2026-11-18T02:30:00Z @AI(typewright-v1 TW-11 L8): six LAST-POSITION tokens, `class`, `extends`, `static`, `this`, `super` and `constructor`, and a test that the first five are reserved words.
//! - 2026-11-18T02:50:00Z @AI(typewright-v1 TW-11 L10): one LAST-POSITION token, `NodeListOf`.
//! - 2026-11-18T04:40:00Z @AI(typewright-v1 TW-11 L5 follow-up): docs only: `?.` also opens an optional call's arguments.
//! - 2026-11-18T05:06:00Z @AI(typewright-v1 TW-11, spread): one LAST-POSITION token, `...`.
//! - 2026-11-18T13:21:00Z @AI(typewright-v1 TW-11 L9, type imports): `TypeKeyword` (`type`), appended last; the test list holds it.
//! - 2026-11-18T19:40:00Z @AI(typewright-v1 TW-11, Trusted Types, on the owner's rulings "Always" and "One ambient declaration"): `Var`, `Declare` and `Global` appended last, for the ambient declaration of `trustedTypes`; the test list holds them.
//! - 2026-11-18T21:50:53Z @AI(typewright-v1 TW-11, typed index): `UndefinedType` also spells the value `undefined` (`Literal::Undefined`); the token list keeps one token per spelling.
//! - 2026-11-19T03:57:44Z @AI(typewright-v1, declaration slice, on the owner's rulings "Both" and "Next, after keyed record"): `Interface` (`interface`), appended LAST, with its spelling and its place in the keyword list the token tests read.
//! - 2026-11-26T13:31:07Z @AI(typewright-v1 TW-7 arrays, on the owner's ruling "New `TsReadonlyArray<T>`"): `Readonly` (`readonly`), appended LAST, the type operator of `readonly T[]`; the test list holds it.
//! - 2026-11-27T23:05:48Z @AI(typewright-v1, the arrays ruling name in rustdoc): docs only: `TsReadonlyArray<T>` is in backticks wherever a doc comment names it, as in the ruling name "New `TsReadonlyArray<T>`", since rustdoc reads a bare `<T>` as an unclosed HTML tag and step 5 of verify.sh denies that warning; no other word changed.
//! - 2026-11-29T00:23:23Z @AI(typewright-v1 retiring Switch, on the owner's ruling "Retire it now (Recommended)"): doc only: `Switch` names `Stmt::Match`, the one statement that prints it.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-12T16:45:17Z @AI(typewright-v1 G24-G26, for the PRD-824-EXT STC lead): `NeverType` (`never`, G24), appended LAST, with its spelling and its place in the test list.

/// One fixed piece of script text the printer writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Token {
  /// `(`.
  OpenParen,
  /// `)`.
  CloseParen,
  /// `{`.
  OpenBrace,
  /// `}`.
  CloseBrace,
  /// `.` (member access).
  Dot,
  /// `;` (every statement except a block and an `if` ends with one; the printer never relies on
  /// ASI).
  Semicolon,
  /// `:` (a type annotation; TypeScript projection only).
  Colon,
  /// `=` (an initializer and an assignment).
  Assign,
  /// `=>` (an arrow function).
  Arrow,
  /// `|` (a union type; TypeScript projection only).
  Pipe,
  /// `-` (the sign of a negative number literal).
  Minus,
  /// `!` (`UnaryOp::Not`).
  Bang,
  /// `===` (`BinaryOp::StrictEquals`).
  StrictEquals,
  /// `!==` (`BinaryOp::StrictNotEquals`).
  StrictNotEquals,
  /// `&&` (`BinaryOp::And`).
  And,
  /// `||` (`BinaryOp::Or`).
  Or,
  /// `instanceof` (`BinaryOp::InstanceOf`).
  InstanceOf,
  /// `function` (the module wrapper's function expression).
  Function,
  /// `const`.
  Const,
  /// `let`.
  Let,
  /// `if`.
  If,
  /// `else`.
  Else,
  /// `return`.
  Return,
  /// `null` (the literal, and the `null` type).
  Null,
  /// `true`.
  True,
  /// `false`.
  False,
  /// `void` (the `void` type; TypeScript projection only).
  Void,
  /// `NaN`, the global read a NaN number literal prints as.
  NotANumber,
  /// `Infinity`, the global read an infinite number literal prints as.
  Infinity,
  /// `+` (`BinaryOp::Add`).
  Plus,
  /// `typeof` (`UnaryOp::TypeOf`).
  TypeOf,
  /// `string` (`TsType::String`; TypeScript projection only).
  StringType,
  /// `number` (`TsType::Number`; TypeScript projection only).
  NumberType,
  /// `boolean` (`TsType::Boolean`; TypeScript projection only).
  BooleanType,
  /// `import` (`ModuleItem::Import`), a reserved word.
  Import,
  /// `export` (`ModuleItem::ExportConst`, `ExportLet`, and the empty module's `export {};`), a
  /// reserved word.
  Export,
  /// `from` (`import { … } from 'specifier'`), a contextual keyword, not reserved.
  From,
  /// `as` (`imported as local`), a contextual keyword, not reserved.
  As,
  /// `?` (`Expr::Conditional`).
  Question,
  /// `>` (`BinaryOp::GreaterThan`).
  GreaterThan,
  /// `new` (`Expr::Construct`), a reserved word.
  New,
  /// `[` (`Expr::Array`).
  OpenBracket,
  /// `]` (`Expr::Array`).
  CloseBracket,
  /// `*` (`BinaryOp::Multiply`).
  Star,
  /// `/` (`BinaryOp::Divide`).
  Slash,
  /// `%` (`BinaryOp::Remainder`).
  Percent,
  /// `<` (`BinaryOp::LessThan`). One of the two tokens that hold a `<`; always written with a space after it.
  LessThan,
  /// `<=` (`BinaryOp::LessThanOrEqual`). The other token that holds a `<`; always written with a space after it.
  LessThanOrEqual,
  /// `>=` (`BinaryOp::GreaterThanOrEqual`).
  GreaterThanOrEqual,
  /// `async` (`Expr::AsyncArrow`, an async `FunctionDecl`), a contextual keyword, not reserved.
  Async,
  /// `await` (`Expr::Await`), a reserved word.
  Await,
  /// `default` (`ModuleItem::ExportDefault`), a reserved word.
  Default,
  /// `??` (`BinaryOp::Coalesce`).
  Coalesce,
  /// `?.` (`Expr::OptionalMember`, and before the arguments of `Expr::OptionalCall`).
  OptionalDot,
  /// `throw` (`Stmt::Throw`), a reserved word, as the eight below are except `of`.
  Throw,
  /// `try`.
  Try,
  /// `catch`.
  Catch,
  /// `finally`.
  Finally,
  /// `for`.
  For,
  /// `of` (`Stmt::ForOf`), a contextual keyword, not reserved.
  Of,
  /// `while`.
  While,
  /// `break`.
  Break,
  /// `continue`.
  Continue,
  /// `undefined`, as a type (`TsType::Undefined`, TypeScript projection only, as the three below are) and as a
  /// value (`Literal::Undefined`, both projections): one spelling, one token.
  UndefinedType,
  /// `unknown` (`TsType::Unknown`).
  UnknownType,
  /// `Promise` (`TsType::PromiseOf`).
  PromiseType,
  /// `Record` (`TsType::RecordOf`).
  RecordType,
  /// `**` (`BinaryOp::Exponent`). Appended last (TW-11 L6), as `In` below.
  StarStar,
  /// `in` (`BinaryOp::In`), a reserved word.
  In,
  /// `switch` (`Stmt::Match`), a reserved word. Appended last (TW-11 L7), as `Case` below.
  Switch,
  /// `case`, a reserved word.
  Case,
  /// `any` (`TsType::Any`). Appended last (TW-11 L10).
  AnyType,
  /// `class`, a reserved word (`Stmt::Class`). Appended last (TW-11 L8).
  Class,
  /// `extends`, a reserved word.
  Extends,
  /// `static`, a reserved word in strict code, which every module is.
  Static,
  /// `this`, a reserved word (`Expr::This`).
  This,
  /// `super`, a reserved word: only ever the call that opens a derived class's constructor.
  Super,
  /// `constructor`, the one method name a class reads as its constructor. Not a reserved word: a field or
  /// method of that name is refused by `class_decl::ClassDecl::new` instead.
  Constructor,
  /// `NodeListOf` (`TsType::NodeListOf`). Appended last (TW-11 L10).
  NodeListOfType,
  /// `...`, before a spread argument or item (`argument::Argument::Spread`). Appended last (TW-11).
  Spread,
  /// `type`, after `import` in a type-only import (`module_item::ModuleItem::ImportType`). Appended last (TW-11 L9).
  TypeKeyword,
  /// `var`, in the ambient declaration of `trustedTypes` (`trusted_types_declaration_printer`). Appended last.
  Var,
  /// `declare`, before that ambient declaration; TypeScript only. Appended last.
  Declare,
  /// `global`, in a module's `declare global { ... }`; TypeScript only. Appended last.
  Global,
  /// `interface`, before an interface declaration (`interface_decl::InterfaceDecl`); TypeScript only. Appended last.
  Interface,
  /// `readonly`, before the element of a readonly array type (`types::TsType::ReadonlyArrayOf`); TypeScript only.
  /// Appended last.
  Readonly,
  /// `never`, the type no value has (`types::TsType::Never`); TypeScript only. Appended last (G24).
  NeverType,
}

impl Token {
  /// The token's exact text.
  pub(crate) const fn text(self) -> &'static str {
    match self {
      Token::OpenParen => "(",
      Token::CloseParen => ")",
      Token::OpenBrace => "{",
      Token::CloseBrace => "}",
      Token::Dot => ".",
      Token::Semicolon => ";",
      Token::Colon => ":",
      Token::Assign => "=",
      Token::Arrow => "=>",
      Token::Pipe => "|",
      Token::Minus => "-",
      Token::Bang => "!",
      Token::StrictEquals => "===",
      Token::StrictNotEquals => "!==",
      Token::And => "&&",
      Token::Or => "||",
      Token::InstanceOf => "instanceof",
      Token::Function => "function",
      Token::Const => "const",
      Token::Let => "let",
      Token::If => "if",
      Token::Else => "else",
      Token::Return => "return",
      Token::Null => "null",
      Token::True => "true",
      Token::False => "false",
      Token::Void => "void",
      Token::NotANumber => "NaN",
      Token::Infinity => "Infinity",
      Token::Plus => "+",
      Token::TypeOf => "typeof",
      Token::StringType => "string",
      Token::NumberType => "number",
      Token::BooleanType => "boolean",
      Token::Import => "import",
      Token::Export => "export",
      Token::From => "from",
      Token::As => "as",
      Token::Question => "?",
      Token::GreaterThan => ">",
      Token::New => "new",
      Token::OpenBracket => "[",
      Token::CloseBracket => "]",
      Token::Star => "*",
      Token::Slash => "/",
      Token::Percent => "%",
      Token::LessThan => "<",
      Token::LessThanOrEqual => "<=",
      Token::GreaterThanOrEqual => ">=",
      Token::Async => "async",
      Token::Await => "await",
      Token::Default => "default",
      Token::Coalesce => "??",
      Token::OptionalDot => "?.",
      Token::Throw => "throw",
      Token::Try => "try",
      Token::Catch => "catch",
      Token::Finally => "finally",
      Token::For => "for",
      Token::Of => "of",
      Token::While => "while",
      Token::Break => "break",
      Token::Continue => "continue",
      Token::UndefinedType => "undefined",
      Token::UnknownType => "unknown",
      Token::PromiseType => "Promise",
      Token::RecordType => "Record",
      Token::StarStar => "**",
      Token::In => "in",
      Token::Switch => "switch",
      Token::Case => "case",
      Token::AnyType => "any",
      Token::Class => "class",
      Token::Extends => "extends",
      Token::Static => "static",
      Token::This => "this",
      Token::Super => "super",
      Token::Constructor => "constructor",
      Token::NodeListOfType => "NodeListOf",
      Token::Spread => "...",
      Token::TypeKeyword => "type",
      Token::Var => "var",
      Token::Declare => "declare",
      Token::Global => "global",
      Token::Interface => "interface",
      Token::Readonly => "readonly",
      Token::NeverType => "never",
    }
  }
}

#[cfg(test)]
mod tests {
  /// Every token, in declaration order.
  const ALL: [super::Token; 87] = [
    super::Token::OpenParen,
    super::Token::CloseParen,
    super::Token::OpenBrace,
    super::Token::CloseBrace,
    super::Token::Dot,
    super::Token::Semicolon,
    super::Token::Colon,
    super::Token::Assign,
    super::Token::Arrow,
    super::Token::Pipe,
    super::Token::Minus,
    super::Token::Bang,
    super::Token::StrictEquals,
    super::Token::StrictNotEquals,
    super::Token::And,
    super::Token::Or,
    super::Token::InstanceOf,
    super::Token::Function,
    super::Token::Const,
    super::Token::Let,
    super::Token::If,
    super::Token::Else,
    super::Token::Return,
    super::Token::Null,
    super::Token::True,
    super::Token::False,
    super::Token::Void,
    super::Token::NotANumber,
    super::Token::Infinity,
    super::Token::Plus,
    super::Token::TypeOf,
    super::Token::StringType,
    super::Token::NumberType,
    super::Token::BooleanType,
    super::Token::Import,
    super::Token::Export,
    super::Token::From,
    super::Token::As,
    super::Token::Question,
    super::Token::GreaterThan,
    super::Token::New,
    super::Token::OpenBracket,
    super::Token::CloseBracket,
    super::Token::Star,
    super::Token::Slash,
    super::Token::Percent,
    super::Token::LessThan,
    super::Token::LessThanOrEqual,
    super::Token::GreaterThanOrEqual,
    super::Token::Async,
    super::Token::Await,
    super::Token::Default,
    super::Token::Coalesce,
    super::Token::OptionalDot,
    super::Token::Throw,
    super::Token::Try,
    super::Token::Catch,
    super::Token::Finally,
    super::Token::For,
    super::Token::Of,
    super::Token::While,
    super::Token::Break,
    super::Token::Continue,
    super::Token::UndefinedType,
    super::Token::UnknownType,
    super::Token::PromiseType,
    super::Token::RecordType,
    super::Token::StarStar,
    super::Token::In,
    super::Token::Switch,
    super::Token::Case,
    super::Token::AnyType,
    super::Token::Class,
    super::Token::Extends,
    super::Token::Static,
    super::Token::This,
    super::Token::Super,
    super::Token::Constructor,
    super::Token::NodeListOfType,
    super::Token::Spread,
    super::Token::TypeKeyword,
    super::Token::Var,
    super::Token::Declare,
    super::Token::Global,
    super::Token::Interface,
    super::Token::Readonly,
    super::Token::NeverType,
  ];

  #[test]
  fn every_token_is_distinct_non_empty_and_hazard_free() {
    // Test: no two tokens share a spelling, none is empty, none carries a line terminator, and none carries
    // `<` except the two comparison tokens `<` and `<=` (the owner's permission for this narrowing, 2026-11-15).
    // Justification: the printer is injective only if its fixed spellings are; a `<` inside a
    // token would let a script-data hazard form where the writer's boundary rule cannot see it. The two
    // comparison tokens end in `<` or `=`, and `the_two_tokens_that_hold_a_less_than_are_always_spaced`
    // (expr_printer) pins that the printer writes a space after each, so nothing can follow the `<`.
    for (index, token) in ALL.iter().enumerate() {
      let text = super::Token::text(*token);
      std::assert!(!text.is_empty(), "{token:?} is empty");
      let compares = std::matches!(
        token,
        super::Token::LessThan | super::Token::LessThanOrEqual
      );
      std::assert!(compares || !text.contains('<'), "{token:?}");
      std::assert!(!text.contains('\n'), "{token:?}");
      for later in &ALL[index + 1..] {
        std::assert_ne!(text, super::Token::text(*later), "{token:?} and {later:?}");
      }
    }
  }

  #[test]
  fn the_keyword_tokens_are_reserved_words() {
    // Test: each keyword and literal token is in the one reserved-word list.
    // Justification: a keyword `JsIdent` accepted could be printed as a binding and as a keyword.
    for keyword in [
      super::Token::InstanceOf,
      super::Token::Function,
      super::Token::Const,
      super::Token::Let,
      super::Token::If,
      super::Token::Else,
      super::Token::Return,
      super::Token::Null,
      super::Token::True,
      super::Token::False,
      super::Token::Void,
      super::Token::TypeOf,
      super::Token::Import,
      super::Token::Export,
    ] {
      std::assert!(
        crate::domain::js_literal::reserved_words::RESERVED_WORDS
          .contains(&super::Token::text(keyword)),
        "{keyword:?}"
      );
    }
  }

  #[test]
  fn the_class_keyword_tokens_are_reserved_words() {
    // Test: `class`, `extends`, `static`, `this` and `super` are in the one reserved-word list, and
    // `constructor` is not.
    // Justification: none of the five can then be a `JsIdent`, so a binding never prints as one of them; a
    // member named `constructor` is a legal name that `ClassDecl::new` refuses where the language reads it
    // as something else.
    for keyword in [
      super::Token::Class,
      super::Token::Extends,
      super::Token::Static,
      super::Token::This,
      super::Token::Super,
    ] {
      std::assert!(
        crate::domain::js_literal::reserved_words::RESERVED_WORDS
          .contains(&super::Token::text(keyword)),
        "{keyword:?}"
      );
    }
    std::assert!(
      !crate::domain::js_literal::reserved_words::RESERVED_WORDS
        .contains(&super::Token::text(super::Token::Constructor))
    );
  }

  #[test]
  fn var_is_a_reserved_word_and_declare_is_not() {
    // Test: `var` is in the reserved-word list and `declare` is not.
    // Justification: `var` can never be a binding a `JsIdent` accepts, while `declare` is TypeScript's
    // contextual word and a legal binding name; the printer writes each only before the ambient declaration.
    std::assert!(
      crate::domain::js_literal::reserved_words::RESERVED_WORDS
        .contains(&super::Token::text(super::Token::Var))
    );
    std::assert!(
      !crate::domain::js_literal::reserved_words::RESERVED_WORDS
        .contains(&super::Token::text(super::Token::Declare))
    );
  }

  #[test]
  fn the_contextual_keywords_are_not_reserved_words() {
    // Test: `from` and `as` are NOT in the reserved-word list.
    // Justification: they are legal binding names (`import { from } from 'x'`), so a list that reserved
    // them would refuse a program the language accepts, and the printer's keyword use of them is only
    // ever positional.
    for contextual in [super::Token::From, super::Token::As] {
      std::assert!(
        !crate::domain::js_literal::reserved_words::RESERVED_WORDS
          .contains(&super::Token::text(contextual)),
        "{contextual:?}"
      );
    }
  }

  #[test]
  fn the_global_reads_are_the_restricted_globals() {
    // Test: the two non-finite reads are names `JsIdent` refuses to bind.
    // Justification: a read of `NaN` or `Infinity` is only safe because nothing generated shadows it.
    for token in [super::Token::NotANumber, super::Token::Infinity] {
      std::assert!(
        crate::domain::js_literal::restricted_globals::RESTRICTED_GLOBALS
          .contains(&super::Token::text(token))
      );
    }
  }

  #[test]
  fn the_construct_keyword_is_a_reserved_word_and_the_new_punctuators_are_not_names() {
    // Test: `new` is in the one reserved-word list; `>`, `[` and `]` are one non-alphanumeric character each.
    // Justification: a `new` that `JsIdent` accepted could be bound and read as a name and as a keyword; the three
    // punctuators carry no word character, so the writer's boundary rule never has to space them from a name.
    std::assert!(
      crate::domain::js_literal::reserved_words::RESERVED_WORDS
        .contains(&super::Token::text(super::Token::New))
    );
    for punctuator in [
      super::Token::GreaterThan,
      super::Token::OpenBracket,
      super::Token::CloseBracket,
    ] {
      let text = super::Token::text(punctuator);
      std::assert_eq!(text.chars().count(), 1, "{punctuator:?}");
      std::assert!(!text.chars().any(char::is_alphanumeric), "{punctuator:?}");
    }
  }

  #[test]
  fn the_arithmetic_operators_are_one_non_word_character_each() {
    // Test: `-`, `*`, `/` and `%` are one character each, none of them a letter or a digit.
    // Justification: an operator token with a word character would need the writer's boundary rule to space it from a
    // name; one punctuation character each, and the printer's spaced binary form, keep every pair of them apart.
    for (token, spelled) in [
      (super::Token::Minus, "-"),
      (super::Token::Star, "*"),
      (super::Token::Slash, "/"),
      (super::Token::Percent, "%"),
    ] {
      let text = super::Token::text(token);
      std::assert_eq!(text, spelled, "{token:?}");
      std::assert!(!text.chars().any(char::is_alphanumeric), "{token:?}");
    }
  }
}
