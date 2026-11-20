//! `Page`: the browser page's vocabulary, the body model's default (PRD-875-EXT TW-10 E8).
//!
//! Its interfaces are the core's `DomInterface` and `NodeInterface`, and its HTML sink write is `HtmlSinkWrite`,
//! so `Expr`, `TsType` and `Stmt` written alone are the Page model, the one every printer prints. On Scott's
//! ruling "Generic now, Page in core" (2026-11-18) it stays in the core as every model type's default; the move of
//! `DomInterface` and the DOM-only builders to `typewright-dom` is TW-7's.
//!
//! Revision History
//! - 2026-11-20T03:37:20Z @AI(PRD-875-EXT TW-10 E8, the vocabulary parameter, on Scott's ruling "Generic now, Page in core"): NEW.

/// The browser page's vocabulary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Page;

impl crate::domain::ts_module::vocabulary::Vocabulary for Page {
  type Interface = crate::domain::ts_module::dom_interface::DomInterface;
  type NodeInterface = crate::domain::ts_module::node_interface::NodeInterface;
  type HtmlSink = crate::domain::ts_module::html_sink::HtmlSinkWrite;
}
