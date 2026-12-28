//! `CtorArgs<'s, R>`: the checked arguments of one constructor overload, for a value of `R`, in script `'s`.
//!
//! A generated class marker's `new_1`, `new_3`, `new_1_stream`, … each take the arguments of one supplied width of
//! that class's constructor, each an `Ex` `Assignable` to its parameter, and give one of these: the operands in
//! declared order and every read of each (the owner's rulings "Checked args to Block::construct (Recommended)" and
//! "Supplied JS arguments (Recommended)"). Only `Block::construct` takes it, and it prints `new C(operands)` once.
//! The fields are private and its constructor is crate-private, so only the generated code can make one: there is
//! no public class string, no argument `Vec` and no "any constructor". `'s` and `R` are invariant, so arguments of
//! one script never pass to another and arguments for one result never pass for another, not even a subtype. It is
//! compiled with `dom-core`, which every `dom-*` area turns on, because only the generated classes make one.
//!
//! Revision History
//! - 2026-11-29T21:44:27Z @AI(typewright-v1 TW-7 overloads slice 2, on the owner's ruling "Checked args to Block::construct (Recommended)"): NEW.
//! - 2026-12-01T15:28:18Z @AI(typewright-v1 tour gap G4 take-in, finding Q6 of the ARIA lane): `new` is compiled only with an area whose generated classes call it (animation, canvas, css, media, net, webaudio), so `dom-core` alone, as the harness's test build has it, leaves no dead code.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-28T18:53:11Z @AI(typewright-v1 0.2.0 overlay constructors, on the owner's ruling "Generate single ctors"): `CtorArgs::new` is compiled with `dom-core`, whose classes now have constructors, so the library builds with `dom-core` alone.

/// The arguments of one constructor overload whose result is an `R`.
pub struct CtorArgs<'s, R: crate::rust::ty::Ty> {
  operands: std::vec::Vec<crate::domain::ts_module::expr::Expr>,
  refs: std::vec::Vec<crate::rust::decl_ref::DeclRef>,
  brand: std::marker::PhantomData<fn(&'s ()) -> &'s ()>,
  kind: std::marker::PhantomData<fn(R) -> R>,
}

impl<'s, R: crate::rust::ty::Ty> CtorArgs<'s, R> {
  /// The arguments `operands`, in the order the constructor declares them, which read `refs`; only a generated
  /// class marker's constructor functions call this. It is compiled with `dom-core`, which every area extends and
  /// whose classes have constructors since a single-signature constructor is generated.
  #[cfg(feature = "dom-core")]
  pub(crate) fn new(
    operands: std::vec::Vec<crate::domain::ts_module::expr::Expr>,
    refs: &[crate::rust::decl_ref::DeclRef],
  ) -> CtorArgs<'s, R> {
    CtorArgs {
      operands,
      refs: refs.to_vec(),
      brand: std::marker::PhantomData,
      kind: std::marker::PhantomData,
    }
  }

  /// The operands, in order, and the declarations they read; only `Block::construct` calls this.
  pub(crate) fn into_parts(
    self,
  ) -> (
    std::vec::Vec<crate::domain::ts_module::expr::Expr>,
    std::vec::Vec<crate::rust::decl_ref::DeclRef>,
  ) {
    (self.operands, self.refs)
  }
}
