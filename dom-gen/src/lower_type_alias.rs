//! `lower_type_alias`: `type X<T> = ...;`.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-11-21T00:41:29Z @AI(typewright-v1 TW-7 step (a), mutation review): a test of the alias's name, parameters, type and line (kills DG091).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The alias.
pub fn lower_type_alias(
  alias: &oxc::ast::ast::TSTypeAliasDeclaration<'_>,
  source: &crate::source_text::SourceText<'_>,
) -> std::result::Result<crate::type_alias::TypeAlias, crate::dom_gen_error::DomGenError> {
  std::result::Result::Ok(crate::type_alias::TypeAlias {
    name: std::string::String::from(alias.id.name.as_str()),
    type_parameters: crate::lower_type_parameters::lower_type_parameters(
      alias.type_parameters.as_deref(),
      source,
    )?,
    ty: crate::lower_type::lower_type(&alias.type_annotation, source)?,
    line: source.line(alias.span),
  })
}

#[cfg(test)]
mod tests {
  #[test]
  fn an_alias_keeps_its_name_its_parameters_its_type_and_its_line() {
    // Test: `type X<T> = T | null;` on line 3 is the alias X with one parameter T, the type `T | null`, at line 3.
    // Justification: a refusal or a ledger row about an alias cites this line; a wrong line sends the reader to the
    // wrong declaration of a 40,000-line file.
    match crate::parse_declarations::parse_declarations("\n\ntype X<T> = T | null;\n") {
      std::result::Result::Ok(declarations) => {
        let alias = &declarations.type_aliases["X"];
        std::assert_eq!(
          (
            alias.name.as_str(),
            alias.type_parameters.len(),
            crate::render_type::render_type(&alias.ty),
            alias.line
          ),
          ("X", 1, std::string::String::from("T | null"), 3)
        );
      }
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }
}
