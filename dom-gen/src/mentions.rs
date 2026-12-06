//! `mentions`: whether a line of the declaration file names a type as a whole word.
//!
//! lib.dom.d.ts declares each member, and each interface's heading, on one line, so the lines of a declaration say
//! which types it refers to. A name counts only between characters that cannot continue an identifier, so
//! `MouseEventInit` does not mention `EventInit`.
//!
//! Revision History
//! - 2026-11-23T00:39:17Z @AI(typewright-v1 TW-7 (c) dictionaries, on the owner's rulings "Plan's builder", "Read trait", "Extends edges" and "Skip unmapped"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Whether `line` names `name` as a whole word.
pub fn mentions(line: &str, name: &str) -> bool {
  let word = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
  line.match_indices(name).any(|(start, _)| {
    !line[..start].chars().next_back().is_some_and(word)
      && !line[start + name.len()..].chars().next().is_some_and(word)
  })
}

#[cfg(test)]
mod tests {
  #[test]
  fn only_a_whole_word_is_a_mention() {
    // Test: `EventInit` is mentioned by a parameter type, at the start and at the end of a line, and in an
    // `extends`; not inside `MouseEventInit`, `EventInitDict`, `$EventInit` or `EventInit_`, nor in a line without it.
    // Justification: a dictionary goes to the area of the declarations that mention it, so a name found inside a
    // longer one would pull it to the wrong area.
    for line in [
      "new(type: string, init?: EventInit): Event;",
      "EventInit",
      "interface MouseEventInit extends EventInit {",
      "a: MouseEventInit; b: EventInit",
    ] {
      std::assert!(super::mentions(line, "EventInit"), "{line}");
    }
    for line in [
      "init?: MouseEventInit;",
      "eventInitDict: EventInitDict;",
      "$EventInit",
      "EventInit_",
      "type: string;",
    ] {
      std::assert!(!super::mentions(line, "EventInit"), "{line}");
    }
  }
}
