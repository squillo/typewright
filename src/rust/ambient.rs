//! `Ambient`: a type an ambient declaration can name, and where (0.2.0 Phase C, census mechanisms C and D).
//!
//! A foreign global's annotation is printed in a `declare` outside every script, so its type may name nothing a
//! script declares for itself: a decoded record (`Data<R>`), whose interface only the script that decodes it
//! declares, and what holds one. Every marker but those is `Ambient`; `Data<R>` has no implementation, and a
//! composite is one only when each of its parts is, so a type that names a decoded record is not one. `Reach` says
//! where the type can be named: `Everywhere`, or `DomOnly` when it names a DOM interface that lib.webworker.d.ts does
//! not declare. A leaf gives its own reach (dom-gen writes each generated marker's from the same `in_worker` fact the
//! audit reads, in `dom_reach`); a composite joins its parts' (`Reach::Join`), as the audit walks them; a state
//! record and a module namespace take the reach their macro writes from the fields or the exports
//! (`__private::ambient_fields`, `__private::ambient_exports`).
//!
//! `ForeignGlobal`'s constructors ask `PlacesAdmit<T>` of the global's places, which asks `Ambient` of `T`
//! everywhere and `WithoutDom` where a place has no DOM, so a global whose type names a decoded record, or a DOM
//! interface a worker lacks for a worker, does not compile; before 0.2.0 both were refused when the script was built.
//! Sealed through `Ty`. Each implementation is `#[diagnostic::do_not_recommend]`, so a refusal names the type the
//! author wrote and why it cannot be named, not which other types can.
//!
//! Revision History
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): NEW.

/// A type an ambient declaration can name: it names no decoded record. `Reach` says where.
#[diagnostic::on_unimplemented(
  message = "`{Self}` cannot be named by an ambient declaration",
  label = "this type names a decoded record (`Data<R>`)",
  note = "a foreign global's type is printed in a `declare` outside every script, and a decoded record's interface is declared only inside the script that decodes it"
)]
pub trait Ambient: crate::rust::ty::Ty {
  /// Where the type can be named: `Everywhere`, or `DomOnly`.
  type Reach: crate::rust::reach::Reach;
}
