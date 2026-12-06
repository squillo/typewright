//! `mutant_key`: the key of ONE mutant's verdict: the gate's base plus the edit the mutant makes.
//!
//! The question a cached kill answers is "this EDIT, on this exact tree": so the key is over the file, the old
//! and new fragments and the occurrence, and NOT over the label or the note. Renaming a mutant, or correcting its
//! note, asks the same question and must not discard a kill that cost twelve seconds.
//!
//! Revision History
//! - 2026-10-27T23:20:00Z @AI(typewright-v1 P14 phase 3): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Names the key's layout (see `gate_base`).
const TAG: &str = "typewright-mutate/key/v1/mutant";

/// The key of `row` in the gate whose base key is `base`.
pub fn mutant_key(base: &crate::key::Key, row: &crate::mutant_row::MutantRow) -> crate::key::Key {
  let occurrence = row.occurrence.to_string();
  crate::key::Key::of(&crate::encode_fields::encode_fields(&[
    TAG.as_bytes(),
    base.as_str().as_bytes(),
    row.file.as_bytes(),
    row.old.as_bytes(),
    row.new.as_bytes(),
    occurrence.as_bytes(),
  ]))
}

#[cfg(test)]
mod tests {
  fn row() -> crate::mutant_row::MutantRow {
    crate::mutant_row::MutantRow {
      label: "X01-one".to_string(),
      file: "src/a.rs".to_string(),
      old: "a + b".to_string(),
      new: "a - b".to_string(),
      occurrence: 1,
      note: std::option::Option::None,
    }
  }

  #[test]
  fn the_layout_is_pinned_byte_for_byte_against_an_independent_computation() {
    // Test: base `e19c44af...f877` (the gate golden) with file `src/a.rs`, old `a + b`, new `a - b`, occurrence 1
    // gives `885815f3...ccf8`, computed OUTSIDE this crate (`printf` fields, system `shasum -a 256`).
    // Justification: as for `gate_base`: the layout is what every stored key means.
    let base =
      crate::key::Key::parse("e19c44af54725751ae57275c233a9e72aacdce4aea9e135c22a3ac1a3d25f877")
        .unwrap_or_else(|| std::panic!("the golden base is not a key"));
    std::assert_eq!(
      super::mutant_key(&base, &row()).as_str(),
      "885815f30650adda962eb3427630df5cf025d3f4d5de0d59e830e27d579ccfc8"
    );
  }

  #[test]
  fn the_label_and_the_note_are_not_part_of_the_question() {
    // Test: a row with another label and a note has the same key.
    // Justification: renaming a mutant or explaining it better asks the same question, so it must hit.
    let base = crate::key::Key::of(b"base");
    let mut renamed = row();
    renamed.label = "Z99-renamed".to_string();
    renamed.note = std::option::Option::Some("a note".to_string());
    std::assert_eq!(
      super::mutant_key(&base, &row()),
      super::mutant_key(&base, &renamed)
    );
  }

  #[test]
  fn the_base_the_file_the_fragments_and_the_occurrence_each_change_the_key() {
    // Test: another base, file, old fragment, new fragment, or occurrence each give a different key.
    // Justification: any of them makes it a different mutant or a different tree.
    let base = crate::key::Key::of(b"base");
    let reference = super::mutant_key(&base, &row());
    std::assert_ne!(
      super::mutant_key(&crate::key::Key::of(b"other"), &row()),
      reference
    );
    let mut file = row();
    file.file = "src/b.rs".to_string();
    std::assert_ne!(super::mutant_key(&base, &file), reference);
    let mut old = row();
    old.old = "a +  b".to_string();
    std::assert_ne!(super::mutant_key(&base, &old), reference);
    let mut new = row();
    new.new = "a * b".to_string();
    std::assert_ne!(super::mutant_key(&base, &new), reference);
    let mut occurrence = row();
    occurrence.occurrence = 2;
    std::assert_ne!(super::mutant_key(&base, &occurrence), reference);
  }

  #[test]
  fn fragments_that_run_together_do_not_collide() {
    // Test: `old = "ab", new = "c"` and `old = "a", new = "bc"` give different keys.
    // Justification: the length-prefixed encoding is what keeps two edits from sharing a key.
    let base = crate::key::Key::of(b"base");
    let mut first = row();
    first.old = "ab".to_string();
    first.new = "c".to_string();
    let mut second = row();
    second.old = "a".to_string();
    second.new = "bc".to_string();
    std::assert_ne!(
      super::mutant_key(&base, &first),
      super::mutant_key(&base, &second)
    );
  }
}
