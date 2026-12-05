//! `Ex::widen`: a value as a type it extends, a zero-cost upcast that prints nothing.
//!
//! Revision History
//! - 2026-12-05T21:49:13Z @AI(PRD-875-EXT 19-char-class, on Scott's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.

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
