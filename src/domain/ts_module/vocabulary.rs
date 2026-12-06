//! `Vocabulary`: the host vocabulary the one body model is written in (typewright-v1 TW-10 E8).
//!
//! The body model (`Expr`, `TsType`, `Stmt` and every type that carries them) is generic over a vocabulary.
//! The vocabulary is a PARAMETER of the one model, never a second model (the design book ch15 §527). It names the
//! types that stand in the model's host-specific positions: the interface that an `instanceof` class read and a
//! named host type spell (`Expr::DomClass`, `TsType::Dom`), the node interface a `NodeListOf<T>` holds
//! (`TsType::NodeListOf`), and the write through an HTML-parsing sink (`Stmt::HtmlSink`).
//!
//! Every model type defaults its parameter to `Page`, the browser page's vocabulary (`page`). So `Expr` written
//! alone is `Expr<Page>`, and every existing constructor and consumer is the Page model, unchanged (the owner's
//! ruling "Generic now, Page in core", 2026-11-18). A vocabulary with no DOM sets those positions to an uninhabited
//! type, so a DOM read or an HTML sink write cannot be built in it.
//!
//! The vocabulary also answers what the one printer and the capability audit read in those positions: how an
//! interface is spelled, the expression a sink write prints as, the element it writes through, and whether a
//! worker's script may name an interface or a type. So the printer,
//! `compile_native` and the audit are generic over it, and a vocabulary defined outside the core (a later
//! `typewright-dom`) prints through the core's one printer. `Page` answers with the code that printed it before.
//! The Trusted Types wrapper a sink's markup passes through is the core's (`html_sink::wrapped_markup`): a
//! vocabulary is handed it, and cannot spell it.
//!
//! A vocabulary is a marker, and it is bounded by what the model derives: the model's `Debug`, `Clone`,
//! `PartialEq`, `Eq` and `Hash` impls are bounded on the parameter itself, and a borrowed key view is `Copy`.
//! hexser cannot register a generic type, so only a model type's Page instantiation is registered (`hex_arch`).
//!
//! Revision History
//! - 2026-11-20T03:37:20Z @AI(typewright-v1 TW-10 E8, the vocabulary parameter, on the owner's ruling "Generic now, Page in core"): NEW, with its test.
//! - 2026-11-20T16:21:14Z @AI(typewright-v1 TW-10 E8 stage 2, on the owner's ruling "Generic now, Page in core"): the four functions the printer and the audit read a host position through, appended last (`interface_text`, `node_interface_text`, `sink_expr`, `sink_target`); `Bare` answers each with no arm; one test prints a `Bare` module through `compile_native`.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-11-21T01:11:43Z @AI(typewright-v1 TW-7 step (b), on the owner's rulings "Refuse every lib name" and "Two tables"): `LibType` and `lib_type_text`, appended last: the type-only lib names `TsType::Lib` holds; `Bare`'s is uninhabited.
//! - 2026-11-25T23:18:07Z @AI(typewright-v1 TW-7 step (e), on the owner's ruling "Admit in_worker names"): `interface_in_worker` and `lib_type_in_worker`, appended last: whether a worker's script may name the interface or the type, which the capability audit reads where there is no DOM; `Bare` answers each with no arm.
//! - 2026-11-28T22:33:37Z @AI(typewright-v1 TW-11 Unicode bindings, on the owner's ruling "A name enum per position"): use checked names for loop items and catch parameters.
//! - 2026-11-29T19:27:07Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): add the generic DOM name and spelling.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The types a host vocabulary puts in the body model's host-specific positions.
pub trait Vocabulary: std::fmt::Debug + Clone + Copy + PartialEq + Eq + std::hash::Hash {
  /// The interface an `instanceof` class read (`Expr::DomClass`) and a named host type (`TsType::Dom`) spell.
  type Interface: std::fmt::Debug + Clone + PartialEq + Eq + std::hash::Hash;
  /// The node interface a `NodeListOf<T>` holds (`TsType::NodeListOf`).
  type NodeInterface: std::fmt::Debug + Clone + PartialEq + Eq + std::hash::Hash;
  /// One write through an HTML-parsing sink (`Stmt::HtmlSink`).
  type HtmlSink: std::fmt::Debug + Clone + PartialEq;
  /// How `interface` is spelled, as a type and as the class an `instanceof` read names.
  fn interface_text(interface: &Self::Interface) -> &'static str;
  /// How the interface `node` stands for is spelled, the `T` of `NodeListOf<T>`.
  fn node_interface_text(node: &Self::NodeInterface) -> &'static str;
  /// The ordinary expression `write` prints as, its markup spelled by `markup`. The printer passes the call of
  /// the script's Trusted Types wrapper (`html_sink::wrapped_markup`), a name only the core can spell.
  fn sink_expr(
    write: &Self::HtmlSink,
    markup: impl Fn(
      &crate::domain::ts_module::html_sink::TrustedHtml,
    ) -> crate::domain::ts_module::expr::Expr<Self>,
  ) -> crate::domain::ts_module::expr::Expr<Self>;
  /// The element `write` writes through, which the capability audit reads; `None` for a write with none.
  fn sink_target(
    write: &Self::HtmlSink,
  ) -> std::option::Option<&crate::domain::ts_module::expr::Expr<Self>>;
  /// A host type name with no class an `instanceof` could read (`TsType::Lib`).
  type LibType: std::fmt::Debug + Clone + PartialEq + Eq + std::hash::Hash;
  /// How the type `ty` is spelled.
  fn lib_type_text(ty: &Self::LibType) -> &'static str;
  /// Whether a worker's script may name `interface`: the capability audit admits it where there is no DOM.
  fn interface_in_worker(interface: &Self::Interface) -> bool;
  /// Whether a worker's script may name the type `ty`: the capability audit admits it where there is no DOM.
  fn lib_type_in_worker(ty: &Self::LibType) -> bool;
  /// The name of a DOM type that needs arguments.
  type LibGeneric: std::fmt::Debug + Clone + PartialEq + Eq + std::hash::Hash;
  /// Its TypeScript spelling.
  fn lib_generic_text(name: &Self::LibGeneric) -> &'static str;
}

#[cfg(test)]
mod tests {
  /// A vocabulary with no DOM: each host position is uninhabited.
  #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
  struct Bare;

  impl super::Vocabulary for Bare {
    type Interface = std::convert::Infallible;
    type NodeInterface = std::convert::Infallible;
    type HtmlSink = std::convert::Infallible;

    fn interface_text(interface: &std::convert::Infallible) -> &'static str {
      match *interface {}
    }

    fn node_interface_text(node: &std::convert::Infallible) -> &'static str {
      match *node {}
    }

    fn sink_expr(
      write: &std::convert::Infallible,
      _markup: impl Fn(
        &crate::domain::ts_module::html_sink::TrustedHtml,
      ) -> crate::domain::ts_module::expr::Expr<Bare>,
    ) -> crate::domain::ts_module::expr::Expr<Bare> {
      match *write {}
    }

    fn sink_target(
      write: &std::convert::Infallible,
    ) -> std::option::Option<&crate::domain::ts_module::expr::Expr<Bare>> {
      match *write {}
    }

    type LibType = std::convert::Infallible;

    fn lib_type_text(ty: &std::convert::Infallible) -> &'static str {
      match *ty {}
    }

    fn interface_in_worker(interface: &std::convert::Infallible) -> bool {
      match *interface {}
    }

    fn lib_type_in_worker(ty: &std::convert::Infallible) -> bool {
      match *ty {}
    }
    type LibGeneric = std::convert::Infallible;
    fn lib_generic_text(name: &Self::LibGeneric) -> &'static str {
      match *name {}
    }
  }

  /// Whether `expr` is a host class read; its payload in `Bare` is uninhabited, so the arm cannot be reached.
  fn reads_a_host_class(expr: &crate::domain::ts_module::expr::Expr<Bare>) -> bool {
    match expr {
      crate::domain::ts_module::expr::Expr::DomClass(never) => match *never {},
      _ => false,
    }
  }

  #[test]
  fn a_vocabulary_with_no_dom_builds_the_model_but_no_host_read() {
    // Test: in a vocabulary whose host positions are `Infallible`, `return await this;` and the type `string[]` are
    // built from the model's own variants and compare equal to themselves and unequal to a neighbour; the
    // `DomClass` arm's payload is matched with no arms, which compiles only because it is uninhabited, and the
    // expression built is not a host class read.
    // Justification: the parameter is real: the same model is instantiated at a second vocabulary, with no DOM in
    // it, and the host positions take that vocabulary's types, so a `document`-free environment cannot hold an
    // `instanceof HTMLElement` read, a `NodeListOf` or an `innerHTML` write (TW-10, canon §527).
    let awaited = crate::domain::ts_module::expr::Expr::<Bare>::Await(std::boxed::Box::new(
      crate::domain::ts_module::expr::Expr::This,
    ));
    let returned = crate::domain::ts_module::stmt::Stmt::<Bare>::Return(std::option::Option::Some(
      awaited.clone(),
    ));
    std::assert_eq!(
      returned,
      crate::domain::ts_module::stmt::Stmt::Return(std::option::Option::Some(
        crate::domain::ts_module::expr::Expr::Await(std::boxed::Box::new(
          crate::domain::ts_module::expr::Expr::This
        ))
      ))
    );
    std::assert_ne!(
      returned,
      crate::domain::ts_module::stmt::Stmt::Return(std::option::Option::None)
    );
    let strings = crate::domain::ts_module::types::TsType::<Bare>::ArrayOf(std::boxed::Box::new(
      crate::domain::ts_module::types::TsType::String,
    ));
    std::assert_eq!(strings.clone(), strings);
    std::assert_ne!(strings, crate::domain::ts_module::types::TsType::String);
    std::assert!(!reads_a_host_class(&awaited));
  }

  #[test]
  fn a_module_in_a_vocabulary_with_no_dom_prints_through_the_one_printer() {
    // Test: a `Bare` house IIFE holding `start(1);`, `(ready as boolean[]);` and a `for`..`of` loop compiles
    // through `compile_native` to its TypeScript and its JavaScript, byte for byte: the assertion's type is in the
    // TypeScript only, and the artifact keeps the module's kind.
    // Justification: the printer is generic over the vocabulary (TW-10 E8 stage 2), so a vocabulary that is not
    // `Page` prints through the core's one printer and its two projections, with no second printer; that is what
    // lets a vocabulary defined outside the core be printed by it (the owner's ruling "Generic now, Page in core").
    type Expr = crate::domain::ts_module::expr::Expr<Bare>;
    type Stmt = crate::domain::ts_module::stmt::Stmt<Bare>;
    let ident = |text: &str| {
      crate::domain::js_literal::js_ident::JsIdent::new(text).expect("a test name is an identifier")
    };
    let name = |text: &str| -> Expr {
      Expr::Reference(crate::domain::ts_module::reference::Reference::Name(
        ident(text).into(),
      ))
    };
    let call = |callee: &str, arg: Expr| {
      Stmt::Expression(Expr::Call {
        callee: std::boxed::Box::new(name(callee)),
        args: std::vec![crate::domain::ts_module::argument::Argument::Value(arg)],
      })
    };
    let module = crate::domain::ts_module::module::TsModule::house_iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      std::vec![
        call(
          "start",
          Expr::Literal(crate::domain::ts_module::literal::Literal::Number(1.0))
        ),
        Stmt::Expression(Expr::As {
          value: std::boxed::Box::new(name("ready")),
          ty: crate::domain::ts_module::types::TsType::ArrayOf(std::boxed::Box::new(
            crate::domain::ts_module::types::TsType::Boolean,
          )),
        }),
        Stmt::ForOf {
          item: ident("item").into(),
          iterable: name("items"),
          body: std::vec![call("show", name("item"))],
        },
      ],
    );
    let artifact = crate::domain::compile_native::compile_native(&module);
    std::assert_eq!(
      artifact.ts(),
      "(function () {\n  start(1);\n  (ready as boolean[]);\n  for (const item of items) {\n    show(item);\n  }\n})();\n"
    );
    std::assert_eq!(
      artifact.js(),
      "(function () {\n  start(1);\n  (ready);\n  for (const item of items) {\n    show(item);\n  }\n})();\n"
    );
    std::assert_eq!(
      artifact.kind(),
      crate::domain::artifact::script_kind::ScriptKind::Classic
    );
  }
}
