//! `lower_type_parameters`: a type parameter list, with each constraint and default.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The type parameters in order; none when there is no list.
pub fn lower_type_parameters(
  declaration: std::option::Option<&oxc::ast::ast::TSTypeParameterDeclaration<'_>>,
  source: &crate::source_text::SourceText<'_>,
) -> std::result::Result<
  std::vec::Vec<crate::type_parameter::TypeParameter>,
  crate::dom_gen_error::DomGenError,
> {
  let std::option::Option::Some(declaration) = declaration else {
    return std::result::Result::Ok(std::vec::Vec::new());
  };
  declaration
    .params
    .iter()
    .map(|parameter| {
      if parameter.r#in || parameter.out || parameter.r#const {
        return std::result::Result::Err(crate::dom_gen_error::DomGenError::Unrepresented {
          line: source.line(parameter.span),
          construct: "a type parameter with an `in`, `out` or `const` modifier",
        });
      }
      std::result::Result::Ok(crate::type_parameter::TypeParameter {
        name: std::string::String::from(parameter.name.name.as_str()),
        constraint: parameter
          .constraint
          .as_ref()
          .map(|constraint| crate::lower_type::lower_type(constraint, source))
          .transpose()?,
        default: parameter
          .default
          .as_ref()
          .map(|default| crate::lower_type::lower_type(default, source))
          .transpose()?,
      })
    })
    .collect()
}

#[cfg(test)]
mod tests {
  #[test]
  fn constraint_and_default_are_kept_and_a_modifier_is_refused() {
    // Test: `<K extends keyof M = D, T>` lowers to K with its constraint and default and T with neither; an `in`, an
    // `out` or a `const` modifier is `Unrepresented` at line 2.
    // Justification: the event-map overloads are read through the `keyof` constraint and `closest` through its
    // default (plan §2: "a type-parameter default keeps only its default"); a variance modifier changes the type.
    match crate::parse_declarations::parse_declarations("type A<K extends keyof M = D, T> = K;") {
      std::result::Result::Ok(declarations) => std::assert_eq!(
        declarations.type_aliases["A"].type_parameters,
        [
          crate::type_parameter::TypeParameter {
            name: std::string::String::from("K"),
            constraint: std::option::Option::Some(crate::lib_type::LibType::Keyof(
              std::boxed::Box::new(crate::lib_type::LibType::Reference {
                name: std::string::String::from("M"),
                arguments: std::vec::Vec::new()
              })
            )),
            default: std::option::Option::Some(crate::lib_type::LibType::Reference {
              name: std::string::String::from("D"),
              arguments: std::vec::Vec::new(),
            }),
          },
          crate::type_parameter::TypeParameter {
            name: std::string::String::from("T"),
            constraint: std::option::Option::None,
            default: std::option::Option::None,
          },
        ]
      ),
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
    for source in [
      "type A<in T> = T;",
      "interface A<out T> {}",
      "declare function f<const T>(): T;",
    ] {
      std::assert_eq!(
        crate::parse_declarations::parse_declarations(&std::format!("\n{source}\n")),
        std::result::Result::Err(crate::dom_gen_error::DomGenError::Unrepresented {
          line: 2,
          construct: "a type parameter with an `in`, `out` or `const` modifier",
        }),
        "{source}"
      );
    }
  }
}
