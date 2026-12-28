//! `statement_names`: the names a top-level statement declares.
//!
//! `model_es_lib` reads them from a statement the model cannot lower, so it can leave out every name that statement
//! declares; a statement that declares none gives none, and the ES lib's model refuses it.
//!
//! Revision History
//! - 2026-12-24T21:15:34Z @AI(typewright-v1 0.2.0 Phase D step (b), on the owner's ruling "Hand-typed, lib-checked (Recommended)"): NEW.

/// The names `statement` declares, in order: an interface's, a type alias's, a function's, a namespace's, or each
/// identifier a variable declaration binds; nothing for any other statement.
pub fn statement_names(
  statement: &oxc::ast::ast::Statement<'_>,
) -> std::vec::Vec<std::string::String> {
  match statement {
    oxc::ast::ast::Statement::TSInterfaceDeclaration(declaration) => {
      std::vec![std::string::String::from(declaration.id.name.as_str())]
    }
    oxc::ast::ast::Statement::TSTypeAliasDeclaration(alias) => {
      std::vec![std::string::String::from(alias.id.name.as_str())]
    }
    oxc::ast::ast::Statement::FunctionDeclaration(function) => function
      .id
      .iter()
      .map(|id| std::string::String::from(id.name.as_str()))
      .collect(),
    oxc::ast::ast::Statement::TSNamespaceDeclaration(namespace) => {
      std::vec![std::string::String::from(namespace.id.name.as_str())]
    }
    oxc::ast::ast::Statement::VariableDeclaration(declaration) => declaration
      .declarations
      .iter()
      .filter_map(|declarator| match &declarator.id {
        oxc::ast::ast::BindingPattern::BindingIdentifier(identifier) => {
          std::option::Option::Some(std::string::String::from(identifier.name.as_str()))
        }
        _ => std::option::Option::None,
      })
      .collect(),
    _ => std::vec::Vec::new(),
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_declaring_statement_gives_its_names_and_any_other_gives_none() {
    // Test: an interface, a type alias, a function, a namespace and a variable declaration of two names give their
    // names in order; a destructured variable gives none for its pattern, and an expression statement gives none.
    // Justification: a name left out here would stay in the ES lib's model with a declaration missing from it, and
    // a hand marker could then be checked against part of what TypeScript sees.
    let source = "interface I { a: S; }\ntype T = string;\ndeclare function f(): void;\ndeclare namespace N {}\ndeclare var a: A, b: B;\ndeclare var { c }: C;\nf();\n";
    let allocator = oxc::allocator::Allocator::default();
    let parsed =
      oxc::parser::Parser::new(&allocator, source, oxc::span::SourceType::d_ts()).parse();
    let names: std::vec::Vec<std::vec::Vec<std::string::String>> = parsed
      .program
      .body
      .iter()
      .map(super::statement_names)
      .collect();
    let owned = |names: &[&str]| -> std::vec::Vec<std::string::String> {
      names
        .iter()
        .map(|name| std::string::String::from(*name))
        .collect()
    };
    std::assert_eq!(
      names,
      [
        owned(&["I"]),
        owned(&["T"]),
        owned(&["f"]),
        owned(&["N"]),
        owned(&["a", "b"]),
        owned(&[]),
        owned(&[]),
      ]
    );
  }
}
