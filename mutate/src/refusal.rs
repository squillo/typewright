//! `Refusal`: a row's declaration that the Rust compiler REJECTS its mutant, and the check of a build log against it.
//!
//! THE GRAMMAR. A row declares a refusal in its sixth column, the note, written exactly as
//! `refuses <CODE> <FILE>`: the word `refuses`, one space, a rustc error code (`E` and four ASCII digits), one space,
//! and the file the compiler names, with no whitespace in it. `<FILE>` is spelled as rustc prints it after `-->`,
//! which is relative to the judge's cargo root (for a gate judged at the repository root, the path from the root).
//! A note whose first word is `refuses` (the note `refuses`, or `refuses` followed by a space or a tab) IS a
//! declaration, so it must match the grammar or the row is refused (`ListError::BadRefusal`): an expected-survivor
//! note can never begin with that word, and a typo in a declaration can never read as an excuse to survive.
//!
//! THE CHECK. A build log shows the refusal when one of its lines begins `error[<CODE>]: ` and the very next line is
//! that diagnostic's PRIMARY span, `--> <FILE>:<line>:<column>` after rustc's indentation, naming exactly `<FILE>`.
//! A secondary span (`:::`), a note's span later in the diagnostic, or the same code in another file does not count.
//!
//! THE EVIDENCE. The check returns the SHA-256 of the first matching pair, both lines exactly as rustc printed them
//! (indentation, message, line and column included), each ended by a line feed: `scripts/mutate.sh` computes the same
//! digest with `shasum -a 256`. It covers the line and column on purpose. A refusal record is keyed by the mutant's
//! key under its gate's base, which covers every byte of the judged tree, so an edit that moves the line already makes
//! a new key, a new record and a stale receipt: leaving the position out would buy no stability, and would give two
//! refusal sites with the same code in the same file the same digest. Covered, the digest names exactly what the
//! compiler said, and rerunning the mutant on that tree under that toolchain reproduces it byte for byte.
//!
//! Revision History
//! - 2026-12-07T13:16:20Z @AI(typewright-v1 REFUSED verdict, on the owner's ruling "REFUSED verdict (Recommended)"): NEW.
//! - 2026-12-07T16:32:05Z @AI(typewright-v1 REFUSED record, on the owner's ruling "Add refusal record (Recommended)"): the check returns the EVIDENCE, the SHA-256 of the matched line pair (`evidence`, replacing `found_in`), so a REFUSED row leaves a record a receipt names; a new test, appended last.

/// A declared refusal: the error code and the file of its primary span.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
  /// The rustc error code, `E` and four digits.
  pub code: std::string::String,
  /// The file of the primary span, as rustc prints it.
  pub file: std::string::String,
}

impl Refusal {
  /// Whether `note` is a refusal declaration at all: its first word is `refuses` (well formed or not).
  pub fn is_declared(note: &str) -> bool {
    note == "refuses" || note.starts_with("refuses ") || note.starts_with("refuses\t")
  }

  /// The refusal `note` declares, if it is exactly `refuses <CODE> <FILE>`.
  pub fn parse(note: &str) -> std::option::Option<Refusal> {
    let (code, file) = note.strip_prefix("refuses ")?.split_once(' ')?;
    let digits = code.strip_prefix('E')?;
    let code_ok = digits.len() == 4 && digits.bytes().all(|byte| byte.is_ascii_digit());
    let file_ok = !file.is_empty() && !file.chars().any(char::is_whitespace);
    (code_ok && file_ok).then(|| Refusal {
      code: std::string::String::from(code),
      file: std::string::String::from(file),
    })
  }

  /// The declaration as the note spells it.
  pub fn text(&self) -> std::string::String {
    std::format!("refuses {} {}", self.code, self.file)
  }

  /// The evidence that `log` shows the refusal, if it does: the SHA-256 of the FIRST matching line pair, the
  /// `error[<CODE>]: ...` line and its primary-span line, each exactly as printed and each ended by a line feed.
  pub fn evidence(&self, log: &str) -> std::option::Option<crate::key::Key> {
    let header = std::format!("error[{}]: ", self.code);
    log
      .lines()
      .zip(log.lines().skip(1))
      .find(|(line, next)| {
        line.starts_with(&header) && primary_file(next) == std::option::Option::Some(&self.file)
      })
      .map(|(line, next)| crate::key::Key::of(std::format!("{line}\n{next}\n").as_bytes()))
  }
}

/// The file of a primary-span line `--> <file>:<line>:<column>` (after leading spaces), if `line` is one.
fn primary_file(line: &str) -> std::option::Option<&str> {
  let span = line.trim_start_matches(' ').strip_prefix("--> ")?;
  let mut parts = span.rsplitn(3, ':');
  let column = parts.next()?;
  let row = parts.next()?;
  let file = parts.next()?;
  let number = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
  (number(column) && number(row)).then_some(file)
}

#[cfg(test)]
mod tests {
  /// A real rustc diagnostic of the shape cargo prints, with `code` and a primary span in `file`.
  fn diagnostic(code: &str, file: &str) -> std::string::String {
    std::format!(
      "   Compiling typewright v0.1.0\nerror[{code}]: no method named `then` found\n  --> {file}:41:10\n   |\n41 |     .then(x)\n   |      ^^^^ method not found\n\nerror: could not compile `typewright` (lib) due to 1 previous error\n"
    )
  }

  fn refusal(code: &str, file: &str) -> super::Refusal {
    super::Refusal {
      code: code.to_string(),
      file: file.to_string(),
    }
  }

  #[test]
  fn the_exact_grammar_parses_and_every_near_miss_does_not() {
    // Test: `refuses E0599 src/a.rs` parses to that code and file; a missing or extra part, a lower-case or short
    // code, a double space, a tab, a trailing space or a file holding a space are refused.
    // Justification: the grammar is the contract between a list and both judges; a loose reading would let two
    // judges disagree about which rows declare what.
    std::assert_eq!(
      super::Refusal::parse("refuses E0599 src/examples/load_more.rs"),
      std::option::Option::Some(refusal("E0599", "src/examples/load_more.rs"))
    );
    for bad in [
      "refuses",
      "refuses E0599",
      "refuses E0599 ",
      "refuses e0599 src/a.rs",
      "refuses E599 src/a.rs",
      "refuses E05999 src/a.rs",
      "refuses EX599 src/a.rs",
      "refuses 0599 src/a.rs",
      "refuses  E0599 src/a.rs",
      "refuses E0599  src/a.rs",
      "refuses E0599 src/a.rs ",
      "refuses E0599 src/a b.rs",
      "refuses E0599\tsrc/a.rs",
      "refuses\tE0599 src/a.rs",
      "Refuses E0599 src/a.rs",
      "it refuses E0599 src/a.rs",
    ] {
      std::assert_eq!(
        super::Refusal::parse(bad),
        std::option::Option::None,
        "{bad:?}"
      );
    }
  }

  #[test]
  fn a_note_is_a_declaration_exactly_when_its_first_word_is_refuses() {
    // Test: `refuses`, `refuses x` and `refuses\tx` are declarations; `refusesx`, ` refuses x`, `it refuses`, `-`
    // and an ordinary reason are not.
    // Justification: a declaration that does not parse must be refused, never read as an EXPECTED note, so the
    // judges must agree on what counts as an attempt to declare.
    for yes in [
      "refuses",
      "refuses x",
      "refuses\tx",
      "refuses E0599 src/a.rs",
    ] {
      std::assert!(super::Refusal::is_declared(yes), "{yes:?}");
    }
    for no in [
      "refusesx",
      " refuses x",
      "it refuses",
      "-",
      "equal at 2",
      "",
    ] {
      std::assert!(!super::Refusal::is_declared(no), "{no:?}");
    }
  }

  #[test]
  fn the_declaration_is_spelled_back_as_the_note_spells_it() {
    // Test: the text of a parsed declaration is the note it came from.
    // Justification: the verdict lines quote it, and a reader matches them against the list.
    let note = "refuses E0277 src/lib.rs";
    std::assert_eq!(
      super::Refusal::parse(note).map(|refusal| refusal.text()),
      std::option::Option::Some(note.to_string())
    );
  }

  #[test]
  fn a_log_shows_the_refusal_only_with_the_same_code_and_a_primary_span_in_the_same_file() {
    // Test: the code and file declared are found; another code, another file, a file that merely ends or starts
    // like the declared one, and a span not on the line after the header are not.
    // Justification: this is the whole rule of the REFUSED verdict. Any looser match would let a mutant that broke
    // the build somewhere else count as a kill.
    let wanted = refusal("E0599", "src/examples/extension_popup.rs");
    std::assert!(
      wanted
        .evidence(&diagnostic("E0599", "src/examples/extension_popup.rs"))
        .is_some()
    );
    for log in [
      diagnostic("E0308", "src/examples/extension_popup.rs"),
      diagnostic("E0599", "src/examples/load_more.rs"),
      diagnostic("E0599", "x/src/examples/extension_popup.rs"),
      diagnostic("E0599", "src/examples/extension_popup.rs.bak"),
      std::string::String::from(
        "error[E0599]: no method\n\n  --> src/examples/extension_popup.rs:4:2\n",
      ),
      std::string::String::from(
        "error[E0599]: no method\n  ::: src/examples/extension_popup.rs:4:2\n",
      ),
      std::string::String::from("error[E0599]: no method\n"),
      std::string::String::from(""),
    ] {
      std::assert_eq!(wanted.evidence(&log), std::option::Option::None, "{log}");
    }
  }

  #[test]
  fn the_primary_span_must_end_in_a_line_and_a_column() {
    // Test: `--> f:3:4` and an unindented `--> f:3:4` give `f`; a span missing its column, with a non-number, with
    // an empty number, or a line without the arrow give nothing.
    // Justification: the line and column are what make the line rustc's span and not text a message printed.
    std::assert_eq!(
      super::primary_file("  --> f:3:4"),
      std::option::Option::Some("f")
    );
    std::assert_eq!(
      super::primary_file("--> a/b.rs:30:41"),
      std::option::Option::Some("a/b.rs")
    );
    for no in [
      "  --> f:3",
      "  --> f:3:x",
      "  --> f:x:3",
      "  --> f::3",
      "  --> f:3:",
      "  -> f:3:4",
      "\t--> f:3:4",
      "",
    ] {
      std::assert_eq!(super::primary_file(no), std::option::Option::None, "{no:?}");
    }
  }
  #[test]
  fn the_evidence_is_the_digest_of_the_first_matching_line_pair_exactly_as_printed() {
    // Test: the evidence of a log is `Key::of` the header line and the span line, each with a line feed, exactly as
    // printed; a log whose FIRST matching pair is the one taken, when two match; and a span at another line gives
    // another digest.
    // Justification: the digest is what a receipt names as the refusal's evidence and what the bash tool computes
    // with `shasum`; it must be one defined set of bytes, and it covers the position (see the module note).
    let wanted = refusal("E0599", "src/a.rs");
    let first = "error[E0599]: no method named `x`\n  --> src/a.rs:3:9\n";
    let second = "error[E0599]: no method named `y`\n  --> src/a.rs:7:1\n";
    std::assert_eq!(
      wanted.evidence(first),
      std::option::Option::Some(crate::key::Key::of(first.as_bytes()))
    );
    std::assert_eq!(
      wanted.evidence(&std::format!("warning: w\n{first}{second}")),
      std::option::Option::Some(crate::key::Key::of(first.as_bytes()))
    );
    std::assert_ne!(wanted.evidence(first), wanted.evidence(second));
  }
}
