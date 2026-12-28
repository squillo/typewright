//! `EsLib`: the model of the vendored ES2022 library, for the agreement check only.
//!
//! The ES files use constructs the declaration model does not represent (`symbol`, `this` types, mapped and
//! conditional types, `infer`, `intrinsic`, ..), which lib.dom.d.ts does not. Nothing is generated from the ES lib,
//! so it is modelled declaration by declaration: every declaration the model represents is in `declarations`, folded
//! across the files as TypeScript folds them, and every name with a declaration it cannot represent is in
//! `unrepresented` with why, and in no map of `declarations`. A fact about an unrepresented name is never
//! checked against a part of it: a hand ES marker that names one is refused.
//!
//! Revision History
//! - 2026-12-24T21:15:19Z @AI(typewright-v1 0.2.0 Phase D step (b), on the owner's ruling "Hand-typed, lib-checked (Recommended)"): NEW.
//! - 2026-12-28T15:54:43Z @AI(typewright-v1 0.2.0 overlay promise, on the owner's ruling "Keep what lowers (Recommended)"): `dropped`, appended last: each interface kept without some members, with each member's reason.

/// The ES lib's represented declarations, and the names it could not represent.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EsLib {
  /// Every declaration of a name the model represents in every file that declares it, folded across the files.
  pub declarations: crate::declarations::Declarations,
  /// Each name left out of `declarations`, with the first reason: the file, the line and what the model does not
  /// represent there, or that the name is declared again where the model holds one declaration.
  pub unrepresented: std::collections::BTreeMap<std::string::String, std::string::String>,
  /// Each interface kept without some of its members (the owner's ruling "Keep what lowers (Recommended)"), with the
  /// reason of each member left out: the file, the line and what the model does not represent there.
  pub dropped: std::collections::BTreeMap<std::string::String, std::vec::Vec<std::string::String>>,
}
