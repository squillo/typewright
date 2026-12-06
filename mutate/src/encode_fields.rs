//! `encode_fields`: a list of byte fields as ONE unambiguous byte string.
//!
//! Each field is written as its length (8 bytes, big-endian) and then its bytes. Plain concatenation would make
//! the lists `["a", "bc"]` and `["ab", "c"]` the same bytes, and a hash over it would be the same key for two
//! different questions: the collision a hand-made encoding invites. With the length first, a list of fields can
//! be read back in exactly one way, so equal bytes mean equal lists.
//!
//! Revision History
//! - 2026-10-27T23:15:00Z @AI(typewright-v1 P14 phase 3): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `fields`, each preceded by its length.
pub fn encode_fields(fields: &[&[u8]]) -> std::vec::Vec<u8> {
  fields
    .iter()
    .flat_map(|field| {
      (field.len() as u64)
        .to_be_bytes()
        .into_iter()
        .chain(field.iter().copied())
    })
    .collect()
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_field_is_its_big_endian_length_then_its_bytes() {
    // Test: no fields give no bytes; one empty field is eight zero bytes; `["ab", "c"]` is `2 ab 1 c` with the
    // lengths as 8-byte big-endian numbers.
    // Justification: the layout is part of every key. Pinning it byte for byte means a change to it cannot be an
    // accident (it would silently discard every cached kill).
    std::assert_eq!(super::encode_fields(&[]), std::vec::Vec::<u8>::new());
    std::assert_eq!(super::encode_fields(&[b""]), std::vec![0_u8; 8]);
    std::assert_eq!(
      super::encode_fields(&[b"ab", b"c"]),
      std::vec![
        0, 0, 0, 0, 0, 0, 0, 2, b'a', b'b', 0, 0, 0, 0, 0, 0, 0, 1, b'c'
      ]
    );
  }

  #[test]
  fn lists_that_concatenate_to_the_same_bytes_encode_differently() {
    // Test: `["a", "bc"]`, `["ab", "c"]` and `["abc"]` give three different byte strings.
    // Justification: this is the property the encoding exists for.
    let one = super::encode_fields(&[b"a", b"bc"]);
    let two = super::encode_fields(&[b"ab", b"c"]);
    let three = super::encode_fields(&[b"abc"]);
    std::assert_ne!(one, two);
    std::assert_ne!(one, three);
    std::assert_ne!(two, three);
  }
}
