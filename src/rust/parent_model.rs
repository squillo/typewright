//! `ParentModel`: a parent the node doors (`Block::insert_node_before`, `Block::insert_node_at_end`) take, with
//! the content model its children are judged by: every `ContentModel` marker, by its own model, and a `Tagged`
//! element of a `FlowTag`, by the flow model `TextContent`, and the `ClosedShadowRoot` of a script's `ShadowHost`, by
//! `TextContent` too. Sealed: `ContentModel` and `FlowTag` are, and `ClosedShadowRoot` is this crate's.
//!
//! Revision History
//! - 2026-12-05T14:54:13Z @AI(typewright-v1 17-r3-tag, on the owner's ruling "Typed content model (Recommended)" and the consumer's request for a found section parent): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-27T23:11:44Z @AI(typewright-v1 0.2.0 overlay shadow host, on the owner's rulings "Update typewright" and "Shadow host door (Recommended)"): a `ClosedShadowRoot` is a parent of flow content, appended last, `do_not_recommend` so a refusal still names `ContentModel`.

/// A parent of the node doors and its children's content model.
pub trait ParentModel: crate::rust::ty::Ty {
  /// What the parent's children may be.
  type Model: crate::rust::model_kind::ModelKind;
}

impl<E: crate::rust::content_model::ContentModel> ParentModel for E {
  type Model = <E as crate::rust::content_model::ContentModel>::Model;
}

impl<K: crate::rust::flow_tag::FlowTag + 'static> ParentModel for crate::rust::tagged::Tagged<K> {
  type Model = crate::rust::text_content::TextContent;
}

#[diagnostic::do_not_recommend]
impl ParentModel for crate::rust::closed_shadow_root::ClosedShadowRoot {
  type Model = crate::rust::text_content::TextContent;
}
