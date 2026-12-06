//! `parse_declarations`: a `.d.ts` text, parsed by oxc and modelled.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The model of `text`, a declaration file; a syntax error is `Parse` with oxc's diagnostics.
pub fn parse_declarations(
  text: &str,
) -> std::result::Result<crate::declarations::Declarations, crate::dom_gen_error::DomGenError> {
  let allocator = oxc::allocator::Allocator::default();
  let parsed = oxc::parser::Parser::new(&allocator, text, oxc::span::SourceType::d_ts()).parse();
  // A fatal error always comes with an error diagnostic (oxc's `ParserReturn::fatal_error`), so the diagnostics
  // decide both kinds: a recoverable syntax error refuses as surely as a fatal one.
  if parsed.diagnostics.has_errors() {
    return std::result::Result::Err(crate::dom_gen_error::DomGenError::Parse {
      diagnostics: (&parsed.diagnostics)
        .into_iter()
        .map(|diagnostic| std::format!("{diagnostic:?}"))
        .collect::<std::vec::Vec<_>>()
        .join("\n"),
    });
  }
  let source = crate::source_text::SourceText::new(text);
  if let std::option::Option::Some(directive) = parsed.program.directives.first() {
    return std::result::Result::Err(crate::dom_gen_error::DomGenError::Unrepresented {
      line: source.line(directive.span),
      construct: "a directive",
    });
  }
  crate::lower_statements::lower_statements(&parsed.program.body, &source, true)
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_syntax_error_is_a_parse_refusal_and_a_directive_is_unrepresented() {
    // Test: `interface {` (a fatal error) and `interface A { #a: B; }` (an error oxc recovers from) are each `Parse`
    // with a non-empty diagnostic; a file whose first line is `"use strict";` is `Unrepresented` at line 1; an empty
    // file is an empty model.
    // Justification: a file that does not parse has no tree to model, and a recovered parse must never be read as
    // the file.
    for source in ["interface {", "interface A { #a: B; }"] {
      match crate::parse_declarations::parse_declarations(source) {
        std::result::Result::Err(crate::dom_gen_error::DomGenError::Parse { diagnostics }) => {
          std::assert!(!diagnostics.is_empty(), "{source}");
        }
        other => std::panic!("{source}: expected Parse, got {other:?}"),
      }
    }
    std::assert_eq!(
      super::parse_declarations("\"use strict\";\ninterface A {}\n"),
      std::result::Result::Err(crate::dom_gen_error::DomGenError::Unrepresented {
        line: 1,
        construct: "a directive",
      })
    );
    std::assert_eq!(
      super::parse_declarations(""),
      std::result::Result::Ok(crate::declarations::Declarations::default())
    );
  }
}
