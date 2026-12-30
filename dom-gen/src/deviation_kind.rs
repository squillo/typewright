//! `DeviationKind`: why a hand fact that differs from the file is still sound.
//!
//! Each kind is a claim the agreement check proves from the model before it accepts a ledger entry of that kind:
//! - `event-supertype`: the key delivers a supertype of the file's event (the handler is promised less);
//! - `parameter-subtype`: the member takes a subtype of the file's parameter (callers can pass less);
//! - `owner-subtype`: the member sits on a descendant of the interface that declares it (fewer receivers);
//! - `ancestors-subset`: the marker extends some of the file's ancestors, not all (fewer upcasts);
//! - `redeclared`: as `owner-subtype`, and an identical hand member sits on the hand ancestor that names the
//!   declaring interface (the hand repeats a member its non-generic impl does not pass down).
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `no-spelling` removed: every marker gives its `spelling`, so no marker's spelling is `None` for the kind to excuse, and the ledger refuses it; the test says so.
//! - 2026-12-30T06:00:13Z @AI(typewright-v1 0.2.0 Phase D step (b), Map and Set under the ES check, on the owner's ruling "Check in place (Recommended)"): `Instantiated` and `ArgumentReach`, the kinds of a generic ES marker's spelling and reach, appended last, with a test of their ledger text.

/// A ledger entry's soundness kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DeviationKind {
  /// The key delivers a supertype of the file's event.
  EventSupertype,
  /// The member takes a subtype of the file's parameter.
  ParameterSubtype,
  /// The member's owner is a descendant of the declaring interface.
  OwnerSubtype,
  /// The marker's ancestors are a subset of the file's.
  AncestorsSubset,
  /// The member repeats an identical hand member of an ancestor marker.
  Redeclared,
  /// The marker spells the file's generic interface with a type parameter fixed to a type that meets its constraint
  /// (`Map<string, T>` for `Map<K, V>`).
  Instantiated,
  /// The marker is reached wherever its argument is, which is never wider than everywhere.
  ArgumentReach,
}

impl DeviationKind {
  /// The kind as the ledger writes it.
  pub const fn text(self) -> &'static str {
    match self {
      DeviationKind::EventSupertype => "event-supertype",
      DeviationKind::ParameterSubtype => "parameter-subtype",
      DeviationKind::OwnerSubtype => "owner-subtype",
      DeviationKind::AncestorsSubset => "ancestors-subset",
      DeviationKind::Redeclared => "redeclared",
      DeviationKind::Instantiated => "instantiated",
      DeviationKind::ArgumentReach => "argument-reach",
    }
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_kind_reads_and_writes_as_its_ledger_text() {
    // Test: every kind's `text` deserializes back to that kind through the ledger's TOML, and an unknown kind does not.
    // Justification: an entry's kind is matched against the kinds the check proves; a misspelt or misread kind would
    // accept an entry under a claim nobody made.
    #[derive(serde::Deserialize)]
    struct Entry {
      kind: super::DeviationKind,
    }
    for kind in [
      super::DeviationKind::EventSupertype,
      super::DeviationKind::ParameterSubtype,
      super::DeviationKind::OwnerSubtype,
      super::DeviationKind::AncestorsSubset,
      super::DeviationKind::Redeclared,
    ] {
      let read = toml::from_str::<Entry>(&std::format!("kind = \"{}\"", kind.text()))
        .map(|entry| entry.kind);
      std::assert_eq!(read, std::result::Result::Ok(kind));
    }
    std::assert!(toml::from_str::<Entry>("kind = \"owner_subtype\"").is_err());
    std::assert!(toml::from_str::<Entry>("kind = \"no-spelling\"").is_err());
  }

  #[test]
  fn the_kinds_of_a_generic_marker_read_and_write_as_their_ledger_text() {
    // Test: `instantiated` and `argument-reach` deserialize back to their kinds through the ledger's TOML, and their
    // snake-case spellings do not.
    // Justification: a generic ES marker's spelling and reach are accepted only through entries of these kinds; a
    // misread kind would accept an entry under a claim nobody made.
    #[derive(serde::Deserialize)]
    struct Entry {
      kind: super::DeviationKind,
    }
    for kind in [
      super::DeviationKind::Instantiated,
      super::DeviationKind::ArgumentReach,
    ] {
      let read = toml::from_str::<Entry>(&std::format!("kind = \"{}\"", kind.text()))
        .map(|entry| entry.kind);
      std::assert_eq!(read, std::result::Result::Ok(kind));
    }
    std::assert!(toml::from_str::<Entry>("kind = \"argument_reach\"").is_err());
  }
}
