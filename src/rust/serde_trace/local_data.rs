//! Checked JSON data in the current script.
//!
//! Revision History
//! - 2026-12-03T21:22:06Z @AI(PRD-875-EXT G7, on Scott's ruling "Decoder from data model (Recommended)"): Register checked data declarations in the current script.

/// A record name with all declarations reached by its serde trace.
pub type LocalData = (
  crate::domain::ts_module::type_name::TypeName,
  Vec<crate::domain::data_model::data_decl::DataDecl>,
);
