//! `merge_interface`: folds a re-opening of an interface into its first declaration, as TypeScript merges them.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Appends `reopening`'s heritage (without repeats), members and line to `existing`. Refused when the two write
/// different type parameters, which TypeScript itself rejects.
pub fn merge_interface(
  existing: &mut crate::interface::Interface,
  reopening: crate::interface::Interface,
) -> std::result::Result<(), crate::dom_gen_error::DomGenError> {
  if existing.type_parameters != reopening.type_parameters {
    return std::result::Result::Err(crate::dom_gen_error::DomGenError::Merge {
      line: reopening.lines.first().copied().unwrap_or(0),
      name: reopening.name,
      reason: "different type parameters",
    });
  }
  for heritage in reopening.extends {
    if !existing.extends.contains(&heritage) {
      existing.extends.push(heritage);
    }
  }
  existing.members.extend(reopening.members);
  existing.lines.extend(reopening.lines);
  std::result::Result::Ok(())
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_reopening_adds_its_members_lines_and_new_heritage_once() {
    // Test: `A extends B` with `x`, re-opened as `A extends B, C` with `y`, is one interface extending B then C,
    // with members x then y and both lines.
    // Justification: the iterable sections re-open `NodeList` and others; a dropped re-opening loses members, and a
    // repeated heritage would make the ancestor walk see one parent twice.
    let source = "interface A extends B { x: string; }\ninterface A extends B, C { y: number; }\n";
    match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(declarations) => {
        let a = &declarations.interfaces["A"];
        std::assert_eq!(a.lines, [1, 2]);
        std::assert_eq!(
          a.extends,
          [
            crate::heritage::Heritage {
              name: std::string::String::from("B"),
              arguments: std::vec::Vec::new(),
            },
            crate::heritage::Heritage {
              name: std::string::String::from("C"),
              arguments: std::vec::Vec::new(),
            },
          ]
        );
        std::assert_eq!(
          a.members
            .iter()
            .map(|member| member.line)
            .collect::<std::vec::Vec<_>>(),
          [1, 2]
        );
      }
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }

  #[test]
  fn a_reopening_with_other_type_parameters_is_refused_at_its_line() {
    // Test: `A<T>` re-opened as `A<U>` is `Merge` at line 2 naming A.
    // Justification: folding two different parameter lists would give members whose type variables name nothing.
    std::assert_eq!(
      crate::parse_declarations::parse_declarations(
        "interface A<T> { x: T; }\ninterface A<U> { y: U; }\n"
      ),
      std::result::Result::Err(crate::dom_gen_error::DomGenError::Merge {
        line: 2,
        name: std::string::String::from("A"),
        reason: "different type parameters",
      })
    );
  }
}
