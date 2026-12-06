//! `substitute_defaults`: a type with each defaulted type parameter replaced by its default.
//!
//! `querySelector<E extends Element = Element>(selectors: string): E | null` returns `Element | null` when no type
//! argument is written, which is how every hand member calls it. The substitution reaches through unions, arrays and
//! reference arguments, the depth at which the agreement check compares types. A parameter deeper than that, or one
//! with no default, is left as its name: it then matches no hand type, so it can only fail a comparison, never pass
//! one.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `ty` with the defaulted parameters of `type_parameters` replaced by their defaults.
pub fn substitute_defaults(
  ty: &crate::lib_type::LibType,
  type_parameters: &[crate::type_parameter::TypeParameter],
) -> crate::lib_type::LibType {
  match ty {
    crate::lib_type::LibType::Reference { name, arguments } => {
      let defaulted = type_parameters
        .iter()
        .find(|parameter| &parameter.name == name)
        .and_then(|parameter| parameter.default.as_ref());
      match defaulted {
        std::option::Option::Some(default) if arguments.is_empty() => default.clone(),
        _ => crate::lib_type::LibType::Reference {
          name: name.clone(),
          arguments: arguments
            .iter()
            .map(|argument| substitute_defaults(argument, type_parameters))
            .collect(),
        },
      }
    }
    crate::lib_type::LibType::Union(members) => crate::lib_type::LibType::Union(
      members
        .iter()
        .map(|member| substitute_defaults(member, type_parameters))
        .collect(),
    ),
    crate::lib_type::LibType::Array(element) => crate::lib_type::LibType::Array(
      std::boxed::Box::new(substitute_defaults(element, type_parameters)),
    ),
    other => other.clone(),
  }
}

#[cfg(test)]
mod tests {
  fn signature(source: &str) -> crate::signature::Signature {
    match crate::parse_declarations::parse_declarations(&std::format!(
      "declare function f{source};"
    )) {
      std::result::Result::Ok(declarations) => declarations.functions["f"].overloads[0].clone(),
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }

  #[test]
  fn a_default_replaces_its_parameter_through_unions_arrays_and_arguments_only() {
    // Test: with `<E = Element, K>`: `E | null` is `Element | null`, `E[]` is `Element[]`, `P<E>` is
    // `P<Element>`; `K` (no default) stays `K`; `E<X>` (an argument on the name) is not the parameter and stays,
    // its argument visited; a function type is not entered.
    // Justification: `closest` and `querySelector` are only agreed through their defaults; a default put where the
    // parameter is not, or a parameter with no default replaced by anything, would agree a member falsely.
    let found =
      signature("<E = Element, K>(a: E | null, b: E[], c: P<E>, d: K, e: E<E>, g: () => E): void");
    let types: std::vec::Vec<std::string::String> = found
      .parameters
      .iter()
      .map(|parameter| {
        crate::render_type::render_type(&super::substitute_defaults(
          &parameter.ty,
          &found.type_parameters,
        ))
      })
      .collect();
    std::assert_eq!(
      types,
      [
        "Element | null",
        "Element[]",
        "P<Element>",
        "K",
        "E<Element>",
        "() => E"
      ]
    );
  }
}
