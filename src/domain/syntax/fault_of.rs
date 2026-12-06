//! `fault_of`: a `boa_parser` error as a `SyntaxFault`.
//!
//! The match is EXHAUSTIVE, with no wildcard arm: when the parser grows a new kind of error this stops
//! compiling, so a new fault can never be silently filed under a position it does not have. The parser's
//! `Display` text is kept verbatim as the message. A reader failure cannot happen for text already in
//! memory, but it is a failure to parse and is reported as one, never as a valid script.
//!
//! Revision History
//! - 2026-10-23T20:50:00Z @AI(typewright-v1 P4): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The fault `error` describes.
pub(crate) fn fault_of(
  error: &boa_parser::Error,
) -> crate::domain::syntax::syntax_fault::SyntaxFault {
  let position = match error {
    boa_parser::Error::Expected { span, .. } | boa_parser::Error::Unexpected { span, .. } => {
      std::option::Option::Some(at(span.start().line_number(), span.start().column_number()))
    }
    boa_parser::Error::General { position, .. } => {
      std::option::Option::Some(at(position.line_number(), position.column_number()))
    }
    boa_parser::Error::Lex {
      err: boa_parser::lexer::Error::Syntax(_, position),
    } => std::option::Option::Some(at(position.line_number(), position.column_number())),
    boa_parser::Error::Lex {
      err: boa_parser::lexer::Error::IO(_),
    }
    | boa_parser::Error::AbruptEnd
    | boa_parser::Error::ScopeAnalysis { .. } => std::option::Option::None,
  };
  crate::domain::syntax::syntax_fault::SyntaxFault {
    position,
    message: error.to_string(),
  }
}

/// A position from the parser's line and column.
fn at(line: u32, column: u32) -> crate::domain::syntax::source_position::SourcePosition {
  crate::domain::syntax::source_position::SourcePosition { line, column }
}

#[cfg(test)]
mod tests {
  /// The fault for `error`.
  fn fault(error: boa_parser::Error) -> crate::domain::syntax::syntax_fault::SyntaxFault {
    super::fault_of(&error)
  }

  /// A position, the way the parser counts them.
  fn position(
    line: u32,
    column: u32,
  ) -> std::option::Option<crate::domain::syntax::source_position::SourcePosition> {
    std::option::Option::Some(crate::domain::syntax::source_position::SourcePosition {
      line,
      column,
    })
  }

  #[test]
  fn a_lexer_fault_carries_the_position_the_lexer_found() {
    // Test: a lexer syntax error keeps its position and its text.
    // Justification: a lexer fault is the one kind that no generated program can produce (the printer
    // never emits an unlexable token), so only a constructed error reaches this arm.
    let error = boa_parser::Error::Lex {
      err: boa_parser::lexer::Error::Syntax(
        std::boxed::Box::from("unterminated"),
        boa_ast::Position::new(4, 9),
      ),
    };
    let fault = fault(error);
    std::assert_eq!(fault.position, position(4, 9));
    std::assert!(fault.message.contains("unterminated"), "{}", fault.message);
  }

  #[test]
  fn a_general_fault_carries_its_position() {
    // Test: a `General` error (what a duplicate declaration is reported as) keeps its position.
    // Justification: this is the arm a duplicate `export const` reaches; the position must be the
    // parser's, not a default of 1:1 that happens to match.
    let fault = fault(boa_parser::Error::General {
      message: std::boxed::Box::from("declared twice"),
      position: boa_ast::Position::new(7, 3),
    });
    std::assert_eq!(fault.position, position(7, 3));
  }

  #[test]
  fn a_fault_the_parser_cannot_place_has_no_position() {
    // Test: an abrupt end, a scope-analysis error and a reader failure each report NO position.
    // Justification: inventing a position for them would send a reader to the wrong line, and filing a
    // reader failure as valid would pass a script nothing parsed; each is an Invalid verdict's fault.
    for error in [
      boa_parser::Error::AbruptEnd,
      boa_parser::Error::ScopeAnalysis { err: "scope" },
      boa_parser::Error::Lex {
        err: boa_parser::lexer::Error::IO(std::io::Error::other("closed")),
      },
    ] {
      let fault = fault(error);
      std::assert_eq!(fault.position, std::option::Option::None);
      std::assert!(!fault.message.is_empty());
    }
  }
}
