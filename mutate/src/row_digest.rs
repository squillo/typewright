//! `row_digest`: the digest that commits a receipt entry to every row of its list.
//!
//! For each row in LIST order the bytes are `label TAB key TAB verdict LF` (the key as its 64 lowercase digits, the
//! verdict as `killed`, `expected` or `refused`); the digest is the SHA-256 of their concatenation. The layout is plain on
//! purpose: an auditor recomputes it OUTSIDE this crate with `printf` and `shasum -a 256`, the way the pinned goldens
//! were made. It is unambiguous because a label holds no TAB (the row is split on TAB) and no LF (the list is split
//! on LF), a key has a fixed width, and the verdict is a closed word. The label is in the digest though not in the
//! key, so renaming a mutant makes a receipt stale and costs one `write`, no mutant run.
//!
//! Revision History
//! - 2026-11-06T19:42:55Z @AI(typewright-v1 P14 phase 5): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-07T13:19:30Z @AI(typewright-v1 REFUSED verdict, on the owner's ruling "REFUSED verdict (Recommended)"): the verdict word may also be `refused` (documentation only; no code changed).

/// The digest of `rows`, each `(label, key, verdict)`, in the order given. No rows digest to `Key::of(b"")`.
pub fn row_digest(
  rows: &[(
    std::string::String,
    crate::key::Key,
    crate::row_verdict::RowVerdict,
  )],
) -> crate::key::Key {
  let bytes = rows.iter().fold(
    std::vec::Vec::<u8>::new(),
    |mut bytes, (label, key, verdict)| {
      bytes.extend_from_slice(label.as_bytes());
      bytes.push(b'\t');
      bytes.extend_from_slice(key.as_str().as_bytes());
      bytes.push(b'\t');
      bytes.extend_from_slice(verdict.word().as_bytes());
      bytes.push(b'\n');
      bytes
    },
  );
  crate::key::Key::of(&bytes)
}

#[cfg(test)]
mod tests {
  type Row = (
    std::string::String,
    crate::key::Key,
    crate::row_verdict::RowVerdict,
  );

  fn key(hex: &str) -> crate::key::Key {
    crate::key::Key::parse(hex).unwrap_or_else(|| std::panic!("not a key: {hex}"))
  }

  fn row(label: &str, seed: &str, verdict: crate::row_verdict::RowVerdict) -> Row {
    (
      label.to_string(),
      crate::key::Key::of(seed.as_bytes()),
      verdict,
    )
  }

  fn two_rows() -> std::vec::Vec<Row> {
    std::vec![
      row("A1", "key one", crate::row_verdict::RowVerdict::Killed),
      row("B2", "key two", crate::row_verdict::RowVerdict::Expected),
    ]
  }

  #[test]
  fn no_rows_digest_to_the_sha256_of_nothing() {
    // Test: an empty slice digests to `Key::of(b"")`, which is the SHA-256 of the empty message.
    // Justification: an empty list digests to the digest of no bytes, the value every auditor can write down; the
    // shape check refuses an entry with no rows, so this value can never be inside a valid receipt, but the fold
    // must still start from nothing and not from a separator.
    let digest = super::row_digest(&[]);
    std::assert_eq!(digest, crate::key::Key::of(b""));
    std::assert_eq!(
      digest.as_str(),
      "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
  }

  #[test]
  fn the_two_golden_row_sets_digest_to_the_values_made_outside_the_crate() {
    // Test: gate `digest` with X01-one (killed) and X02-two (expected), under the keys the pinned goldens give
    // them, digests to `2763319f...902a`; gate `mutate` with MR01-x (killed) digests to `61ffe42a...1e27`.
    // Justification: both values were made with `printf` and `shasum -a 256` outside the crate. Each separator, the
    // final line feed, the label, the key and the verdict is a byte of the hashed text, so a digest built any
    // other way than `label TAB key TAB verdict LF` per row cannot equal these.
    let digest_gate = [
      (
        "X01-one".to_string(),
        key("885815f30650adda962eb3427630df5cf025d3f4d5de0d59e830e27d579ccfc8"),
        crate::row_verdict::RowVerdict::Killed,
      ),
      (
        "X02-two".to_string(),
        key("23b2eb64c3702a67fe80b8727657f48641ab9259db3ccd811bdaa31fe935b6ca"),
        crate::row_verdict::RowVerdict::Expected,
      ),
    ];
    std::assert_eq!(
      super::row_digest(&digest_gate).as_str(),
      "2763319fc50fbd01705d0b3813d7c0b361786db9185441382d94be243f26902a"
    );
    let mutate_gate = [(
      "MR01-x".to_string(),
      key("ff885ca9c7455cb0ab80fe00ee5a042bbd5f7f30b9d43f50dfc30c71784a0ccf"),
      crate::row_verdict::RowVerdict::Killed,
    )];
    std::assert_eq!(
      super::row_digest(&mutate_gate).as_str(),
      "61ffe42afb79685ccfad7d990575985137bc278789012d82f8d031e137141e27"
    );
  }

  #[test]
  fn swapping_two_rows_changes_the_digest() {
    // Test: the same two rows in the other order digest differently, and the same order digests the same.
    // Justification: the list order is part of what a receipt commits to; a digest that ignored order would let a
    // reordered list (a different run order, different occurrence numbering) pass as the original.
    let rows = two_rows();
    let swapped = [rows[1].clone(), rows[0].clone()];
    std::assert_eq!(super::row_digest(&rows), super::row_digest(&two_rows()));
    std::assert_ne!(super::row_digest(&rows), super::row_digest(&swapped));
  }

  #[test]
  fn renaming_a_label_changes_the_digest() {
    // Test: changing one character of one row's label changes the digest.
    // Justification: the label is not in the mutant's key, so the digest is the only place a rename is visible; a
    // digest that left the label out would let a renamed mutant (a changed label in `mutants-*.tsv`) keep a
    // receipt that no longer describes the list.
    let rows = two_rows();
    let mut renamed = two_rows();
    renamed[1].0 = "B3".to_string();
    std::assert_ne!(super::row_digest(&rows), super::row_digest(&renamed));
  }

  #[test]
  fn changing_a_verdict_changes_the_digest() {
    // Test: flipping one row from `Expected` to `Killed` changes the digest.
    // Justification: toggling a note on a row turns an expected survivor into a claimed kill; the digest must see
    // it, since the key does not (a note is not in the key).
    let rows = two_rows();
    let mut flipped = two_rows();
    flipped[1].2 = crate::row_verdict::RowVerdict::Killed;
    std::assert_ne!(super::row_digest(&rows), super::row_digest(&flipped));
  }

  #[test]
  fn changing_a_key_changes_the_digest() {
    // Test: giving one row a different key changes the digest.
    // Justification: the key is what binds a row to the tree it was judged on (it covers the gate's base and the
    // edit); a digest that left it out would not notice a changed source file.
    let rows = two_rows();
    let mut moved = two_rows();
    moved[0].1 = crate::key::Key::of(b"another key");
    std::assert_ne!(super::row_digest(&rows), super::row_digest(&moved));
  }
}
