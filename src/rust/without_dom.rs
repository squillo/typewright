//! `WithoutDom`: a type a service worker and a worker have too (0.2.0 Phase C, census mechanisms C and D).
//!
//! An `Ambient` type is one exactly when its reach is `Everywhere`: it names no DOM interface that lib.webworker.d.ts
//! lacks. A place with no DOM admits a foreign global only of such a type (`PlacesAdmit`), so a refusal there says
//! that the type names a DOM interface, apart from the refusal of a decoded record, which `Ambient` gives first. The
//! one implementation is the blanket one over the reach, so no type can claim it apart from its reach.
//!
//! Revision History
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): NEW.

/// A type a service worker and a worker have too: an `Ambient` type whose reach is `Everywhere`.
#[diagnostic::on_unimplemented(
  message = "`{Self}` names a DOM interface, which a service worker and a worker do not have",
  label = "a DOM type",
  note = "declare the global for `InPage` and `InContentScript` only, or give it a type lib.webworker.d.ts declares too"
)]
pub trait WithoutDom: crate::rust::ambient::Ambient {}

#[diagnostic::do_not_recommend]
impl<T: crate::rust::ambient::Ambient<Reach = crate::rust::everywhere::Everywhere>> WithoutDom
  for T
{
}
