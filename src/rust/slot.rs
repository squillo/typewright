//! `Slot<'s, T>`: one element of an array, `a[i]`, proved in bounds by the printed check around it.
//!
//! the owner's write contract ("All three") sends an array write to a CHECKED SLOT only, and his ruling "Write only; reads
//! guarded" says what a slot offers: the write. `Block::if_slot` prints `if (Number.isInteger(i) && i >= 0 && i <
//! a.length) { ... }` and hands its body a slot; `Block::set_slot` writes `a[i] = v;` through it. An index that
//! passed that check names an element the array already has, so a write can neither leave a hole nor add a property
//! (`a[-1]`, `a[1.5]`, `a[a.length]`). The slot offers no read: TypeScript does not narrow `a[i]` by a bounds check,
//! so a read stays `TsArray::index`, typed `T | undefined`, with its guard. Growth is `TsArray::push` only.
//!
//! The check's body gets the slot by reference only, for the length of the call, and a slot has no public
//! constructor and no `Clone`, so no slot outlives the check that proved it (the compile-fail case
//! `slot_escapes_the_check` pins this).
//!
//! Revision History
//! - 2026-11-19T02:34:36Z @AI(typewright-v1 TW-11, write contract, on the owner's rulings "All three" and "Write only; reads guarded"): NEW.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The element `a[i]` of an array of `T`, inside the check that proved `i` in bounds.
pub struct Slot<'s, T: crate::rust::ty::Ty> {
  target: crate::domain::ts_module::reference::Reference,
  refs: std::vec::Vec<crate::rust::decl_ref::DeclRef>,
  brand: std::marker::PhantomData<fn(&'s ()) -> &'s ()>,
  kind: std::marker::PhantomData<fn(T) -> T>,
}

impl<'s, T: crate::rust::ty::Ty> Slot<'s, T> {
  /// The slot `target`, reading `refs`; only `Block::if_slot` calls this, inside its check.
  pub(crate) fn proved(
    target: crate::domain::ts_module::reference::Reference,
    refs: std::vec::Vec<crate::rust::decl_ref::DeclRef>,
  ) -> Slot<'s, T> {
    Slot {
      target,
      refs,
      brand: std::marker::PhantomData,
      kind: std::marker::PhantomData,
    }
  }

  /// The element, as an assignment target.
  pub(crate) fn target(&self) -> &crate::domain::ts_module::reference::Reference {
    &self.target
  }

  /// The declarations a write through the slot reads: the array's and the index's.
  pub(crate) fn refs(&self) -> &[crate::rust::decl_ref::DeclRef] {
    &self.refs
  }
}
