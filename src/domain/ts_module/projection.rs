//! `Projection::{TypeScript, JavaScript}`: which of the two renderings of one typed program to print.
//!
//! One printer, two projections; the JavaScript projection is the TypeScript projection with every
//! annotation and type node removed (plan M1B, D4; the model admits erasable syntax only, so erasure
//! is the whole compile, Scott's R-Q). The printer asks `prints_types` only where TypeScript syntax
//! stands: the annotation slots (`annotation_printer`, `return_annotation_printer`), a type assertion
//! (`expr_printer`, `as`), and a type import (`module_item_printer`, `import type`, erased whole). That is
//! what makes the erasure invariant hold by construction (`tests/suite/erasure_projection.rs` and the oracle's
//! erasure check prove it). Ambient `declare` items (`decl`, M1B) will print in
//! TypeScript and emit nothing in JavaScript.
//!
//! Revision History
//! - 2026-10-15T02:40:00Z @AI(PRD-875 W0-A): NEW placeholder, no items. Owner: M1B.
//! - 2026-10-15T19:50:00Z @AI(PRD-875 M1A + M1B partial, the subset the first generated seam needs):
//!   FILLED. `Projection::{TypeScript, JavaScript}` and `prints_types`.
//! - 2026-10-15T20:30:00Z @AI(PRD-875 M1A + M1B partial, review fix): docs only: the type-assertion
//!   slot and the precedence table's reading are gone with `Expr::TypeAssertion`; `prints_types` has
//!   one reader, the annotation slot; the invariant's proof lives in `tests/erasure_projection.rs`.
//! - 2026-11-18T13:21:00Z @AI(PRD-875-EXT TW-11 L9, type imports): the module paragraph lists every reader of `prints_types` (the return annotation, the type assertion and now the type import had joined the annotation slot); docs only.
//! - 2026-11-27T23:50:33Z @AI(PRD-875-EXT SPD-4, on Scott's ruling "Root tests into one binary"): the test files its comments name moved to `tests/suite/`, each a module of the crate's one test binary; comments only.

/// Which rendering of a typed program the printer writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Projection {
  /// The typed program, every erasable slot printed: for review and the QA type verdict.
  TypeScript,
  /// The type-erased program a page or worker runs.
  JavaScript,
}

impl Projection {
  /// Whether this projection prints the erasable type slots.
  pub const fn prints_types(self) -> bool {
    match self {
      Projection::TypeScript => true,
      Projection::JavaScript => false,
    }
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn only_the_typescript_projection_prints_types() {
    // Test: the one switch the printer reads at an erasable slot.
    // Justification: erasure is exactly "TypeScript minus the type slots"; this is the whole switch.
    std::assert!(super::Projection::prints_types(
      super::Projection::TypeScript
    ));
    std::assert!(!super::Projection::prints_types(
      super::Projection::JavaScript
    ));
  }
}
