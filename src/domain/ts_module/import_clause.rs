//! `ImportClause`: what an `import` declaration takes from its module.
//!
//! Two forms today: `SideEffect` (`import 'specifier';`, the module is loaded and evaluated, nothing
//! is bound) and `Named` (`import { a, b as c } from 'specifier';`, an empty list is `import {} from
//! 'specifier';`, which also binds nothing but is a different program). Default and namespace imports
//! are LAST-POSITION variants when a seam needs them.
//!
//! Revision History
//! - 2026-10-23T18:41:00Z @AI(PRD-875-EXT P1): NEW. `SideEffect`, `Named`.

/// What one `import` declaration binds.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ImportClause {
  /// `import 'specifier';`: load the module for its effects and bind nothing.
  SideEffect,
  /// `import { a, b as c } from 'specifier';`.
  Named(std::vec::Vec<crate::domain::ts_module::import_name::ImportName>),
}
