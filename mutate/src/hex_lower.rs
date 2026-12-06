//! `hex_lower`: bytes as lowercase hexadecimal, two digits per byte.
//!
//! Revision History
//! - 2026-10-27T23:15:00Z @AI(typewright-v1 P14 phase 3): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `bytes` as lowercase hexadecimal.
pub fn hex_lower(bytes: &[u8]) -> std::string::String {
  bytes
    .iter()
    .map(|byte| std::format!("{byte:02x}"))
    .collect()
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_byte_is_two_lowercase_digits_with_the_leading_zero_kept() {
    // Test: nothing gives nothing; `00 ff 1a 0a` gives `00ff1a0a`.
    // Justification: a key is a fixed-width path component; `0a` rendered as `a` would shorten it, and `0A` would
    // make two spellings of one key.
    std::assert_eq!(super::hex_lower(&[]), "");
    std::assert_eq!(super::hex_lower(&[0x00, 0xff, 0x1a, 0x0a]), "00ff1a0a");
  }
}
