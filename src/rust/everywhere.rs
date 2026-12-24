//! `Everywhere`: the reach of a type every place has (0.2.0 Phase C, census mechanisms C and D).
//!
//! A type of this reach names no DOM interface that lib.webworker.d.ts lacks, so a foreign global of it can be
//! declared for a service worker and a worker as well as for the page and a content script. Joined with a reach `B`,
//! it gives `B`.
//!
//! Revision History
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): NEW.

/// The reach of a type every place has.
#[derive(Debug)]
pub enum Everywhere {}

impl crate::rust::reach_seal::ReachSeal for Everywhere {}

impl crate::rust::reach::Reach for Everywhere {
  type Join<B: crate::rust::reach::Reach> = B;

  const DOM_ONLY: bool = false;
}
