//! `Reach`: where a type can be named, everywhere or only where a script has the DOM (0.2.0 Phase C, census
//! mechanisms C and D).
//!
//! A type's reach is `Ambient::Reach`. `Everywhere` is a type every place has: it names no DOM interface that
//! lib.webworker.d.ts lacks. `DomOnly` is a type only a place with the DOM has, the page and a content script. The
//! audit reads the same fact from the annotation (`audit::ty`): a DOM interface is refused where there is no DOM
//! unless a worker has it too. `Join` is the reach of a type made of two: `Everywhere` when both are, `DomOnly` when
//! either is, so a composite's reach is its parts' joined, as the audit walks its parts. Sealed by `ReachSeal`.
//!
//! Revision History
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): NEW.

/// Where a type can be named: `Everywhere`, or `DomOnly`.
pub trait Reach: crate::rust::reach_seal::ReachSeal + 'static {
  /// The reach of a type made of a part of this reach and a part of reach `B`.
  type Join<B: Reach>: Reach;

  /// Whether a type of this reach can be named only where a script has the DOM.
  const DOM_ONLY: bool;
}
