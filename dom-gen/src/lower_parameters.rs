//! `lower_parameters`: a signature's parameters, the rest parameter last.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The parameter's name, or `Unrepresented` for a destructuring pattern.
fn binding_name(
  pattern: &oxc::ast::ast::BindingPattern<'_>,
  line: u32,
) -> std::result::Result<std::string::String, crate::dom_gen_error::DomGenError> {
  match pattern {
    oxc::ast::ast::BindingPattern::BindingIdentifier(identifier) => {
      std::result::Result::Ok(std::string::String::from(identifier.name.as_str()))
    }
    _ => std::result::Result::Err(crate::dom_gen_error::DomGenError::Unrepresented {
      line,
      construct: "a destructured parameter",
    }),
  }
}

/// The parameters in order, each with its type; a rest parameter comes last with `rest` set.
pub fn lower_parameters(
  parameters: &oxc::ast::ast::FormalParameters<'_>,
  source: &crate::source_text::SourceText<'_>,
) -> std::result::Result<
  std::vec::Vec<crate::parameter::Parameter>,
  crate::dom_gen_error::DomGenError,
> {
  let mut lowered = std::vec::Vec::new();
  for item in parameters.items.iter() {
    let line = source.line(item.span);
    if item.initializer.is_some() {
      return std::result::Result::Err(crate::dom_gen_error::DomGenError::Unrepresented {
        line,
        construct: "a parameter with a default value",
      });
    }
    lowered.push(crate::parameter::Parameter {
      name: binding_name(&item.pattern, line)?,
      ty: crate::lower_annotation::lower_annotation(
        item.type_annotation.as_deref(),
        line,
        "a parameter with no type",
        source,
      )?,
      optional: item.optional,
      rest: false,
    });
  }
  if let std::option::Option::Some(rest) = parameters.rest.as_deref() {
    let line = source.line(rest.span);
    lowered.push(crate::parameter::Parameter {
      name: binding_name(&rest.rest.argument, line)?,
      ty: crate::lower_annotation::lower_annotation(
        rest.type_annotation.as_deref(),
        line,
        "a rest parameter with no type",
        source,
      )?,
      optional: false,
      rest: true,
    });
  }
  std::result::Result::Ok(lowered)
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_default_a_pattern_and_a_missing_type_are_refused_at_their_line() {
    // Test: a parameter with a default, a destructured parameter, a parameter with no type, and a rest parameter that
    // is destructured or has no type are each `Unrepresented` at line 2.
    // Justification: each would be a parameter whose type or name the model would have to invent.
    for (source, construct) in [
      (
        "declare function f(a: A = 1): void;",
        "a parameter with a default value",
      ),
      (
        "declare function f({ a }: A): void;",
        "a destructured parameter",
      ),
      ("declare function f(a): void;", "a parameter with no type"),
      (
        "declare function f(...[a]: A[]): void;",
        "a destructured parameter",
      ),
      (
        "declare function f(...a): void;",
        "a rest parameter with no type",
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
