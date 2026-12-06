//! `SourceText`: the file being modelled, with the line of any byte offset.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A source text and the byte offset of each of its lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceText<'s> {
  text: &'s str,
  /// The byte offset where each line starts; line 1 starts at 0.
  starts: std::vec::Vec<u32>,
}

impl<'s> SourceText<'s> {
  /// Indexes `text` by line.
  pub fn new(text: &'s str) -> Self {
    let starts = std::iter::once(0)
      .chain(
        text
          .match_indices('\n')
          .map(|(at, _)| u32::try_from(at + 1).unwrap_or(u32::MAX)),
      )
      .collect();
    SourceText { text, starts }
  }

  /// The text.
  pub fn text(&self) -> &'s str {
    self.text
  }

  /// The 1-based line holding the start of `span`.
  pub fn line(&self, span: oxc::span::Span) -> u32 {
    let index = self.starts.partition_point(|start| *start <= span.start);
    u32::try_from(index).unwrap_or(u32::MAX)
  }

  /// The text `span` covers.
  pub fn slice(&self, span: oxc::span::Span) -> &'s str {
    self
      .text
      .get(span.start as usize..span.end as usize)
      .unwrap_or("")
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_offset_is_on_the_line_that_holds_it() {
    // Test: in `ab\ncd\n\ne`, offsets 0 and 2 are line 1 (the newline belongs to its line), 3 is line 2, 6 is
    // line 3 (an empty line) and 7 is line 4; a span's slice is its text.
    // Justification: every refusal names a line, and a line off by one points a reader at the wrong declaration.
    let source = super::SourceText::new("ab\ncd\n\ne");
    let at = |offset: u32| source.line(oxc::span::Span::new(offset, offset));
    std::assert_eq!((at(0), at(2), at(3), at(6), at(7)), (1, 1, 2, 3, 4));
    std::assert_eq!(source.slice(oxc::span::Span::new(3, 5)), "cd");
    std::assert_eq!(source.text(), "ab\ncd\n\ne");
  }
}
