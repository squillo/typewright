//! `parse_ledger`: the deviation ledger's entries, from its TOML.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): the test's entry claims `redeclared`, as `no-spelling` is gone.

/// The entries of the ledger `text`.
pub fn parse_ledger(
  text: &str,
) -> std::result::Result<
  std::vec::Vec<crate::ledger_entry::LedgerEntry>,
  crate::dom_gen_error::DomGenError,
> {
  toml::from_str::<crate::ledger_file::LedgerFile>(text)
    .map(|ledger| ledger.deviation)
    .map_err(|error| crate::dom_gen_error::DomGenError::Ledger {
      reason: error.to_string(),
    })
}

#[cfg(test)]
mod tests {
  #[test]
  fn entries_are_read_and_an_unknown_field_or_kind_is_refused() {
    // Test: one complete entry is read; an entry with an extra field, an unknown kind, a missing field, and a
    // top-level key other than `deviation` are each `Ledger`.
    // Justification: a field the reader ignored (a misspelt `reason`) would be an entry with less in it than it
    // seems to have.
    let entry = "[[deviation]]\nfact = \"f\"\nkind = \"redeclared\"\nhand = \"h\"\nlib = \"l\"\nreason = \"r\"\n";
    std::assert_eq!(
      super::parse_ledger(entry),
      std::result::Result::Ok(std::vec![crate::ledger_entry::LedgerEntry {
        fact: std::string::String::from("f"),
        kind: crate::deviation_kind::DeviationKind::Redeclared,
        hand: std::string::String::from("h"),
        lib: std::string::String::from("l"),
        reason: std::string::String::from("r"),
      }])
    );
    for refused in [
      std::format!("{entry}extra = 1\n"),
      entry.replace("redeclared", "unsound"),
      entry.replace("reason = \"r\"\n", ""),
      std::format!("other = 1\n{entry}"),
    ] {
      std::assert!(
        std::matches!(
          super::parse_ledger(&refused),
          std::result::Result::Err(crate::dom_gen_error::DomGenError::Ledger { .. })
        ),
        "{refused}"
      );
    }
  }
}
