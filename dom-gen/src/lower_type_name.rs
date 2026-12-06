//! `lower_type_name`: a type name (`Element`, `WebAssembly.Module`) as text.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The name, a qualified name joined with `.`.
pub fn lower_type_name(
  name: &oxc::ast::ast::TSTypeName<'_>,
  source: &crate::source_text::SourceText<'_>,
) -> std::result::Result<std::string::String, crate::dom_gen_error::DomGenError> {
  match name {
    oxc::ast::ast::TSTypeName::IdentifierReference(identifier) => {
      std::result::Result::Ok(std::string::String::from(identifier.name.as_str()))
    }
    oxc::ast::ast::TSTypeName::QualifiedName(qualified) => std::result::Result::Ok(std::format!(
      "{}.{}",
      lower_type_name(&qualified.left, source)?,
      qualified.right.name.as_str()
    )),
    oxc::ast::ast::TSTypeName::ThisExpression(this) => {
      std::result::Result::Err(crate::dom_gen_error::DomGenError::Unrepresented {
        line: source.line(this.span),
        construct: "`this` as a type name",
      })
    }
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn this_as_a_name_is_refused_at_its_line() {
    // Test: `typeof this` and `typeof this.x` are `Unrepresented` at line 2.
    // Justification: `this` names the receiver, not a declaration; reading it as a type named "this" would be wrong.
    for source in [
      "type A = typeof this;",
      "interface A { m(): typeof this.x; }",
    ] {
      std::assert_eq!(
        crate::parse_declarations::parse_declarations(&std::format!("\n{source}\n")),
        std::result::Result::Err(crate::dom_gen_error::DomGenError::Unrepresented {
          line: 2,
          construct: "`this` as a type name",
        }),
        "{source}"
      );
    }
  }
}
