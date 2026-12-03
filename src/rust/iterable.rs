//! `Iterable`: a list `Block::walk` can visit, and the type of each of its items.
//!
//! `walk` prints `for (const item of list) { … }`, which TypeScript types through the list's `[Symbol.iterator]()`.
//! A marker implements this trait only where that iterator yields exactly `Item`: an array (`T[]`, `readonly T[]`)
//! yields its element, and lib.dom.d.ts declares `[Symbol.iterator](): ArrayIterator<TNode>` on `NodeListOf<TNode>`
//! and `[Symbol.iterator](): ArrayIterator<T>` on `HTMLCollectionOf<T>` (dom-gen's agreement test checks both against
//! the vendored file), so the DOM library alone types the loop. A string is iterable in JavaScript, by code point, but
//! is not offered here: walking one is a compile error (`tests/ui/typed/walk_over_a_string.rs`). The other iterable
//! interfaces of lib.dom.d.ts are not offered yet. Sealed through `Ty`: only this crate's markers implement it.
//!
//! A marker that is not a list is refused with one message that names the four, and no impl is recommended
//! (`diagnostic::do_not_recommend`), so the refusal reads the same whichever DOM areas are on.
//!
//! Revision History
//! - 2026-12-01T18:26:27Z @AI(PRD-875-EXT tour gap G9, on Scott's ruling "Typed list recursion (Recommended)"): NEW.

/// A list `Block::walk` visits: each item is an `Item`.
#[diagnostic::on_unimplemented(
  message = "`{Self}` is not a list `Block::walk` visits",
  label = "not a list",
  note = "a walk visits an array, a readonly array, and with `dom-core` a `NodeListOf` or an `HTMLCollectionOf`"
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
