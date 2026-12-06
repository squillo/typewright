//! `Ex::widen`: a value as a type it extends, a zero-cost upcast that prints nothing.
//!
//! Revision History
//! - 2026-12-05T21:49:13Z @AI(typewright-v1 19-char-class, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

impl<'s, E: crate::rust::ty::Ty> crate::rust::ex::Ex<'s, E> {
  /// The same value, typed as `P`, an ancestor of `E` (`Extends<P>`): same expression, same reads. A built
  /// `input` widened to `HtmlElement` reaches `HtmlElement`'s listen target, for example.
  pub fn widen<P: crate::rust::ty::Ty>(&self) -> crate::rust::ex::Ex<'s, P>
  where
    E: crate::rust::extends::Extends<P>,
  {
    crate::rust::ex::Ex::from_parts(self.expr().clone(), self.refs().to_vec())
  }
}
