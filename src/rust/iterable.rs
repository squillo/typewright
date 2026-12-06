//! `Iterable`: a list `Block::walk` can visit, and the type of each of its items.
//!
//! `walk` prints `for (const item of list) { … }`, which TypeScript types through the list's `[Symbol.iterator]()`.
//! A marker implements this trait only where that iterator yields exactly `Item`: an array (`T[]`, `readonly T[]`)
//! yields its element, and lib.dom.d.ts declares `[Symbol.iterator](): ArrayIterator<TNode>` on `NodeListOf<TNode>`
//! and `[Symbol.iterator](): ArrayIterator<T>` on `HTMLCollectionOf<T>` (dom-gen's agreement test checks both against
//! the vendored file), so the DOM library alone types the loop. A string is iterable in JavaScript, by code point, but
//! is not offered here: walking one is a compile error (`tests/ui/typed/walk_over_a_string.rs`). The concrete DOM lists below yield a node, a string or a file. Sealed through `Ty`: only this crate's markers implement it.
//!
//! A marker that is not a list is refused with one message that names the supported lists, and no impl is recommended
//! (`diagnostic::do_not_recommend`), so the refusal reads the same whichever DOM areas are on.
//!
//! Revision History
//! - 2026-12-01T18:26:27Z @AI(typewright-v1 tour gap G9, on the owner's ruling "Typed list recursion (Recommended)"): NEW.
//! - 2026-12-03T20:34:40Z @AI(typewright-v1 G9, on the owner's ruling "Later lane (Recommended)"): Walk NodeList, DOMTokenList and FileList with their declared items.
//! - 2026-12-03T23:16:00Z @AI(typewright-v1 04, on the owner's ruling "Re-pin it (Recommended)"): Name each supported list in the walk diagnostic.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A list `Block::walk` visits: each item is an `Item`.
#[diagnostic::on_unimplemented(
  message = "`{Self}` is not a list `Block::walk` visits",
  label = "not a list",
  note = "a walk visits arrays and readonly arrays, NodeListOf, HTMLCollectionOf, NodeList and DOMTokenList with dom-core, and FileList with dom-files-storage"
)]
pub trait Iterable: crate::rust::ty::Ty {
  /// The type of each item.
  type Item: crate::rust::ty::Ty;
}

#[diagnostic::do_not_recommend]
impl<T: crate::rust::ty::Ty> Iterable for crate::rust::ts_array::TsArray<T> {
  type Item = T;
}

#[diagnostic::do_not_recommend]
impl<T: crate::rust::ty::Ty> Iterable for crate::rust::ts_readonly_array::TsReadonlyArray<T> {
  type Item = T;
}

#[cfg(feature = "dom-core")]
#[diagnostic::do_not_recommend]
impl<
  TNode: crate::rust::extends::Extends<crate::rust::dom::core::node::Node>
    + crate::rust::non_null::NonNull,
> Iterable for crate::rust::dom::core::node_list_of::NodeListOf<TNode>
{
  type Item = TNode;
}

#[cfg(feature = "dom-core")]
#[diagnostic::do_not_recommend]
impl<
  T: crate::rust::extends::Extends<crate::rust::element::Element> + crate::rust::non_null::NonNull,
> Iterable for crate::rust::dom::core::html_collection_of::HtmlCollectionOf<T>
{
  type Item = T;
}

#[cfg(feature = "dom-core")]
#[diagnostic::do_not_recommend]
impl Iterable for crate::rust::dom::core::node_list::NodeList {
  type Item = crate::rust::dom::core::node::Node;
}

#[cfg(feature = "dom-core")]
#[diagnostic::do_not_recommend]
impl Iterable for crate::rust::dom::core::dom_token_list::DomTokenList {
  type Item = crate::rust::ts_string::TsString;
}

#[cfg(feature = "dom-files-storage")]
#[diagnostic::do_not_recommend]
impl Iterable for crate::rust::dom::files_storage::file_list::FileList {
  type Item = crate::rust::dom::files_storage::file::File;
}

#[cfg(all(test, feature = "dom-files-storage"))]
mod tests {
  #[test]
  fn concrete_dom_lists_visit_the_items_the_library_declares() {
    fn name<L: super::Iterable>() -> Option<crate::domain::ts_module::types::TsType> {
      <L::Item as crate::rust::ty::Ty>::ts_type()
    }
    std::assert_eq!(
      name::<crate::rust::dom::core::node_list::NodeList>(),
      <crate::rust::dom::core::node::Node as crate::rust::ty::Ty>::ts_type()
    );
    std::assert_eq!(
      name::<crate::rust::dom::core::dom_token_list::DomTokenList>(),
      <crate::rust::ts_string::TsString as crate::rust::ty::Ty>::ts_type()
    );
    std::assert_eq!(
      name::<crate::rust::dom::files_storage::file_list::FileList>(),
      <crate::rust::dom::files_storage::file::File as crate::rust::ty::Ty>::ts_type()
    );
  }
}
