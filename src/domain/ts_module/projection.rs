//! `Projection::{TypeScript, JavaScript, AuditTypeScript}`: which rendering of one typed program to print.
//!
//! One printer, three projections; the JavaScript projection is the TypeScript projection with every
//! annotation and type node removed (plan M1B, D4; the model admits erasable syntax only, so erasure
//! is the whole compile, the owner's R-Q). The printer asks `prints_types` only where TypeScript syntax
//! stands: the annotation slots (`annotation_printer`, `return_annotation_printer`), a type assertion
//! (`expr_printer`, `as`), and a type import (`module_item_printer`, `import type`, erased whole). That is
//! what makes the erasure invariant hold by construction (`tests/suite/erasure_projection.rs` and the oracle's
//! erasure check prove it). Ambient `declare` items (`decl`, M1B) will print in
//! TypeScript and emit nothing in JavaScript.
//!
//! Revision History
//! - 2026-10-15T02:40:00Z @AI(typewright-v1 W0-A): NEW placeholder, no items. Owner: M1B.
//! - 2026-10-15T19:50:00Z @AI(typewright-v1 M1A + M1B partial, the subset the first generated seam needs):
//!   FILLED. `Projection::{TypeScript, JavaScript}` and `prints_types`.
//! - 2026-10-15T20:30:00Z @AI(typewright-v1 M1A + M1B partial, review fix): docs only: the type-assertion
//!   slot and the precedence table's reading are gone with `Expr::TypeAssertion`; `prints_types` has
//!   one reader, the annotation slot; the invariant's proof lives in `tests/erasure_projection.rs`.
//! - 2026-11-18T13:21:00Z @AI(typewright-v1 TW-11 L9, type imports): the module paragraph lists every reader of `prints_types` (the return annotation, the type assertion and now the type import had joined the annotation slot); docs only.
//! - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): the test files its comments name moved to `tests/suite/`, each a module of the crate's one test binary; comments only.
//! - 2026-11-29T19:24:24Z @AI(typewright-v1 TW-4 audit projection, per the PRD's §3.6 "The audit projection" and §3.2 "derived, never supplied"): add the QA projection.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Which rendering of a typed program the printer writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Projection {
  /// The typed program with its shipped annotations.
  TypeScript,
  /// The type-erased program a page or worker runs.
  JavaScript,
  /// TypeScript with every available derived annotation.
  AuditTypeScript,
}

impl Projection {
  /// Whether this projection prints the erasable type slots.
  pub const fn prints_types(self) -> bool {
    match self {
      Projection::TypeScript => true,
      Projection::JavaScript => false,
      Projection::AuditTypeScript => true,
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
