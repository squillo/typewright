//! `Comment`: a block comment or a JSDoc comment, as a node of the model.
//!
//! A comment holds caller text, so it is a node and never a string a caller formats: the printer
//! writes every line through the one comment encoder (`domain::js_literal::encode_comment`), which is
//! total, so building a comment cannot fail and no text can close the comment, leave the inline script
//! or hide from a reviewer. A comment always has at least one line (`first`), so the model cannot hold
//! a comment with no line, which would print the same bytes as a comment of one empty line.
//!
//! One line prints `/* text */` (or `/** text */`); more print one ` * line` per line between `/*` (or
//! `/**`) and ` */`. Both projections print it: a comment is not a type annotation, so erasure keeps it.
//!
//! Revision History
//! - 2026-11-15T01:55:00Z @AI(typewright-v1 TW-11 S1, L11): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Which comment the text is printed as.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CommentStyle {
  /// `/* ... */`.
  Block,
  /// `/** ... */`, the form documentation tools read.
  Doc,
}

/// One comment: its style and its lines, as the caller wrote them (unencoded).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comment {
  /// Block or JSDoc.
  pub style: CommentStyle,
  /// The first line (a comment always has one; it may be empty).
  pub first: std::string::String,
  /// The lines after the first, in order.
  pub rest: std::vec::Vec<std::string::String>,
}

impl Comment {
  /// A block comment of the one line `text`.
  ///
  /// ```
  /// let note = typewright::domain::ts_module::comment::Comment::block("ends */ here");
  /// std::assert_eq!(note.first, "ends */ here");
  /// ```
  pub fn block(text: &str) -> Comment {
    Comment {
      style: CommentStyle::Block,
      first: std::string::String::from(text),
      rest: std::vec::Vec::new(),
    }
  }

  /// A JSDoc comment of the one line `text`.
  pub fn doc(text: &str) -> Comment {
    Comment {
      style: CommentStyle::Doc,
      ..Comment::block(text)
    }
  }

  /// This comment with `text` added as its next line.
  ///
  /// ```
  /// let described = typewright::domain::ts_module::comment::Comment::doc("Adds two numbers.")
  ///   .and_line("")
  ///   .and_line("@returns the sum");
  /// std::assert_eq!(described.lines().count(), 3);
  /// ```
  pub fn and_line(mut self, text: &str) -> Comment {
    self.rest.push(std::string::String::from(text));
    self
  }

  /// Every line, the first included, in order.
  pub fn lines(&self) -> impl std::iter::Iterator<Item = &str> {
    std::iter::once(self.first.as_str()).chain(self.rest.iter().map(std::string::String::as_str))
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_comment_always_has_its_first_line() {
    // Test: the one-line constructors give one line, empty text included, and `and_line` appends in order.
    // Justification: a comment with no line would print the bytes of a comment of one empty line, so
    // the model must not be able to hold it.
    let empty = super::Comment::block("");
    std::assert_eq!(empty.lines().collect::<std::vec::Vec<&str>>(), [""]);
    let three = super::Comment::doc("a").and_line("").and_line("c");
    std::assert_eq!(three.style, super::CommentStyle::Doc);
    std::assert_eq!(
      three.lines().collect::<std::vec::Vec<&str>>(),
      ["a", "", "c"]
    );
    std::assert_eq!(super::Comment::block("a").style, super::CommentStyle::Block);
  }
}
