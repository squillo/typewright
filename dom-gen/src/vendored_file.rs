//! `VendoredFile`: one vendored input and the SHA-256 its bytes must have.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A vendored file, by name inside the vendor directory, with its pinned digest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VendoredFile {
  /// The file's name inside `vendor_directory::VENDOR_DIRECTORY`.
  pub name: &'static str,
  /// The SHA-256 of its bytes, as 64 lowercase hexadecimal digits.
  pub sha256: &'static str,
}
