//! `sha256_hex`: THE ONE PLACE a hash is computed in this crate. Everything that needs a content address
//! (`Key`, the tree hash, the record checksum) goes through it, so changing the function is a change to this file.
//!
//! SHA-256 is the hash N_BOOK `1. Getting Started/2. Workspaces.md` names for content-addressed caches
//! (`sha256-{input_hash}`), and `sha2` is the vetted RustCrypto implementation (the owner's ruling D2, 2026-10-27).
//!
//! Revision History
//! - 2026-10-27T23:15:00Z @AI(typewright-v1 P14 phase 3): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The SHA-256 of `bytes` as 64 lowercase hexadecimal digits.
pub fn sha256_hex(bytes: &[u8]) -> std::string::String {
  crate::hex_lower::hex_lower(&<sha2::Sha256 as sha2::Digest>::digest(bytes))
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_fips_180_4_vectors_hash_to_their_published_digests() {
    // Test: the empty message, `abc`, the 56-byte two-block message, and one million `a`, each against the digest
    // published in FIPS 180-4 / NIST's example values, written out by hand here.
    // Justification: the key of every cached kill is built from this function. A wrong hash that is still
    // deterministic would never be noticed by a test that only compares the function with itself.
    std::assert_eq!(
      super::sha256_hex(b""),
      "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    std::assert_eq!(
      super::sha256_hex(b"abc"),
      "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    std::assert_eq!(
      super::sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
      "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
    std::assert_eq!(
      super::sha256_hex(&std::vec![b'a'; 1_000_000]),
      "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
    );
  }
}
