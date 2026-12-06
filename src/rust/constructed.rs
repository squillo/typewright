//! `Constructed`: a type a DOM class's constructor gives, and the class whose name `new` reads for it.
//!
//! It is the sealed association `Block::construct` reads: the arguments say which value they make (`CtorArgs<'s,
//! R>`), and `R::Class` is the class whose global constructor makes it, read as every class read is
//! (`InstanceClass`). Today every implementation is a generated class marker that names itself, since every
//! constructor this slice generates gives its bare class; the association is kept apart from `InstanceClass` so a
//! later constructor whose result is an application of its class (`ReadableStream<R>`) can read the bare class
//! without that application becoming a class an `instanceof` could narrow to. Sealed through `Ty`, and compiled with
//! `dom-core`, which every `dom-*` area turns on, because only the generated classes implement it.
//!
//! Revision History
//! - 2026-11-29T21:44:56Z @AI(typewright-v1 TW-7 overloads slice 2, on the owner's ruling "Checked args to Block::construct (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A type a DOM class's constructor gives.
pub trait Constructed: crate::rust::non_null::NonNull {
  /// The class whose constructor gives it.
  type Class: crate::rust::instance_class::InstanceClass;
}
