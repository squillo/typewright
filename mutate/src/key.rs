//! `Key`: a 256-bit content address, as 64 lowercase hexadecimal digits.
//!
//! Used for every content hash in the ledger: a tree hash, the orchestrator's own identity, and the key of one
//! mutant's verdict. The constructor is private to this module on purpose. A `Key` can come from hashing bytes
//! (`of`) or from text that IS exactly 64 lowercase hex digits (`parse`), and nothing else, so a `Key` is the only
//! thing that ever becomes part of a path in the ledger and no string from a list, a record or an argument can
//! walk out of it (`../`, `/`, a NUL and an upper-case spelling of the same key are all refused by `parse`).
//!
//! Revision History
//! - 2026-10-27T23:15:00Z @AI(typewright-v1 P14 phase 3): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A content address: 64 lowercase hexadecimal digits.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Key(std::string::String);

impl Key {
  /// The SHA-256 of `bytes`.
  pub fn of(bytes: &[u8]) -> Key {
    Key(crate::digest::sha256_hex(bytes))
  }

  /// `text` as a key, if it is exactly 64 lowercase hexadecimal digits.
  pub fn parse(text: &str) -> std::option::Option<Key> {
    (text.len() == 64
      && text
        .bytes()
        .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')))
    .then(|| Key(text.to_string()))
  }

  /// The 64 digits.
  pub fn as_str(&self) -> &str {
    &self.0
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn of_hashes_the_bytes_and_the_result_parses_back_to_itself() {
    // Test: `Key::of(b"abc")` shows the published SHA-256 of `abc`, and parsing its text gives the same key.
    // Justification: a key read back from a file name must equal the key it was written under.
    let key = super::Key::of(b"abc");
    std::assert_eq!(
      key.as_str(),
      "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    std::assert_eq!(
      super::Key::parse(key.as_str()),
      std::option::Option::Some(key)
    );
  }

  #[test]
  fn only_exactly_sixty_four_lowercase_hex_digits_parse() {
    // Test: 63 and 65 digits, an upper-case digit, a `g`, an empty string, a path-shaped string of 64 bytes, and
    // 32 two-byte characters (64 BYTES but not hex) are all refused; 64 zeros and 64 `f` are accepted.
    // Justification: a `Key` becomes a path component, so what it accepts is the whole defence against a crafted
    // record or argument reaching outside the ledger.
    let ok = "0".repeat(64);
    std::assert!(super::Key::parse(&ok).is_some());
    std::assert!(super::Key::parse(&"f".repeat(64)).is_some());
    std::assert!(super::Key::parse(&ok[..63]).is_none());
    std::assert!(super::Key::parse(&std::format!("{ok}0")).is_none());
    std::assert!(super::Key::parse(&std::format!("A{}", &ok[1..])).is_none());
    std::assert!(super::Key::parse(&std::format!("g{}", &ok[1..])).is_none());
    std::assert!(super::Key::parse("").is_none());
    std::assert!(super::Key::parse(&std::format!("../{}", "0".repeat(61))).is_none());
    std::assert!(super::Key::parse(&"é".repeat(32)).is_none());
  }
}
