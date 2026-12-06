//! Type slots included in a structural digest.
//!
//! Revision History
//! - 2026-11-29T19:36:41Z @AI(typewright-v1 TW-4 audit projection, per the PRD's §3.6 "The audit projection" and §3.2 "derived, never supplied"): NEW. Select the slots read from the parsed tree.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum DigestMode {
  /// Read the complete parsed program.
  Full,
  /// Omit executable annotation slots and retain other TypeScript syntax.
  WithoutAnnotations,
  /// Read the JavaScript tree, omitting annotations, assertions and declarations of types.
  Erased,
}
