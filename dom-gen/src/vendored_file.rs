//! `VendoredFile`: one vendored input and the SHA-256 its bytes must have.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

/// A vendored file, by name inside the vendor directory, with its pinned digest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VendoredFile {
  /// The file's name inside `vendor_directory::VENDOR_DIRECTORY`.
  pub name: &'static str,
  /// The SHA-256 of its bytes, as 64 lowercase hexadecimal digits.
  pub sha256: &'static str,
}
