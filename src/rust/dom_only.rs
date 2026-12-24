//! `DomOnly`: the reach of a type only a place with the DOM has (0.2.0 Phase C, census mechanisms C and D).
//!
//! A type of this reach names a DOM interface that lib.webworker.d.ts does not declare (or a DOM collection, which a
//! worker never has), so a foreign global of it can be declared for the page and a content script only. Joined with
//! any reach, it gives `DomOnly`.
//!
//! Revision History
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): NEW.

/// The reach of a type only a place with the DOM has.
#[derive(Debug)]
pub enum DomOnly {}

impl crate::rust::reach_seal::ReachSeal for DomOnly {}

impl crate::rust::reach::Reach for DomOnly {
  type Join<B: crate::rust::reach::Reach> = DomOnly;

  const DOM_ONLY: bool = true;
}
