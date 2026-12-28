//! `lower_interface`: one interface declaration, before re-openings are folded and before it is classified.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-28T15:54:43Z @AI(typewright-v1 0.2.0 overlay promise, on the owner's ruling "Keep what lowers (Recommended)"): its header is `lower_interface_header`, lowered first, and its members after it, as before.

/// The declaration as an `Interface` with one line; its `class` is `Other` until `lower_statements` classifies it.
pub fn lower_interface(
  declaration: &oxc::ast::ast::TSInterfaceDeclaration<'_>,
  source: &crate::source_text::SourceText<'_>,
) -> std::result::Result<crate::interface::Interface, crate::dom_gen_error::DomGenError> {
  let header = crate::lower_interface_header::lower_interface_header(declaration, source)?;
  let members = declaration
    .body
    .body
    .iter()
    .map(|member| crate::lower_member::lower_member(member, source))
    .collect::<std::result::Result<std::vec::Vec<_>, _>>()?;
  std::result::Result::Ok(crate::interface::Interface { members, ..header })
}

#[cfg(test)]
mod tests {
  #[test]
  fn name_type_parameters_heritage_with_arguments_and_the_line_are_kept() {
    // Test: `interface A<T> extends B<T>, C {}` on line 2 is A, with T, extending B<T> then C, declared on line 2.
    // Justification: `HTMLCollectionOf<T>` and `NodeListOf<T>` are written this way; a dropped argument or a lost
    // parent would change every ancestor walk through them.
    match crate::parse_declarations::parse_declarations("\ninterface A<T> extends B<T>, C {}\n") {
      std::result::Result::Ok(declarations) => {
        let a = &declarations.interfaces["A"];
        std::assert_eq!(a.name, "A");
        std::assert_eq!(a.type_parameters.len(), 1);
        std::assert_eq!(a.lines, [2]);
        std::assert_eq!(
          a.extends,
          [
            crate::heritage::Heritage {
              name: std::string::String::from("B"),
              arguments: std::vec![crate::lib_type::LibType::Reference {
                name: std::string::String::from("T"),
                arguments: std::vec::Vec::new(),
              }],
            },
            crate::heritage::Heritage {
              name: std::string::String::from("C"),
              arguments: std::vec::Vec::new(),
            },
          ]
        );
      }
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }
}
