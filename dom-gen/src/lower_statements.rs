//! `lower_statements`: a list of statements (a file's, or a namespace body's) as `Declarations`.
//!
//! Interfaces are folded by name as they come (`merge_interface`) and classified once all are in
//! (`classify_interface`). The LEADING BLOCK is the run of interface declarations that opens a file, before any other
//! statement; only a file's top level has one.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The declarations `statements` make; `top_level` is whether they are a file's own (so may have a leading block).
pub fn lower_statements(
  statements: &[oxc::ast::ast::Statement<'_>],
  source: &crate::source_text::SourceText<'_>,
  top_level: bool,
) -> std::result::Result<crate::declarations::Declarations, crate::dom_gen_error::DomGenError> {
  let mut declarations = crate::declarations::Declarations::default();
  let mut leading = top_level;
  let mut in_block = std::collections::BTreeSet::new();
  for statement in statements {
    let line = source.line(oxc::span::GetSpan::span(statement));
    match statement {
      oxc::ast::ast::Statement::TSInterfaceDeclaration(declaration) => {
        let interface = crate::lower_interface::lower_interface(declaration, source)?;
        match declarations.interfaces.get_mut(&interface.name) {
          std::option::Option::Some(existing) => {
            crate::merge_interface::merge_interface(existing, interface)?
          }
          std::option::Option::None => {
            if leading {
              in_block.insert(interface.name.clone());
            }
            declarations
              .interfaces
              .insert(interface.name.clone(), interface);
          }
        }
        continue;
      }
      oxc::ast::ast::Statement::VariableDeclaration(declaration) => {
        crate::lower_variable::lower_variable(declaration, source, &mut declarations)?
      }
      oxc::ast::ast::Statement::FunctionDeclaration(function) => {
        let (name, signature, line) = crate::lower_function::lower_function(function, source)?;
        let entry = declarations
          .functions
          .entry(name.clone())
          .or_insert_with(|| crate::function::Function {
            name,
            overloads: std::vec::Vec::new(),
            lines: std::vec::Vec::new(),
          });
        entry.overloads.push(signature);
        entry.lines.push(line);
      }
      oxc::ast::ast::Statement::TSTypeAliasDeclaration(alias) => {
        let alias = crate::lower_type_alias::lower_type_alias(alias, source)?;
        if declarations.type_aliases.contains_key(&alias.name) {
          return std::result::Result::Err(crate::dom_gen_error::DomGenError::Duplicate {
            line,
            name: alias.name,
            kind: "a type alias",
          });
        }
        declarations.type_aliases.insert(alias.name.clone(), alias);
      }
      oxc::ast::ast::Statement::TSNamespaceDeclaration(namespace) => {
        let namespace = crate::lower_namespace::lower_namespace(namespace, source)?;
        if declarations.namespaces.contains_key(&namespace.name) {
          return std::result::Result::Err(crate::dom_gen_error::DomGenError::Duplicate {
            line,
            name: namespace.name,
            kind: "a namespace",
          });
        }
        declarations
          .namespaces
          .insert(namespace.name.clone(), namespace);
      }
      _ => {
        return std::result::Result::Err(crate::dom_gen_error::DomGenError::Unrepresented {
          line,
          construct: "a statement that is not an interface, variable, function, type alias or namespace declaration",
        });
      }
    }
    leading = false;
  }
  for interface in declarations.interfaces.values_mut() {
    interface.class = crate::classify_interface::classify_interface(
      &interface.name,
      &interface.members,
      in_block.contains(&interface.name),
    );
  }
  std::result::Result::Ok(declarations)
}

#[cfg(test)]
mod tests {
  #[test]
  fn overloads_group_by_name_in_order_and_a_second_alias_or_namespace_is_refused() {
    // Test: three `declare function` lines for two names group into two functions, `f` with its two overloads at
    // lines 1 and 3; a type alias or a namespace declared twice is `Duplicate` at its second line; a class
    // declaration is `Unrepresented`.
    // Justification: the plan counts 41 names from 48 lines, so the grouping is a measured fact; a repeated alias
    // or namespace overwritten in silence would lose a declaration.
    match crate::parse_declarations::parse_declarations(
      "declare function f(a: string): void;\ndeclare function g(): number;\ndeclare function f(a: number): void;\n",
    ) {
      std::result::Result::Ok(declarations) => {
        std::assert_eq!(declarations.functions.len(), 2);
        std::assert_eq!(declarations.functions["f"].lines, [1, 3]);
        std::assert_eq!(declarations.functions["f"].overloads.len(), 2);
        std::assert_eq!(declarations.functions["g"].lines, [2]);
      }
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
    for (source, kind) in [
      ("type A = string;\ntype A = number;\n", "a type alias"),
      (
        "declare namespace N {}\ndeclare namespace N {}\n",
        "a namespace",
      ),
    ] {
      std::assert_eq!(
        crate::parse_declarations::parse_declarations(source),
        std::result::Result::Err(crate::dom_gen_error::DomGenError::Duplicate {
          line: 2,
          name: std::string::String::from(if kind == "a namespace" { "N" } else { "A" }),
          kind,
        })
      );
    }
    std::assert!(std::matches!(
      crate::parse_declarations::parse_declarations("type A = string;\ndeclare class C {}\n"),
      std::result::Result::Err(crate::dom_gen_error::DomGenError::Unrepresented { line: 2, .. })
    ));
  }
}
