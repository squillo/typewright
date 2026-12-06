//! `lower_literal`: a literal type's value.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The literal; a numeric one (with a leading `-`, if any) keeps its source text. (The parser admits no other unary
/// operator in a literal type.)
pub fn lower_literal(
  literal: &oxc::ast::ast::TSLiteral<'_>,
  source: &crate::source_text::SourceText<'_>,
) -> std::result::Result<crate::literal::Literal, crate::dom_gen_error::DomGenError> {
  let refused = |span: oxc::span::Span, construct: &'static str| {
    crate::dom_gen_error::DomGenError::Unrepresented {
      line: source.line(span),
      construct,
    }
  };
  match literal {
    oxc::ast::ast::TSLiteral::BooleanLiteral(boolean) => {
      std::result::Result::Ok(crate::literal::Literal::Boolean(boolean.value))
    }
    oxc::ast::ast::TSLiteral::NumericLiteral(number) => std::result::Result::Ok(
      crate::literal::Literal::Number(std::string::String::from(source.slice(number.span))),
    ),
    oxc::ast::ast::TSLiteral::UnaryExpression(negative) => std::result::Result::Ok(
      crate::literal::Literal::Number(std::string::String::from(source.slice(negative.span))),
    ),
    oxc::ast::ast::TSLiteral::StringLiteral(string) => string
      .value
      .as_str()
      .map(|text| crate::literal::Literal::String(std::string::String::from(text)))
      .ok_or_else(|| {
        refused(
          string.span,
          "a string literal type holding a lone surrogate",
        )
      }),
    oxc::ast::ast::TSLiteral::BigIntLiteral(big) => {
      std::result::Result::Err(refused(big.span, "a bigint literal type"))
    }
    oxc::ast::ast::TSLiteral::TemplateLiteral(template) => std::result::Result::Err(refused(
      template.span,
      "a template literal type with no substitution",
    )),
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_lone_surrogate_and_a_template_with_no_substitution_are_refused_at_their_line() {
    // Test: `"\uD800"` and ``abc`` as literal types are `Unrepresented` at line 2.
    // Justification: a lone surrogate has no Rust string, and a template with no substitution is a literal form the
    // files do not use; both must stop the model rather than become another type.
    for (source, construct) in [
      (
        "type A = \"\\uD800\";",
        "a string literal type holding a lone surrogate",
      ),
      (
        "type A = `abc`;",
        "a template literal type with no substitution",
      ),
    ] {
      std::assert_eq!(
        crate::parse_declarations::parse_declarations(&std::format!("\n{source}\n")),
        std::result::Result::Err(crate::dom_gen_error::DomGenError::Unrepresented {
          line: 2,
          construct
        }),
        "{source}"
      );
    }
  }
}
