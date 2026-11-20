//! `Vocabulary`: the host vocabulary the one body model is written in (PRD-875-EXT TW-10 E8).
//!
//! The body model (`Expr`, `TsType`, `Stmt` and every type that carries them) is generic over a vocabulary.
//! The vocabulary is a PARAMETER of the one model, never a second model (SQUILLO_BOOK ch15 §527). It names the
//! types that stand in the model's host-specific positions: the interface that an `instanceof` class read and a
//! named host type spell (`Expr::DomClass`, `TsType::Dom`), the node interface a `NodeListOf<T>` holds
//! (`TsType::NodeListOf`), and the write through an HTML-parsing sink (`Stmt::HtmlSink`).
//!
//! Every model type defaults its parameter to `Page`, the browser page's vocabulary (`page`). So `Expr` written
//! alone is `Expr<Page>`, and every existing constructor, printer and consumer is the Page model, unchanged (Scott's
//! ruling "Generic now, Page in core", 2026-11-18). A vocabulary with no DOM sets those positions to an uninhabited
//! type, so a DOM read or an HTML sink write cannot be built in it.
//!
//! A vocabulary is a marker, and it is bounded by what the model derives: the model's `Debug`, `Clone`,
//! `PartialEq`, `Eq` and `Hash` impls are bounded on the parameter itself, and a borrowed key view is `Copy`.
//! hexser cannot register a generic type, so only a model type's Page instantiation is registered (`hex_arch`).
//!
//! Revision History
//! - 2026-11-20T03:37:20Z @AI(PRD-875-EXT TW-10 E8, the vocabulary parameter, on Scott's ruling "Generic now, Page in core"): NEW, with its test.

/// The types a host vocabulary puts in the body model's host-specific positions.
pub trait Vocabulary: std::fmt::Debug + Clone + Copy + PartialEq + Eq + std::hash::Hash {
  /// The interface an `instanceof` class read (`Expr::DomClass`) and a named host type (`TsType::Dom`) spell.
  type Interface: std::fmt::Debug + Clone + PartialEq + Eq + std::hash::Hash;
  /// The node interface a `NodeListOf<T>` holds (`TsType::NodeListOf`).
  type NodeInterface: std::fmt::Debug + Clone + PartialEq + Eq + std::hash::Hash;
  /// One write through an HTML-parsing sink (`Stmt::HtmlSink`).
  type HtmlSink: std::fmt::Debug + Clone + PartialEq;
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
}
