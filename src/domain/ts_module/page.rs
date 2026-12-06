//! `Page`: the browser page's vocabulary, the body model's default (typewright-v1 TW-10 E8).
//!
//! Its interfaces are the core's `DomInterface` and `NodeInterface`, and its HTML sink write is `HtmlSinkWrite`,
//! so `Expr`, `TsType` and `Stmt` written alone are the Page model. On the owner's ruling "Generic now, Page in core"
//! (2026-11-18) it stays in the core as every model type's default; the move of `DomInterface` and the DOM-only
//! builders to `typewright-dom` is TW-7's.
//!
//! What the printer and the audit read through the vocabulary, `Page` answers with the code that answered before
//! the printer was generic: an interface is spelled by `DomInterface::text`, a sink write prints as
//! `HtmlSinkWrite::with_markup` builds it, and the element it writes through is its `target`. Whether a worker may
//! name an interface or a type is `DomInterface::in_worker`'s and `LibType::in_worker`'s answer.
//!
//! Revision History
//! - 2026-11-20T03:37:20Z @AI(typewright-v1 TW-10 E8, the vocabulary parameter, on the owner's ruling "Generic now, Page in core"): NEW.
//! - 2026-11-20T16:21:14Z @AI(typewright-v1 TW-10 E8 stage 2, on the owner's ruling "Generic now, Page in core"): `Page` answers the four reads the printer and the audit make through the vocabulary, by the Page-only code that made them before.
//! - 2026-11-21T01:11:43Z @AI(typewright-v1 TW-7 step (b), on the owner's rulings "Refuse every lib name" and "Two tables"): `Page` answers `LibType` with the generated `lib_type::LibType`, spelled by its `text`.
//! - 2026-11-25T23:18:07Z @AI(typewright-v1 TW-7 step (e), on the owner's ruling "Admit in_worker names"): `Page` answers whether a worker may name an interface or a type by `DomInterface::in_worker` and `LibType::in_worker`.
//! - 2026-11-27T21:17:15Z @AI(typewright-v1 security landing SEC-5, on the owner's ruling "One reductive landing first"): `sink_target` loses the `DocumentWrite` arm with the variant, so every Page sink write has a target; no answer for the other three changes.
//! - 2026-11-29T19:27:07Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): spell the generic head from the Page table.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The browser page's vocabulary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Page;

impl crate::domain::ts_module::vocabulary::Vocabulary for Page {
  type Interface = crate::domain::ts_module::dom_interface::DomInterface;
  type NodeInterface = crate::domain::ts_module::node_interface::NodeInterface;
  type HtmlSink = crate::domain::ts_module::html_sink::HtmlSinkWrite;

  fn interface_text(
    interface: &crate::domain::ts_module::dom_interface::DomInterface,
  ) -> &'static str {
    crate::domain::ts_module::dom_interface::DomInterface::text(*interface)
  }

  fn node_interface_text(
    node: &crate::domain::ts_module::node_interface::NodeInterface,
  ) -> &'static str {
    crate::domain::ts_module::dom_interface::DomInterface::text(node.interface())
  }

  fn sink_expr(
    write: &crate::domain::ts_module::html_sink::HtmlSinkWrite,
    markup: impl Fn(
      &crate::domain::ts_module::html_sink::TrustedHtml,
    ) -> crate::domain::ts_module::expr::Expr,
  ) -> crate::domain::ts_module::expr::Expr {
    write.with_markup(markup)
  }

  fn sink_target(
    write: &crate::domain::ts_module::html_sink::HtmlSinkWrite,
  ) -> std::option::Option<&crate::domain::ts_module::expr::Expr> {
    match write {
      crate::domain::ts_module::html_sink::HtmlSinkWrite::InnerHtml { target, .. }
      | crate::domain::ts_module::html_sink::HtmlSinkWrite::OuterHtml { target, .. }
      | crate::domain::ts_module::html_sink::HtmlSinkWrite::InsertAdjacentHtml { target, .. } => {
        std::option::Option::Some(target)
      }
    }
  }

  type LibType = crate::domain::ts_module::lib_type::LibType;

  fn lib_type_text(ty: &crate::domain::ts_module::lib_type::LibType) -> &'static str {
    crate::domain::ts_module::lib_type::LibType::text(*ty)
  }

  fn interface_in_worker(
    interface: &crate::domain::ts_module::dom_interface::DomInterface,
  ) -> bool {
    crate::domain::ts_module::dom_interface::DomInterface::in_worker(*interface)
  }

  fn lib_type_in_worker(ty: &crate::domain::ts_module::lib_type::LibType) -> bool {
    crate::domain::ts_module::lib_type::LibType::in_worker(*ty)
  }

  type LibGeneric = crate::domain::ts_module::lib_generic::LibGeneric;
  fn lib_generic_text(name: &Self::LibGeneric) -> &'static str {
    name.text()
  }
}
