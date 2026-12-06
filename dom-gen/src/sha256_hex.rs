//! `sha256_hex`: the SHA-256 of some bytes, as lowercase hexadecimal.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The SHA-256 of `bytes` as 64 lowercase hexadecimal digits.
pub fn sha256_hex(bytes: &[u8]) -> std::string::String {
  <sha2::Sha256 as sha2::Digest>::digest(bytes)
    .iter()
    .map(|byte| std::format!("{byte:02x}"))
    .collect()
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_fips_180_4_vectors_hash_to_their_published_digests() {
    // Test: the empty message and `abc` hash to the digests FIPS 180-4's examples publish, written out here.
    // Justification: the vendored pins are only as good as this function; a function compared only with itself
    // could drop a digit's leading zero or use the wrong hash and never be noticed.
    std::assert_eq!(
      super::sha256_hex(b""),
      "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    std::assert_eq!(
      super::sha256_hex(b"abc"),
      "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
  }
}
