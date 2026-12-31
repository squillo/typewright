//! `Expr`: the expression nodes, and the builders a seam composes them with.
//!
//! LANGUAGE-NEUTRAL (the owner's F3): no TypeScript-only syntax lives here, so the TypeScript printer
//! and the Python printer (`domain::py_module`, W5-HERMES) print the same nodes. An arrow's return
//! annotation is its one type slot, as a `Binding`'s annotation is a declaration's: the TypeScript
//! projection prints it and the JavaScript projection erases it. There is no type-assertion node:
//! narrowing is `instanceof` against a `DomClass` read, which the running code checks and the type
//! checker follows. Closed enum, matched exhaustively; ordered `Vec`s only (plan D11). There is no
//! parenthesis node and no node that prints caller text verbatim: grouping is the printer's
//! (`precedence`), and every string reaches the output through the one encoder.
//!
//! Builders are functions, values in and a new value out, so a seam reads as the program it builds.
//! A method call is a call whose callee is a member reference (`method_call`), not a second node.
//! M1A's remaining expressions (function expressions, `+=`, `RegexLiteral`) are LAST-POSITION
//! variants (the design book ch15 §172). Computed access needs no variant: an `Index` takes a run-time key
//! through the crate-private `IndexKey::computed`, which only the typed layer calls. `new`, `typeof`, the ternary and the object and
//! array literals have landed (`Construct`, `UnaryOp::TypeOf`, `Conditional`, `Object`, `Array`).
//!
//! Revision History
//! - 2026-10-15T02:40:00Z @AI(typewright-v1 W0-A): NEW placeholder, no items. Owner: M1A.
//! - 2026-10-15T19:50:00Z @AI(typewright-v1 M1A + M1B partial, the subset the first generated seam needs):
//!   FILLED. Literals, name and member reads, call, arrow (typed parameters, return annotation, block
//!   body), assignment, unary, binary and the erasable type assertion; one builder per node plus
//!   `method_call`.
//! - 2026-10-15T20:30:00Z @AI(typewright-v1 M1A + M1B partial + W1B-MODEL (arrow, landed ahead of its
//!   section), review fix): SCOPE: `Expr::Arrow` above is W1B-MODEL's construct (plan W1B-MODEL
//!   "arrow functions"), landed early for the first generated seam, so W1B-MODEL's census counts it
//!   as present and does not mint it again. `TypeAssertion` and `type_assertion` DELETED: `as` is
//!   TypeScript-only syntax, which F3 keeps out of `expr` (plan §8.2 F3; M1A CORRECTED (2)). NEW,
//!   appended LAST: `DomClass(DomInterface)` and `dom_class`, the `instanceof` class read spelled by
//!   the same table as the type. W0-A's F3 sentence restored verbatim.
//! - 2026-10-20T00:00:00Z @AI(PRD-608-EXT ONS-6, the verify-card seam): `Object(Vec<ObjectEntry>)`
//!   appended LAST with `object` (the fallible builder: a `__proto__` key is refused with its
//!   position through `property_key::check_property_key`), and `type_of` (`UnaryOp::TypeOf`).
//! - 2026-10-23T13:35:21Z @AI(typewright-v1 TW-1): the package and every path in this file renamed the predecessor generator -> typewright (name only; no behaviour change).
//! - 2026-11-01T15:14:29Z @AI(typewright-v1 P11 step A1): `Conditional { test, consequent, alternate }` appended LAST with `conditional`
//!   (the ternary this preamble listed as to come); no existing node or builder changed.
//! - 2026-11-08T20:52:44Z @AI(typewright-v1 W6 landing lane E): `Construct { callee, args }` (`new callee(args)`, the SAME field names and types as `Call` so one
//!   or-pattern reads both) and `Array(Vec<Expr>)` (`[a, b]`) appended LAST (Array last), with `construct` and `array`; no existing node or builder changed.
//! - 2026-11-08T21:58:36Z @AI(typewright-v1 W6 landing): docs only. The "remaining expressions" sentence no longer lists `new`,
//!   `typeof`, the ternary, the object literal or the array literal: all five have landed.
//! - 2026-11-15T04:15:00Z @AI(typewright-v1 TW-11 S1, L2): `Expr::AsyncArrow` and `Expr::Await`, appended last, with `async_arrow` and `await_of`. `Arrow` is unchanged.
//! - 2026-11-17T01:00:00Z @AI(typewright-v1 TW-11 L3): `Expr::Template`, appended last, with `template` and `and_hole`.
//! - 2026-11-17T18:00:00Z @AI(typewright-v1 TW-11 L5): `Expr::OptionalMember`, appended last, with `optional_member`.
//! - 2026-11-17T21:40:00Z @AI(typewright-v1 TW-11 L4): `Expr::index`, a read of `Reference::Index`.
//! - 2026-11-17T23:00:00Z @AI(typewright-v1 TW-11 L6): `Expr::negate`.
//! - 2026-11-18T02:00:00Z @AI(typewright-v1 TW-11 L10): `Expr::As`, appended last, and `Expr::as_type`.
//! - 2026-11-18T02:30:00Z @AI(typewright-v1 TW-11 L8): `Expr::This`, appended last.
//! - 2026-11-18T04:40:00Z @AI(typewright-v1 TW-11 L5 follow-up): `Expr::OptionalCall`, appended last, with `optional_call`; the `OptionalMember` doc names it as a link.
//! - 2026-11-18T05:06:00Z @AI(typewright-v1 TW-11, spread; the owner's ruling 2026-11-18 "Argument lists hold Argument"): `Call`, `Construct`, `OptionalCall` and `Array` hold `Argument`s; `call`, `construct`, `optional_call` and `array` still take `Vec<Expr>` (each a value); `call_with`, `construct_with`, `optional_call_with` and `array_with` take `Argument`s. Three in-file tests that spell the nodes directly wrap each item in `Argument::Value`; the programs they expect are unchanged.
//! - 2026-11-18T14:32:00Z @AI(typewright-v1 TW-11, Unicode names, on the owner's ruling "A name enum per position"): `Expr::ident` takes any `Into<Name>`, so a read of a `UnicodeIdent` binding is built as one of a `JsIdent`.
//! - 2026-11-18T21:50:53Z @AI(typewright-v1 TW-11, typed index): `Expr::undefined`; the module doc no longer lists computed access as missing.
//! - 2026-11-20T03:37:20Z @AI(typewright-v1 TW-10 E8, the vocabulary parameter, on the owner's ruling "Generic now, Page in core"): `Expr` gains the vocabulary parameter `V` (default `Page`); `DomClass` holds `V::Interface`, and every carried model type is at `V`.
//! - 2026-11-20T04:25:56Z @AI(typewright-v1 TW-10 E2, the capability audit, on the owner's rulings "Root and chain", "Typed crossing marker", "Stmt marker too" and "Port + two adapters"): `Crossing { environment, value }`, appended last, its builder `Expr::crossing`, and `bare`, the expression with its marks taken off, which the printer reads a child's shape through.
//! - 2026-11-20T16:21:14Z @AI(typewright-v1 TW-10 E8 stage 2, on the owner's ruling "Generic now, Page in core"): `bare` is at every vocabulary, in its own impl block, for the generic printer; the builders stay Page's.
//! - 2026-11-28T17:33:07Z @AI(typewright-v1 iteration landing I1, on the owner's ruling "Expression body when it can"): `Expr::ValueArrow`, an arrow whose body is the one value it returns, and `value_arrow`, each appended last.
//! - 2026-11-28T21:04:24Z @AI(typewright-v1 TW-11 L8, on the owner's ruling "Object spread, Nested rest, Class static blocks, Run-time computed key"): build named properties through the checked property constructor.
//! - 2026-11-28T21:05:19Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): Support consumer-declared globals and constant script URLs.
//! - 2026-11-28T22:15:43Z @AI(typewright-v1 TW-11 typed async, on the owner's ruling "Expression body when it can"): add the expression-bodied async arrow.
//! - 2026-12-05T01:48:55Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `Expr::DynamicImport`, appended last, with `dynamic_import`, appended last: `import(specifier)` in a classic script, its specifier sealed and its result a promise of `unknown`.
//! - 2026-12-05T21:49:13Z @AI(typewright-v1 19-char-class, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `Expr::Regex`, appended last: a regular-expression literal from a closed character class.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-08T14:29:17Z @AI(founder-invite lane, run-time dynamic import): `Expr::DynamicImportComputed`, appended last, with `dynamic_import_computed`, appended last: `import(specifier)` whose specifier is an expression the program evaluates when it runs, printed and typed as `DynamicImport` is. `DynamicImport` and its sealed `ImportSpecifier` are unchanged.
//! - 2026-12-31T03:17:17Z @AI(typewright-v1 0.2.0 Phase D step (b), the optional index the web i18n store asked for (ICONS ask 2), under TW-11's optional chaining): the variant `OptionalIndex { object, key: IndexKey }`, `object?.[key]`, appended LAST, and its builder `Expr::optional_index`, appended last in the impl. A link of the optional chain, as `OptionalMember` is; not a `Reference`.

/// An expression.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr<
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  /// A literal value.
  Literal(crate::domain::ts_module::literal::Literal),
  /// A read of a name or a member.
  Reference(crate::domain::ts_module::reference::Reference<V>),
  /// `callee(arg, arg)`.
  Call {
    /// What is called; a member reference makes this a method call.
    callee: std::boxed::Box<Expr<V>>,
    /// The arguments, in order; a spread passes each value of an iterable.
    args: std::vec::Vec<crate::domain::ts_module::argument::Argument<V>>,
  },
  /// `(param, param): returns => { body }`; the annotations print in the TypeScript projection only.
  Arrow {
    /// The parameters, in order.
    params: std::vec::Vec<crate::domain::ts_module::binding::Binding<V>>,
    /// The return annotation, if any.
    returns: std::option::Option<crate::domain::ts_module::types::TsType<V>>,
    /// The block body, in order; empty prints `{}`.
    body: std::vec::Vec<crate::domain::ts_module::stmt::Stmt<V>>,
  },
  /// `target = value`.
  Assign {
    /// The place written.
    target: crate::domain::ts_module::reference::Reference<V>,
    /// The value written.
    value: std::boxed::Box<Expr<V>>,
  },
  /// A prefix operator applied to an operand.
  Unary {
    /// The operator.
    op: crate::domain::ts_module::unary_op::UnaryOp,
    /// The operand.
    operand: std::boxed::Box<Expr<V>>,
  },
  /// An infix operator applied to two operands.
  Binary {
    /// The operator.
    op: crate::domain::ts_module::binary_op::BinaryOp,
    /// The left operand.
    left: std::boxed::Box<Expr<V>>,
    /// The right operand.
    right: std::boxed::Box<Expr<V>>,
  },
  /// A read of a DOM interface's global class (`HTMLVideoElement`), the right operand of an
  /// `instanceof` test; spelled by the vocabulary's `interface_text` (`Page`'s is `DomInterface::text`), as
  /// the type printer spells it too.
  DomClass(V::Interface),
  /// `{ key: value, ...source, [key]: value }`, the properties in order (`{}` when empty). A primary; as a statement head
  /// the printer parenthesizes it so it is never read as a block.
  Object(std::vec::Vec<crate::domain::ts_module::object_property::ObjectProperty<V>>),
  /// `test ? consequent : alternate`. The test is grouped when it binds as loosely as a conditional (a
  /// conditional, an assignment or an arrow); the branches are assignment-level in the grammar, so the
  /// printer never groups them.
  Conditional {
    /// The condition.
    test: std::boxed::Box<Expr<V>>,
    /// The value when the condition holds.
    consequent: std::boxed::Box<Expr<V>>,
    /// The value otherwise.
    alternate: std::boxed::Box<Expr<V>>,
  },
  /// `new callee(arg, arg)`. The fields are `Call`'s, name for name and type for type. The printer groups a callee
  /// that is a call, or reaches one through member accesses, because `new` binds tighter than a call:
  /// `new (f())()` is the construct of a call's result, while `new f()()` would be a call of a construct.
  Construct {
    /// What is constructed; a name or a member path prints `new Foo()` and `new a.b.C()`.
    callee: std::boxed::Box<Expr<V>>,
    /// The arguments, in order; a spread passes each value of an iterable.
    args: std::vec::Vec<crate::domain::ts_module::argument::Argument<V>>,
  },
  /// `[item, item]`, the items in order (`[]` when empty). A primary; an item is a value or a spread, each an
  /// assignment-level expression, so the printer never groups one.
  Array(std::vec::Vec<crate::domain::ts_module::argument::Argument<V>>),
  /// `async (param, param): returns => { body }`: an arrow whose body may `await` and whose call returns a
  /// promise. A sibling of `Arrow`, appended last (TW-11 L2), so an existing arrow's shape and bytes are
  /// untouched.
  AsyncArrow {
    /// The parameters, in order.
    params: std::vec::Vec<crate::domain::ts_module::binding::Binding<V>>,
    /// The return annotation, if any.
    returns: std::option::Option<crate::domain::ts_module::types::TsType<V>>,
    /// The block body, in order; empty prints `{}`.
    body: std::vec::Vec<crate::domain::ts_module::stmt::Stmt<V>>,
  },
  /// `await operand`: a prefix operator that binds like `typeof`. Appended last (TW-11 L2). The model does
  /// not check that it stands inside an async body or at the top level of a module; anywhere else the
  /// printed text is a syntax error, which the oracle's parse and the engine both report.
  Await(std::boxed::Box<Expr<V>>),
  /// A template literal with at least one hole: `` `head${first}after_first${..}..` ``. Appended last (TW-11 L3).
  /// Every text part is printed by the one string encoder in its `Template` style. A template with NO hole is
  /// not representable: it is a string, and `Expr::string` is the one way to write one.
  Template {
    /// The text before the first hole.
    head: std::string::String,
    /// The first hole's expression.
    first: std::boxed::Box<Expr<V>>,
    /// The text after the first hole.
    after_first: std::string::String,
    /// Each later hole and the text after it, in order.
    rest: std::vec::Vec<(Expr<V>, std::string::String)>,
  },
  /// `object?.property`: the property when `object` is neither `null` nor `undefined`, else `undefined`.
  /// Appended last (TW-11 L5). It is a link of an optional CHAIN, as `OptionalCall` is: a member access or a call
  /// built on top of it (`a?.b.c`, `a?.b()`) belongs to the same chain and is skipped with it. It is not a `Reference`, so it
  /// cannot be assigned to. The property is a `MemberName`, so an HTML sink name is refused here too.
  OptionalMember {
    /// The object, which may be nullish.
    object: std::boxed::Box<Expr<V>>,
    /// The property's name.
    property: crate::domain::ts_module::member_name::MemberName,
  },
  /// `(value as T)`: a TypeScript type assertion; the JavaScript projection prints `(value)`. Appended last
  /// (TW-11 L10). It always prints inside its own parentheses, in both projections, as a `<` comparison does:
  /// no parser is asked where the type ends, and the JavaScript keeps every group the TypeScript had. It ends an
  /// optional chain: `(a?.b as T).c` reads `c` of the chain's result, in both projections.
  As {
    /// The value asserted.
    value: std::boxed::Box<Expr<V>>,
    /// The type it is asserted to have.
    ty: crate::domain::ts_module::types::TsType<V>,
  },
  /// `this`. Appended last (TW-11 L8). The model does not check where it stands: at a module's top level it is
  /// `undefined`, inside an arrow it is the enclosing function's, and in a derived class's `super(…)` arguments
  /// it is a ReferenceError when the constructor runs (the oracle parses each such program; Boa runs the ones
  /// the vectors pin).
  This,
  /// `callee?.(arg, arg)`: the call when `callee` is neither `null` nor `undefined`, else `undefined` and no
  /// argument is evaluated. Appended last (TW-11). The fields are `Call`'s, name for name and type for type. It is
  /// a link of an optional chain, as `OptionalMember` is: a member access or a call built on top of it
  /// (`a?.().b`, `a?.()()`) belongs to the same chain and is skipped with it. A member callee keeps its `this`:
  /// `a.b?.()` calls `b` with `a` as `this`, as `a.b()` does.
  OptionalCall {
    /// What is called, which may be nullish; a member reference makes this a method call.
    callee: std::boxed::Box<Expr<V>>,
    /// The arguments, in order; evaluated only when the callee is called.
    args: std::vec::Vec<crate::domain::ts_module::argument::Argument<V>>,
  },
  /// `value`, marked as running in `environment` rather than in the program's own: a function a host call hands
  /// to another environment, such as the `func` an extension's service worker gives `executeScript`, which the
  /// browser serializes and runs in the page. It prints as `value` alone, so the marker changes no byte; the
  /// capability audit (`domain::environment::audit`) reads `value` against `environment`'s profile, in a scope of
  /// its own. Appended last (TW-10 E2, the owner's ruling "Typed crossing marker").
  Crossing {
    /// Where `value` runs.
    environment: crate::domain::environment::target_environment::Environment,
    /// What runs there.
    value: std::boxed::Box<Expr<V>>,
  },
  /// `(param, param): returns => value`: an arrow whose body is one expression, the value it returns, with no
  /// statement before it. A value whose printed text begins with `{` prints inside parentheses, since `=> {` opens a
  /// block. The fields are `Arrow`'s, except that the body is the value. Appended last (iteration landing I1, the owner's
  /// ruling "Expression body when it can").
  ValueArrow {
    /// The parameters, in order.
    params: std::vec::Vec<crate::domain::ts_module::binding::Binding<V>>,
    /// The return annotation, if any.
    returns: std::option::Option<crate::domain::ts_module::types::TsType<V>>,
    /// The value the arrow returns.
    value: std::boxed::Box<Expr<V>>,
  },
  /// A bare host read requiring a matching module declaration during audit.
  ForeignGlobal(crate::domain::js_literal::js_ident::JsIdent),
  /// An async arrow that evaluates one expression and resolves to its value.
  AsyncValueArrow {
    /// The parameters, in order.
    params: std::vec::Vec<crate::domain::ts_module::binding::Binding<V>>,
    /// The return annotation, if any.
    returns: std::option::Option<crate::domain::ts_module::types::TsType<V>>,
    /// The value the arrow returns.
    value: std::boxed::Box<Expr<V>>,
  },
  /// `import(specifier)`, typed as a promise of `unknown`: the TypeScript projection prints
  /// `(import(specifier) as Promise< unknown>)` and the JavaScript projection `(import(specifier))`, each in its own
  /// parentheses as `Expr::As` is. It is an expression, so a CLASSIC script may hold it and stays a script (a
  /// static import would make the file a module). The specifier is sealed (`ImportSpecifier`): a compile-time
  /// constant or an `ExtensionUrl`, never a string the program computes. The module namespace it resolves to is
  /// `unknown`, so TypeScript makes the program narrow it before any use. Appended last.
  DynamicImport(crate::domain::ts_module::import_specifier::ImportSpecifier),
  /// `/body/flags`: a regular-expression literal from a closed `CharClass` (`RegexLiteral`). Both projections print
  /// it as it is; it reads nothing. Appended last.
  Regex(crate::domain::ts_module::regex_literal::RegexLiteral),
  /// `import(specifier)` whose specifier is an expression the program evaluates when it runs (a path built from
  /// data, say), typed as a promise of `unknown` and printed exactly as `DynamicImport` is: the TypeScript
  /// projection prints `(import(specifier) as Promise< unknown>)` and the JavaScript projection
  /// `(import(specifier))`, each in its own parentheses. The specifier is printed whole and never grouped (the
  /// argument of `import(…)` is an assignment expression, and the model has no comma operator); a string in it
  /// reaches the output only through the one encoder, as every string does. A compile-time path stays
  /// `DynamicImport` and its sealed `ImportSpecifier`; this arm is the one, visibly distinct, place a run-time value
  /// reaches `import()`. Appended last.
  DynamicImportComputed(std::boxed::Box<Expr<V>>),
  /// `object?.[key]`: the element at `key` when `object` is neither `null` nor `undefined`, else `undefined`, with the
  /// key not evaluated. Appended last. It is a link of an optional chain, as `OptionalMember` and `OptionalCall` are: a
  /// member access, an index or a call built on top of it (`a?.['2fa'].b`, `a?.['2fa']()`) belongs to the same chain
  /// and is skipped with it. It is not a `Reference`, so it cannot be assigned to. The key is an `IndexKey`, so a
  /// quoted key a `.` cannot spell, such as a store property `2fa`, is read through a chain.
  OptionalIndex {
    /// The object, which may be nullish.
    object: std::boxed::Box<Expr<V>>,
    /// The key read.
    key: crate::domain::ts_module::index_key::IndexKey<V>,
  },
}

impl Expr {
  /// `value`, marked as running in `environment` (`Expr::Crossing`); it prints as `value` alone.
  ///
  /// ```
  /// let marked = typewright::domain::ts_module::expr::Expr::crossing(
  ///   typewright::domain::environment::target_environment::Environment::Page,
  ///   typewright::domain::ts_module::expr::Expr::number(1.0),
  /// );
  /// std::assert!(std::matches!(
  ///   marked,
  ///   typewright::domain::ts_module::expr::Expr::Crossing { .. }
  /// ));
  /// ```
  pub fn crossing(
    environment: crate::domain::environment::target_environment::Environment,
    value: Expr,
  ) -> Expr {
    Expr::Crossing {
      environment,
      value: std::boxed::Box::new(value),
    }
  }

  /// A read of a name in scope.
  pub fn ident(name: impl std::convert::Into<crate::domain::js_literal::name::Name>) -> Expr {
    Expr::Reference(crate::domain::ts_module::reference::Reference::Name(
      name.into(),
    ))
  }

  /// A string literal (any text; the one encoder makes it safe to print).
  pub fn string(value: &str) -> Expr {
    Expr::Literal(crate::domain::ts_module::literal::Literal::String(
      std::string::String::from(value),
    ))
  }

  /// A number literal.
  pub fn number(value: f64) -> Expr {
    Expr::Literal(crate::domain::ts_module::literal::Literal::Number(value))
  }

  /// `true` or `false`.
  pub fn boolean(value: bool) -> Expr {
    Expr::Literal(crate::domain::ts_module::literal::Literal::Boolean(value))
  }

  /// `null`.
  pub fn null() -> Expr {
    Expr::Literal(crate::domain::ts_module::literal::Literal::Null)
  }

  /// `undefined`, a read of the global no generated binding can shadow.
  pub fn undefined() -> Expr {
    Expr::Literal(crate::domain::ts_module::literal::Literal::Undefined)
  }

  /// A read of `object.property`.
  pub fn member(object: Expr, property: crate::domain::ts_module::member_name::MemberName) -> Expr {
    Expr::Reference(crate::domain::ts_module::reference::Reference::member(
      object, property,
    ))
  }

  /// A read of `object[key]`.
  pub fn index(object: Expr, key: crate::domain::ts_module::index_key::IndexKey) -> Expr {
    Expr::Reference(crate::domain::ts_module::reference::Reference::index(
      object, key,
    ))
  }

  /// `callee(args…)`, each argument a value.
  pub fn call(callee: Expr, args: std::vec::Vec<Expr>) -> Expr {
    Expr::call_with(
      callee,
      args
        .into_iter()
        .map(crate::domain::ts_module::argument::Argument::Value)
        .collect(),
    )
  }

  /// `callee(args…)`, where an argument may be a spread.
  ///
  /// ```
  /// let call = typewright::domain::ts_module::expr::Expr::call_with(
  ///   typewright::domain::ts_module::expr::Expr::ident(
  ///     typewright::domain::js_literal::js_ident::JsIdent::new("f")?,
  ///   ),
  ///   std::vec![typewright::domain::ts_module::argument::Argument::Spread(
  ///     typewright::domain::ts_module::expr::Expr::ident(
  ///       typewright::domain::js_literal::js_ident::JsIdent::new("items")?,
  ///     ),
  ///   )],
  /// );
  /// std::assert!(std::matches!(call, typewright::domain::ts_module::expr::Expr::Call { .. }));
  /// # std::result::Result::Ok::<(), typewright::error::ident_error::IdentError>(())
  /// ```
  pub fn call_with(
    callee: Expr,
    args: std::vec::Vec<crate::domain::ts_module::argument::Argument>,
  ) -> Expr {
    Expr::Call {
      callee: std::boxed::Box::new(callee),
      args,
    }
  }

  /// `receiver.method(args…)`: a call whose callee is a member reference.
  ///
  /// ```
  /// let call = typewright::domain::ts_module::expr::Expr::method_call(
  ///   typewright::domain::ts_module::expr::Expr::ident(
  ///     typewright::domain::js_literal::js_ident::JsIdent::new("document")?,
  ///   ),
  ///   typewright::domain::ts_module::member_name::MemberName::new("querySelector")?,
  ///   std::vec![typewright::domain::ts_module::expr::Expr::string("video")],
  /// );
  /// std::assert!(std::matches!(call, typewright::domain::ts_module::expr::Expr::Call { .. }));
  /// # std::result::Result::Ok::<(), typewright::error::ident_error::IdentError>(())
  /// ```
  pub fn method_call(
    receiver: Expr,
    method: crate::domain::ts_module::member_name::MemberName,
    args: std::vec::Vec<Expr>,
  ) -> Expr {
    Expr::call(Expr::member(receiver, method), args)
  }

  /// An arrow function with a block body.
  pub fn arrow(
    params: std::vec::Vec<crate::domain::ts_module::binding::Binding>,
    returns: std::option::Option<crate::domain::ts_module::types::TsType>,
    body: std::vec::Vec<crate::domain::ts_module::stmt::Stmt>,
  ) -> Expr {
    Expr::Arrow {
      params,
      returns,
      body,
    }
  }

  /// `target = value`.
  pub fn assign(target: crate::domain::ts_module::reference::Reference, value: Expr) -> Expr {
    Expr::Assign {
      target,
      value: std::boxed::Box::new(value),
    }
  }

  /// `!operand`.
  pub fn logical_not(operand: Expr) -> Expr {
    Expr::Unary {
      op: crate::domain::ts_module::unary_op::UnaryOp::Not,
      operand: std::boxed::Box::new(operand),
    }
  }

  /// `left op right`.
  pub fn binary(
    op: crate::domain::ts_module::binary_op::BinaryOp,
    left: Expr,
    right: Expr,
  ) -> Expr {
    Expr::Binary {
      op,
      left: std::boxed::Box::new(left),
      right: std::boxed::Box::new(right),
    }
  }

  /// A read of `interface`'s global class, for the right side of `instanceof`.
  ///
  /// ```
  /// let test = typewright::domain::ts_module::expr::Expr::binary(
  ///   typewright::domain::ts_module::binary_op::BinaryOp::InstanceOf,
  ///   typewright::domain::ts_module::expr::Expr::ident(
  ///     typewright::domain::js_literal::js_ident::JsIdent::new("node")?,
  ///   ),
  ///   typewright::domain::ts_module::expr::Expr::dom_class(
  ///     typewright::domain::ts_module::dom_interface::DomInterface::HtmlElement,
  ///   ),
  /// );
  /// std::assert!(std::matches!(test, typewright::domain::ts_module::expr::Expr::Binary { .. }));
  /// # std::result::Result::Ok::<(), typewright::error::ident_error::IdentError>(())
  /// ```
  pub fn dom_class(interface: crate::domain::ts_module::dom_interface::DomInterface) -> Expr {
    Expr::DomClass(interface)
  }

  /// `{ key: value, … }` from `entries` in order; refuses a `__proto__` key, naming its position.
  ///
  /// ```
  /// let init = typewright::domain::ts_module::expr::Expr::object(std::vec![
  ///   ("method", typewright::domain::ts_module::expr::Expr::string("POST")),
  ///   ("Content-Type", typewright::domain::ts_module::expr::Expr::string("application/json")),
  /// ]);
  /// std::assert!(std::matches!(init, std::result::Result::Ok(typewright::domain::ts_module::expr::Expr::Object(_))));
  /// std::assert!(typewright::domain::ts_module::expr::Expr::object(std::vec![
  ///   ("__proto__", typewright::domain::ts_module::expr::Expr::null()),
  /// ]).is_err());
  /// ```
  pub fn object(
    entries: std::vec::Vec<(&str, Expr)>,
  ) -> std::result::Result<Expr, crate::error::print_error::PrintError> {
    let mut checked = std::vec::Vec::with_capacity(entries.len());
    for (index, (key, value)) in entries.into_iter().enumerate() {
      checked
        .push(crate::domain::ts_module::object_property::ObjectProperty::named(key, value, index)?);
    }
    std::result::Result::Ok(Expr::Object(checked))
  }

  /// `typeof operand`.
  pub fn type_of(operand: Expr) -> Expr {
    Expr::Unary {
      op: crate::domain::ts_module::unary_op::UnaryOp::TypeOf,
      operand: std::boxed::Box::new(operand),
    }
  }

  /// `-operand`.
  pub fn negate(operand: Expr) -> Expr {
    Expr::Unary {
      op: crate::domain::ts_module::unary_op::UnaryOp::Negate,
      operand: std::boxed::Box::new(operand),
    }
  }

  /// `(value as ty)`, a type assertion (TypeScript only; the JavaScript is `(value)`).
  pub fn as_type(value: Expr, ty: crate::domain::ts_module::types::TsType) -> Expr {
    Expr::As {
      value: std::boxed::Box::new(value),
      ty,
    }
  }

  /// `test ? consequent : alternate`.
  ///
  /// ```
  /// let pick = typewright::domain::ts_module::expr::Expr::conditional(
  ///   typewright::domain::ts_module::expr::Expr::boolean(true),
  ///   typewright::domain::ts_module::expr::Expr::string("yes"),
  ///   typewright::domain::ts_module::expr::Expr::string("no"),
  /// );
  /// std::assert!(std::matches!(
  ///   pick,
  ///   typewright::domain::ts_module::expr::Expr::Conditional { .. }
  /// ));
  /// ```
  pub fn conditional(test: Expr, consequent: Expr, alternate: Expr) -> Expr {
    Expr::Conditional {
      test: std::boxed::Box::new(test),
      consequent: std::boxed::Box::new(consequent),
      alternate: std::boxed::Box::new(alternate),
    }
  }

  /// `new callee(args…)`.
  ///
  /// ```
  /// let fresh = typewright::domain::ts_module::expr::Expr::construct(
  ///   typewright::domain::ts_module::expr::Expr::ident(
  ///     typewright::domain::js_literal::js_ident::JsIdent::new("Foo")?,
  ///   ),
  ///   std::vec![typewright::domain::ts_module::expr::Expr::number(1.0)],
  /// );
  /// std::assert!(std::matches!(
  ///   fresh,
  ///   typewright::domain::ts_module::expr::Expr::Construct { .. }
  /// ));
  /// # std::result::Result::Ok::<(), typewright::error::ident_error::IdentError>(())
  /// ```
  pub fn construct(callee: Expr, args: std::vec::Vec<Expr>) -> Expr {
    Expr::construct_with(
      callee,
      args
        .into_iter()
        .map(crate::domain::ts_module::argument::Argument::Value)
        .collect(),
    )
  }

  /// `new callee(args…)`, where an argument may be a spread.
  pub fn construct_with(
    callee: Expr,
    args: std::vec::Vec<crate::domain::ts_module::argument::Argument>,
  ) -> Expr {
    Expr::Construct {
      callee: std::boxed::Box::new(callee),
      args,
    }
  }

  /// `[items…]`.
  ///
  /// ```
  /// let items = typewright::domain::ts_module::expr::Expr::array(std::vec![
  ///   typewright::domain::ts_module::expr::Expr::number(1.0),
  ///   typewright::domain::ts_module::expr::Expr::string("two"),
  /// ]);
  /// std::assert!(std::matches!(
  ///   items,
  ///   typewright::domain::ts_module::expr::Expr::Array(_)
  /// ));
  /// ```
  pub fn array(items: std::vec::Vec<Expr>) -> Expr {
    Expr::Array(
      items
        .into_iter()
        .map(crate::domain::ts_module::argument::Argument::Value)
        .collect(),
    )
  }

  /// `[items…]`, where an item may be a spread.
  pub fn array_with(items: std::vec::Vec<crate::domain::ts_module::argument::Argument>) -> Expr {
    Expr::Array(items)
  }

  /// `async (params): returns => { body }`.
  pub fn async_arrow(
    params: std::vec::Vec<crate::domain::ts_module::binding::Binding>,
    returns: std::option::Option<crate::domain::ts_module::types::TsType>,
    body: std::vec::Vec<crate::domain::ts_module::stmt::Stmt>,
  ) -> Expr {
    Expr::AsyncArrow {
      params,
      returns,
      body,
    }
  }

  /// `await operand`.
  ///
  /// ```
  /// let awaited = typewright::domain::ts_module::expr::Expr::await_of(
  ///   typewright::domain::ts_module::expr::Expr::null(),
  /// );
  /// std::assert!(std::matches!(awaited, typewright::domain::ts_module::expr::Expr::Await(_)));
  /// ```
  pub fn await_of(operand: Expr) -> Expr {
    Expr::Await(std::boxed::Box::new(operand))
  }

  /// `object?.property`.
  pub fn optional_member(
    object: Expr,
    property: crate::domain::ts_module::member_name::MemberName,
  ) -> Expr {
    Expr::OptionalMember {
      object: std::boxed::Box::new(object),
      property,
    }
  }

  /// `callee?.(args)`, each argument a value.
  ///
  /// ```
  /// let call = typewright::domain::ts_module::expr::Expr::optional_call(
  ///   typewright::domain::ts_module::expr::Expr::null(),
  ///   std::vec::Vec::new(),
  /// );
  /// std::assert!(std::matches!(
  ///   call,
  ///   typewright::domain::ts_module::expr::Expr::OptionalCall { .. }
  /// ));
  /// ```
  pub fn optional_call(callee: Expr, args: std::vec::Vec<Expr>) -> Expr {
    Expr::optional_call_with(
      callee,
      args
        .into_iter()
        .map(crate::domain::ts_module::argument::Argument::Value)
        .collect(),
    )
  }

  /// `callee?.(args…)`, where an argument may be a spread.
  pub fn optional_call_with(
    callee: Expr,
    args: std::vec::Vec<crate::domain::ts_module::argument::Argument>,
  ) -> Expr {
    Expr::OptionalCall {
      callee: std::boxed::Box::new(callee),
      args,
    }
  }

  /// `` `head${first}after_first` ``; add later holes with `and_hole`.
  ///
  /// ```
  /// let greeting = typewright::domain::ts_module::expr::Expr::template(
  ///   "Hello, ",
  ///   typewright::domain::ts_module::expr::Expr::string("you"),
  ///   "!",
  /// );
  /// std::assert!(std::matches!(
  ///   greeting,
  ///   typewright::domain::ts_module::expr::Expr::Template { .. }
  /// ));
  /// ```
  pub fn template(head: &str, first: Expr, after_first: &str) -> Expr {
    Expr::Template {
      head: std::string::String::from(head),
      first: std::boxed::Box::new(first),
      after_first: std::string::String::from(after_first),
      rest: std::vec::Vec::new(),
    }
  }

  /// This template with one more hole and the text after it. Any other expression is returned unchanged.
  pub fn and_hole(self, value: Expr, after: &str) -> Expr {
    match self {
      Expr::Template {
        head,
        first,
        after_first,
        mut rest,
      } => {
        rest.push((value, std::string::String::from(after)));
        Expr::Template {
          head,
          first,
          after_first,
          rest,
        }
      }
      other => other,
    }
  }

  /// `(params): returns => value`, an arrow whose body is the one value it returns (`Expr::ValueArrow`).
  ///
  /// ```
  /// let arrow = typewright::domain::ts_module::expr::Expr::value_arrow(
  ///   std::vec::Vec::new(),
  ///   std::option::Option::None,
  ///   typewright::domain::ts_module::expr::Expr::number(1.0),
  /// );
  /// std::assert!(std::matches!(
  ///   arrow,
  ///   typewright::domain::ts_module::expr::Expr::ValueArrow { .. }
  /// ));
  /// ```
  pub fn value_arrow(
    params: std::vec::Vec<crate::domain::ts_module::binding::Binding>,
    returns: std::option::Option<crate::domain::ts_module::types::TsType>,
    value: Expr,
  ) -> Expr {
    Expr::ValueArrow {
      params,
      returns,
      value: std::boxed::Box::new(value),
    }
  }

  /// An async arrow whose body is one expression.
  pub fn async_value_arrow(
    params: std::vec::Vec<crate::domain::ts_module::binding::Binding>,
    returns: std::option::Option<crate::domain::ts_module::types::TsType>,
    value: Expr,
  ) -> Expr {
    Expr::AsyncValueArrow {
      params,
      returns,
      value: std::boxed::Box::new(value),
    }
  }

  /// `import(specifier)`, typed as a promise of `unknown` (`Expr::DynamicImport`).
  ///
  /// ```
  /// struct Shim;
  /// impl typewright::domain::ts_module::static_path::StaticPath for Shim {
  ///   const PATH: &'static str = "wasm/shim.js";
  /// }
  /// let load = typewright::domain::ts_module::expr::Expr::dynamic_import(
  ///   typewright::domain::ts_module::import_specifier::ImportSpecifier::extension_url(
  ///     typewright::domain::ts_module::extension_url::ExtensionUrl::get_url::<Shim>(),
  ///   ),
  /// );
  /// std::assert!(std::matches!(load, typewright::domain::ts_module::expr::Expr::DynamicImport(_)));
  /// ```
  pub fn dynamic_import(
    specifier: crate::domain::ts_module::import_specifier::ImportSpecifier,
  ) -> Expr {
    Expr::DynamicImport(specifier)
  }

  /// `import(specifier)` of a specifier the program computes when it runs, typed as a promise of `unknown`
  /// (`Expr::DynamicImportComputed`). A compile-time path is `dynamic_import`, whose specifier is sealed.
  ///
  /// ```
  /// type Expr = typewright::domain::ts_module::expr::Expr;
  /// let base = Expr::ident(typewright::domain::js_literal::js_ident::JsIdent::new("base")?);
  /// let load = Expr::dynamic_import_computed(Expr::binary(
  ///   typewright::domain::ts_module::binary_op::BinaryOp::Add,
  ///   base,
  ///   Expr::string("shim.js"),
  /// ));
  /// std::assert!(std::matches!(load, Expr::DynamicImportComputed(_)));
  /// let module = typewright::domain::ts_module::module::TsModule::iife(
  ///   typewright::domain::artifact::script_kind::ScriptKind::Classic,
  ///   typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
  ///   std::vec![typewright::domain::ts_module::stmt::Stmt::Expression(load)],
  /// );
  /// let artifact = typewright::domain::compile_native::compile_native(&module);
  /// std::assert_eq!(
  ///   artifact.ts(),
  ///   "(function () {\n  (import(base + 'shim.js') as Promise< unknown>);\n})();\n"
  /// );
  /// std::assert_eq!(artifact.js(), "(function () {\n  (import(base + 'shim.js'));\n})();\n");
  /// # std::result::Result::Ok::<(), typewright::error::ident_error::IdentError>(())
  /// ```
  pub fn dynamic_import_computed(specifier: Expr) -> Expr {
    Expr::DynamicImportComputed(std::boxed::Box::new(specifier))
  }

  /// `object?.[key]`, a link of an optional chain (`Expr::OptionalIndex`).
  ///
  /// ```
  /// let link = typewright::domain::ts_module::expr::Expr::optional_index(
  ///   typewright::domain::ts_module::expr::Expr::null(),
  ///   typewright::domain::ts_module::index_key::IndexKey::string("2fa")?,
  /// );
  /// std::assert!(std::matches!(
  ///   link,
  ///   typewright::domain::ts_module::expr::Expr::OptionalIndex { .. }
  /// ));
  /// # std::result::Result::Ok::<(), typewright::error::ident_error::IdentError>(())
  /// ```
  pub fn optional_index(object: Expr, key: crate::domain::ts_module::index_key::IndexKey) -> Expr {
    Expr::OptionalIndex {
      object: std::boxed::Box::new(object),
      key,
    }
  }
}

impl<V: crate::domain::ts_module::vocabulary::Vocabulary> Expr<V> {
  /// `self` with every `Crossing` mark taken off: the expression that is printed. The printer reads a child's
  /// shape through this, so a mark never changes how its value is grouped.
  pub(crate) fn bare(&self) -> &Expr<V> {
    match self {
      Expr::Crossing { value, .. } => value.bare(),
      other => other,
    }
  }
}

#[cfg(test)]
mod tests {
  /// A checked name for a fixture.
  fn ident(name: &str) -> crate::domain::js_literal::js_ident::JsIdent {
    match crate::domain::js_literal::js_ident::JsIdent::new(name) {
      std::result::Result::Ok(ident) => ident,
      std::result::Result::Err(refusal) => std::panic!("fixture name {name:?}: {refusal}"),
    }
  }

  /// A checked member name for a fixture.
  fn member_name(name: &str) -> crate::domain::ts_module::member_name::MemberName {
    match crate::domain::ts_module::member_name::MemberName::new(name) {
      std::result::Result::Ok(member) => member,
      std::result::Result::Err(refusal) => std::panic!("fixture member {name:?}: {refusal}"),
    }
  }

  #[test]
  fn a_method_call_is_a_call_on_a_member_reference() {
    // Test: `method_call` builds exactly the call-on-member value.
    // Justification: one model value per printed call keeps the printer injective.
    let built = super::Expr::method_call(
      super::Expr::ident(ident("panel")),
      member_name("toggle"),
      std::vec![super::Expr::boolean(true)],
    );
    let spelled = super::Expr::Call {
      callee: std::boxed::Box::new(super::Expr::Reference(
        crate::domain::ts_module::reference::Reference::Member {
          object: std::boxed::Box::new(super::Expr::ident(ident("panel"))),
          property: member_name("toggle"),
        },
      )),
      args: std::vec![crate::domain::ts_module::argument::Argument::Value(
        super::Expr::Literal(crate::domain::ts_module::literal::Literal::Boolean(true))
      )],
    };
    std::assert_eq!(built, spelled);
  }

  #[test]
  fn the_literal_builders_build_literals() {
    // Test: each literal builder wraps the matching `Literal`.
    // Justification: the printer dispatches on the node; a builder that built a different node
    // would print a different program.
    std::assert_eq!(
      super::Expr::string("text"),
      super::Expr::Literal(crate::domain::ts_module::literal::Literal::String(
        std::string::String::from("text")
      ))
    );
    std::assert_eq!(
      super::Expr::number(2.5),
      super::Expr::Literal(crate::domain::ts_module::literal::Literal::Number(2.5))
    );
    std::assert_eq!(
      super::Expr::boolean(false),
      super::Expr::Literal(crate::domain::ts_module::literal::Literal::Boolean(false))
    );
    std::assert_eq!(
      super::Expr::null(),
      super::Expr::Literal(crate::domain::ts_module::literal::Literal::Null)
    );
  }

  #[test]
  fn an_object_keeps_its_entries_in_order_and_refuses_a_proto_key_by_position() {
    // Test: two entries build in order with their texts; a `__proto__` key at position 1 is refused
    // carrying 1.
    // Justification: the printer prints entries in slice order (plan D11), and the one refused key
    // must name where it sat so the caller can fix the right entry.
    let built = super::Expr::object(std::vec![
      ("method", super::Expr::string("POST")),
      ("Content-Type", super::Expr::null()),
    ]);
    match built {
      std::result::Result::Ok(super::Expr::Object(entries)) => {
        std::assert_eq!(entries.len(), 2);
        let [
          crate::domain::ts_module::object_property::ObjectProperty::Named(first),
          crate::domain::ts_module::object_property::ObjectProperty::Named(second),
        ] = entries.as_slice()
        else {
          std::panic!("expected two named entries")
        };
        std::assert_eq!(first.key(), "method");
        std::assert_eq!(first.value(), &super::Expr::string("POST"));
        std::assert_eq!(second.key(), "Content-Type");
      }
      other => std::panic!("expected an object, got {other:?}"),
    }
    std::assert_eq!(
      super::Expr::object(std::vec![
        ("ok", super::Expr::boolean(true)),
        ("__proto__", super::Expr::null()),
      ]),
      std::result::Result::Err(crate::error::print_error::PrintError::ProtoKey { entry: 1 })
    );
  }

  #[test]
  fn type_of_wraps_its_operand_under_the_typeof_operator() {
    // Test: `type_of` builds the unary node with `UnaryOp::TypeOf`.
    // Justification: the printer dispatches on the operator; the builder must pick the word one.
    std::assert_eq!(
      super::Expr::type_of(super::Expr::ident(ident("hook"))),
      super::Expr::Unary {
        op: crate::domain::ts_module::unary_op::UnaryOp::TypeOf,
        operand: std::boxed::Box::new(super::Expr::ident(ident("hook"))),
      }
    );
  }

  #[test]
  fn a_dom_class_read_keeps_its_interface() {
    // Test: `dom_class` wraps the interface unchanged.
    // Justification: the class read and the type print from the same `DomInterface`; a builder that
    // changed it would narrow to a different type than the one annotated.
    std::assert_eq!(
      super::Expr::dom_class(
        crate::domain::ts_module::dom_interface::DomInterface::HtmlVideoElement
      ),
      super::Expr::DomClass(
        crate::domain::ts_module::dom_interface::DomInterface::HtmlVideoElement
      )
    );
  }

  #[test]
  fn a_conditional_keeps_its_test_and_both_branches_in_their_fields() {
    // Test: `conditional` builds exactly the node with the test, the consequent and the alternate in those
    // fields, and swapping the branches builds a different value.
    // Justification: the printer reads the fields by name; a builder that crossed the branches would print the
    // opposite program.
    let built = super::Expr::conditional(
      super::Expr::ident(ident("ready")),
      super::Expr::string("yes"),
      super::Expr::string("no"),
    );
    std::assert_eq!(
      built,
      super::Expr::Conditional {
        test: std::boxed::Box::new(super::Expr::ident(ident("ready"))),
        consequent: std::boxed::Box::new(super::Expr::string("yes")),
        alternate: std::boxed::Box::new(super::Expr::string("no")),
      }
    );
    std::assert_ne!(
      built,
      super::Expr::conditional(
        super::Expr::ident(ident("ready")),
        super::Expr::string("no"),
        super::Expr::string("yes"),
      )
    );
  }

  /// The callee and arguments of a call or a construct: one or-pattern, which compiles only while the two nodes
  /// carry the same field names and the same field types.
  fn callee_and_args(
    value: &super::Expr,
  ) -> std::option::Option<(
    &super::Expr,
    &[crate::domain::ts_module::argument::Argument],
  )> {
    match value {
      super::Expr::Call { callee, args } | super::Expr::Construct { callee, args } => {
        std::option::Option::Some((&**callee, args.as_slice()))
      }
      _ => std::option::Option::None,
    }
  }

  #[test]
  fn a_construct_keeps_its_callee_and_arguments_in_the_fields_a_call_names() {
    // Test: `construct` builds exactly the node with the callee boxed and the arguments in order, a call and a
    // construct of the same parts are different values, and one or-pattern reads both.
    // Justification: a consumer matches `Expr::Call { callee, args } | Expr::Construct { callee, args }`; that
    // compiles only when the field names and types are the same, and the printer reads the fields by name.
    let built = super::Expr::construct(
      super::Expr::ident(ident("Foo")),
      std::vec![super::Expr::boolean(true), super::Expr::null()],
    );
    let spelled = super::Expr::Construct {
      callee: std::boxed::Box::new(super::Expr::ident(ident("Foo"))),
      args: std::vec![
        crate::domain::ts_module::argument::Argument::Value(super::Expr::boolean(true)),
        crate::domain::ts_module::argument::Argument::Value(super::Expr::null()),
      ],
    };
    std::assert_eq!(built, spelled);
    let called = super::Expr::call(
      super::Expr::ident(ident("Foo")),
      std::vec![super::Expr::boolean(true), super::Expr::null()],
    );
    std::assert_ne!(built, called);
    std::assert_eq!(callee_and_args(&built), callee_and_args(&called));
    std::assert!(callee_and_args(&super::Expr::null()).is_none());
  }

  #[test]
  fn an_array_keeps_its_items_in_order_and_an_empty_one_is_empty() {
    // Test: `array` builds exactly the node with the items in the given order; swapping two items builds a
    // different value; no items is the empty array.
    // Justification: the printer prints items in slice order (plan D11), so the builder must neither reorder
    // nor drop an item, and `[]` must be representable as the one value with no items.
    let built = super::Expr::array(std::vec![
      super::Expr::string("a"),
      super::Expr::number(2.0),
    ]);
    std::assert_eq!(
      built,
      super::Expr::Array(std::vec![
        crate::domain::ts_module::argument::Argument::Value(super::Expr::string("a")),
        crate::domain::ts_module::argument::Argument::Value(super::Expr::number(2.0))
      ])
    );
    std::assert_ne!(
      built,
      super::Expr::array(std::vec![
        super::Expr::number(2.0),
        super::Expr::string("a")
      ])
    );
    std::assert_eq!(
      super::Expr::array(std::vec![]),
      super::Expr::Array(std::vec::Vec::new())
    );
  }

  #[test]
  fn the_with_builders_keep_each_spread_where_it_was_given() {
    // Test: `call_with`, `construct_with`, `optional_call_with` and `array_with` build their node with the items
    // as given, a spread in the middle staying a spread in the middle; the plain builders make every item a value.
    // Justification: `f(a, ...b)` and `f(...a, b)` are different programs, so a builder may neither move a spread
    // nor turn one into a value.
    type Arg = crate::domain::ts_module::argument::Argument;
    let items = || {
      std::vec![
        Arg::Value(super::Expr::ident(ident("a"))),
        Arg::Spread(super::Expr::ident(ident("b"))),
      ]
    };
    let callee = || super::Expr::ident(ident("f"));
    std::assert_eq!(
      super::Expr::call_with(callee(), items()),
      super::Expr::Call {
        callee: std::boxed::Box::new(callee()),
        args: items(),
      }
    );
    std::assert_eq!(
      super::Expr::construct_with(callee(), items()),
      super::Expr::Construct {
        callee: std::boxed::Box::new(callee()),
        args: items(),
      }
    );
    std::assert_eq!(
      super::Expr::optional_call_with(callee(), items()),
      super::Expr::OptionalCall {
        callee: std::boxed::Box::new(callee()),
        args: items(),
      }
    );
    std::assert_eq!(
      super::Expr::array_with(items()),
      super::Expr::Array(items())
    );
    std::assert_eq!(
      super::Expr::call(callee(), std::vec![super::Expr::ident(ident("a"))]),
      super::Expr::call_with(
        callee(),
        std::vec![Arg::Value(super::Expr::ident(ident("a")))]
      )
    );
  }
}
