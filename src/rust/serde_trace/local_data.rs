//! Checked JSON data in the current script.
//!
//! Revision History
//! - 2026-12-03T21:22:06Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Register checked data declarations in the current script.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A record name with all declarations reached by its serde trace.
pub type LocalData = (
  crate::domain::ts_module::type_name::TypeName,
  Vec<crate::domain::data_model::data_decl::DataDecl>,
);
