//! Type slots included in a structural digest.
//!
//! Revision History
//! - 2026-11-29T19:36:41Z @AI(PRD-875-EXT TW-4 audit projection, per the PRD's §3.6 "The audit projection" and §3.2 "derived, never supplied"): NEW. Select the slots read from the parsed tree.

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum DigestMode {
  /// Read the complete parsed program.
  Full,
  /// Omit executable annotation slots and retain other TypeScript syntax.
  WithoutAnnotations,
  /// Read the JavaScript tree, omitting annotations, assertions and declarations of types.
  Erased,
}
