//! `lower_signature`: the parts of any signature, as one `Signature`.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The signature; `line` is where it is declared, named when the return type is missing.
pub fn lower_signature(
  type_parameters: std::option::Option<&oxc::ast::ast::TSTypeParameterDeclaration<'_>>,
  this: std::option::Option<&oxc::ast::ast::TSThisParameter<'_>>,
  parameters: &oxc::ast::ast::FormalParameters<'_>,
  returns: std::option::Option<&oxc::ast::ast::TSTypeAnnotation<'_>>,
  line: u32,
  source: &crate::source_text::SourceText<'_>,
) -> std::result::Result<crate::signature::Signature, crate::dom_gen_error::DomGenError> {
  std::result::Result::Ok(crate::signature::Signature {
    type_parameters: crate::lower_type_parameters::lower_type_parameters(type_parameters, source)?,
    this: this
      .map(|this| {
        crate::lower_annotation::lower_annotation(
          this.type_annotation.as_deref(),
          source.line(this.span),
          "a `this` parameter with no type",
          source,
        )
      })
      .transpose()?,
    parameters: crate::lower_parameters::lower_parameters(parameters, source)?,
    returns: crate::lower_annotation::lower_annotation(
      returns,
      line,
      "a signature with no return type",
      source,
    )?,
  })
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_missing_return_type_or_this_type_is_refused_at_its_line() {
    // Test: a function with no return type and a method whose `this` has no type are `Unrepresented` at line 2.
    // Justification: an unwritten return type is `any`, and a guessed one would be checked as if the file said it.
    for (source, construct) in [
      ("declare function f();", "a signature with no return type"),
      (
        "interface A { m(this): void; }",
        "a `this` parameter with no type",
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
