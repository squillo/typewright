//! `model_es_lib`: the vendored ES2022 library's files, parsed by oxc and modelled declaration by declaration.
//!
//! Each file must parse with no error and hold no directive, as `parse_declarations` asks of lib.dom.d.ts. Each
//! top-level statement is then lowered alone (`lower_statements`, no leading block: the ES files open with no block
//! of dictionaries), and what it declares is folded into one model, as TypeScript merges the files: an interface's
//! re-openings into it (`merge_interface`), a function's overloads into its list. A name the model cannot hold whole
//! is left out, with why (`EsLib::unrepresented`): a statement it cannot lower (its names, by `statement_names`), a
//! re-opening `merge_interface` refuses, and a value, type alias or namespace declared again (each kind holds one
//! declaration per name). A statement it cannot lower that declares no name is refused, as are a syntax error and a
//! directive. Every interface left is classified again once all are in, as `lower_statements` does.
//!
//! An interface statement that does not lower whole keeps each member that lowers (`lower_kept_interface`, the owner's
//! ruling "Keep what lowers (Recommended)"), and the reason of each member left out is recorded under its name
//! (`EsLib::dropped`): `PromiseConstructor`'s construct signature is held though its `all` is not. Its header must still
//! lower, and a name left out in the end keeps no dropped members.//!
//! Revision History
//! - 2026-12-24T21:16:29Z @AI(typewright-v1 0.2.0 Phase D step (b), on the owner's ruling "Hand-typed, lib-checked (Recommended)"): NEW.
//! - 2026-12-24T22:44:09Z @AI(typewright-v1 0.2.0 Phase D step (b), lane take-in): a test appended last: a function with an overload the model cannot hold is left out of `functions` whole.
//! - 2026-12-28T15:54:43Z @AI(typewright-v1 0.2.0 overlay promise, on the owner's ruling "Keep what lowers (Recommended)"): an interface that does not lower whole keeps what lowers, and each dropped member's reason is recorded in `EsLib::dropped`; a test appended last.

fn fold(es: &mut crate::es_lib::EsLib, one: crate::declarations::Declarations, file: &str) {
  let again = |name: &str| {
    std::format!("{file}: `{name}` is declared again where the model holds one declaration")
  };
  for (name, interface) in one.interfaces {
    match es.declarations.interfaces.get_mut(&name) {
      std::option::Option::Some(existing) => {
        if let std::result::Result::Err(error) =
          crate::merge_interface::merge_interface(existing, interface)
        {
          es.unrepresented
            .entry(name)
            .or_insert_with(|| std::format!("{file}: {error}"));
        }
      }
      std::option::Option::None => {
        es.declarations.interfaces.insert(name, interface);
      }
    }
  }
  for (name, function) in one.functions {
    match es.declarations.functions.get_mut(&name) {
      std::option::Option::Some(existing) => {
        existing.overloads.extend(function.overloads);
        existing.lines.extend(function.lines);
      }
      std::option::Option::None => {
        es.declarations.functions.insert(name, function);
      }
    }
  }
  let declarations = &es.declarations;
  let mut again_named: std::vec::Vec<std::string::String> = one
    .constructors
    .keys()
    .chain(one.typeof_aliases.keys())
    .chain(one.globals.keys())
    .filter(|name| {
      declarations.constructors.contains_key(*name)
        || declarations.typeof_aliases.contains_key(*name)
        || declarations.globals.contains_key(*name)
    })
    .cloned()
    .collect();
  again_named.extend(
    one
      .type_aliases
      .keys()
      .filter(|name| declarations.type_aliases.contains_key(*name))
      .cloned(),
  );
  again_named.extend(
    one
      .namespaces
      .keys()
      .filter(|name| declarations.namespaces.contains_key(*name))
      .cloned(),
  );
  for name in again_named {
    let reason = again(&name);
    es.unrepresented.entry(name).or_insert(reason);
  }
  for (name, constructor) in one.constructors {
    es.declarations
      .constructors
      .entry(name)
      .or_insert(constructor);
  }
  for (name, alias) in one.typeof_aliases {
    es.declarations.typeof_aliases.entry(name).or_insert(alias);
  }
  for (name, global) in one.globals {
    es.declarations.globals.entry(name).or_insert(global);
  }
  for (name, alias) in one.type_aliases {
    es.declarations.type_aliases.entry(name).or_insert(alias);
  }
  for (name, namespace) in one.namespaces {
    es.declarations.namespaces.entry(name).or_insert(namespace);
  }
}

/// The model of `files` (each a file's name and its text), in order.
pub fn model_es_lib(
  files: &[(std::string::String, std::string::String)],
) -> std::result::Result<crate::es_lib::EsLib, crate::dom_gen_error::DomGenError> {
  let mut es = crate::es_lib::EsLib::default();
  for (file, text) in files {
    let allocator = oxc::allocator::Allocator::default();
    let parsed = oxc::parser::Parser::new(&allocator, text, oxc::span::SourceType::d_ts()).parse();
    if parsed.diagnostics.has_errors() {
      return std::result::Result::Err(crate::dom_gen_error::DomGenError::Parse {
        diagnostics: (&parsed.diagnostics)
          .into_iter()
          .map(|diagnostic| std::format!("{file}: {diagnostic:?}"))
          .collect::<std::vec::Vec<_>>()
          .join("\n"),
      });
    }
    let source = crate::source_text::SourceText::new(text);
    if let std::option::Option::Some(directive) = parsed.program.directives.first() {
      return std::result::Result::Err(crate::dom_gen_error::DomGenError::Unrepresented {
        line: source.line(directive.span),
        construct: "a directive",
      });
    }
    for statement in &parsed.program.body {
      match crate::lower_statements::lower_statements(
        std::slice::from_ref(statement),
        &source,
        false,
      ) {
        std::result::Result::Ok(one) => fold(&mut es, one, file),
        std::result::Result::Err(
          error @ crate::dom_gen_error::DomGenError::Unrepresented { .. },
        ) => {
          let kept = match statement {
            oxc::ast::ast::Statement::TSInterfaceDeclaration(declaration) => {
              crate::lower_kept_interface::lower_kept_interface(declaration, &source).ok()
            }
            _ => std::option::Option::None,
          };
          match kept {
            std::option::Option::Some((interface, dropped)) => {
              es.dropped
                .entry(interface.name.clone())
                .or_default()
                .extend(
                  dropped
                    .into_iter()
                    .map(|reason| std::format!("{file}: {reason}")),
                );
              let mut one = crate::declarations::Declarations::default();
              one.interfaces.insert(interface.name.clone(), interface);
              fold(&mut es, one, file);
            }
            std::option::Option::None => {
              let names = crate::statement_names::statement_names(statement);
              if names.is_empty() {
                return std::result::Result::Err(error);
              }
              for name in names {
                es.unrepresented
                  .entry(name)
                  .or_insert_with(|| std::format!("{file}: {error}"));
              }
            }
          }
        }
        std::result::Result::Err(error) => return std::result::Result::Err(error),
      }
    }
  }
  es.dropped
    .retain(|name, _| !es.unrepresented.contains_key(name));
  let declarations = &mut es.declarations;
  for name in es.unrepresented.keys() {
    declarations.interfaces.remove(name);
    declarations.constructors.remove(name);
    declarations.typeof_aliases.remove(name);
    declarations.globals.remove(name);
    declarations.functions.remove(name);
    declarations.namespaces.remove(name);
    declarations.type_aliases.remove(name);
  }
  for interface in declarations.interfaces.values_mut() {
    interface.class =
      crate::classify_interface::classify_interface(&interface.name, &interface.members, false);
  }
  std::result::Result::Ok(es)
}

#[cfg(test)]
mod tests {
  fn modelled(
    files: &[(&str, &str)],
  ) -> std::result::Result<crate::es_lib::EsLib, crate::dom_gen_error::DomGenError> {
    let owned: std::vec::Vec<(std::string::String, std::string::String)> = files
      .iter()
      .map(|(name, text)| {
        (
          std::string::String::from(*name),
          std::string::String::from(*text),
        )
      })
      .collect();
    super::model_es_lib(&owned)
  }

  #[test]
  fn the_files_fold_into_one_model_and_what_it_cannot_hold_is_left_out_with_why() {
    // Test: over two files, `E` declared in each folds into one interface with both members (classified again: a
    // callback alone in the first file, it is no callback once the second adds a property), `f`'s overloads join, `E`'s global and `O`'s alias are held; `K`
    // (a `symbol` type, in the second file's line 2), `R` (re-opened with another type parameter), `v` (declared
    // again), `T` (aliased again) and `N` (a namespace again) are left out of every map, each with its file and
    // reason, and `W`, declared as an interface and then as an unrepresented alias, is left out as an interface too.
    // Justification: the agreement check reads facts from this model; a re-opening dropped, an overload lost, or a
    // name kept with one of its declarations missing would check a hand marker against part of what TypeScript sees.
    let es = match modelled(&[
      (
        "a.d.ts",
        "interface E { (a: string): void; }\ndeclare function f(a: string): void;\ninterface R<T> { r: T; }\ndeclare var v: string;\ntype T = string;\ndeclare namespace N {}\ninterface W { w: string; }\ndeclare var e: E;\ntype O = string;\n",
      ),
      (
        "b.d.ts",
        "interface E { x: number; }\ntype K = symbol;\ndeclare function f(a: number): void;\ninterface R<U> { s: U; }\ndeclare var v: string;\ntype T = number;\ndeclare namespace N {}\ntype W = symbol;\n",
      ),
    ]) {
      std::result::Result::Ok(es) => es,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let e = &es.declarations.interfaces["E"];
    std::assert_eq!(e.members.len(), 2);
    std::assert_eq!(e.lines, [1, 1]);
    std::assert_eq!(e.class, crate::interface_class::InterfaceClass::Other);
    std::assert_eq!(es.declarations.functions["f"].overloads.len(), 2);
    std::assert_eq!(es.declarations.functions["f"].lines, [2, 3]);
    std::assert!(es.declarations.globals.contains_key("e"));
    std::assert!(es.declarations.type_aliases.contains_key("O"));
    std::assert_eq!(
      es.unrepresented,
      std::collections::BTreeMap::from([
        (
          std::string::String::from("K"),
          std::string::String::from(
            "b.d.ts: line 2: the model does not represent the `symbol` type"
          )
        ),
        (
          std::string::String::from("N"),
          std::string::String::from(
            "b.d.ts: `N` is declared again where the model holds one declaration"
          )
        ),
        (
          std::string::String::from("R"),
          std::string::String::from(
            "b.d.ts: line 4: `R` is re-opened with different type parameters"
          )
        ),
        (
          std::string::String::from("T"),
          std::string::String::from(
            "b.d.ts: `T` is declared again where the model holds one declaration"
          )
        ),
        (
          std::string::String::from("W"),
          std::string::String::from(
            "b.d.ts: line 8: the model does not represent the `symbol` type"
          )
        ),
        (
          std::string::String::from("v"),
          std::string::String::from(
            "b.d.ts: `v` is declared again where the model holds one declaration"
          )
        ),
      ])
    );
    for name in es.unrepresented.keys() {
      let declarations = &es.declarations;
      std::assert!(
        !declarations.interfaces.contains_key(name)
          && !declarations.constructors.contains_key(name)
          && !declarations.typeof_aliases.contains_key(name)
          && !declarations.globals.contains_key(name)
          && !declarations.functions.contains_key(name)
          && !declarations.namespaces.contains_key(name)
          && !declarations.type_aliases.contains_key(name),
        "{name}"
      );
    }
  }

  #[test]
  fn a_syntax_error_a_directive_and_a_nameless_unrepresented_statement_are_refused() {
    // Test: a file with a syntax error is `Parse` naming the file; one opening with `"use strict";` is `Unrepresented`
    // at line 1; and a `declare class` (which the model does not represent and which `statement_names` names nothing
    // for) is `Unrepresented` at its line.
    // Justification: a file that does not parse has no tree, and a statement that declares no name it can read cannot
    // be left out by name, so modelling past it would drop something without a record of it.
    match modelled(&[("a.d.ts", "interface {")]) {
      std::result::Result::Err(crate::dom_gen_error::DomGenError::Parse { diagnostics }) => {
        std::assert!(diagnostics.starts_with("a.d.ts: "), "{diagnostics}");
      }
      other => std::panic!("expected Parse, got {other:?}"),
    }
    std::assert_eq!(
      modelled(&[("a.d.ts", "\"use strict\";\ninterface A {}\n")]),
      std::result::Result::Err(crate::dom_gen_error::DomGenError::Unrepresented {
        line: 1,
        construct: "a directive",
      })
    );
    std::assert!(std::matches!(
      modelled(&[
        ("a.d.ts", "interface A {}\n"),
        ("b.d.ts", "interface B {}\ndeclare class C {}\n")
      ]),
      std::result::Result::Err(crate::dom_gen_error::DomGenError::Unrepresented { line: 2, .. })
    ));
  }

  #[test]
  fn a_function_with_an_unrepresented_overload_is_left_out_whole() {
    // Test: `f` declared with a string in one file and with a `symbol` in the next is left out of `functions`, with the
    // second file's line and reason; `g`, declared once, is held.
    // Justification: a hand marker checked against `f` would be checked against one overload of the two TypeScript
    // sees, so a function with an overload the model cannot hold is left out whole, as an interface or a global is.
    let es = match modelled(&[
      (
        "a.d.ts",
        "declare function f(a: string): void;\ndeclare function g(a: string): void;\n",
      ),
      ("b.d.ts", "declare function f(a: symbol): void;\n"),
    ]) {
      std::result::Result::Ok(es) => es,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    std::assert_eq!(
      es.declarations
        .functions
        .keys()
        .collect::<std::vec::Vec<_>>(),
      [&std::string::String::from("g")]
    );
    std::assert_eq!(
      es.unrepresented,
      std::collections::BTreeMap::from([(
        std::string::String::from("f"),
        std::string::String::from("b.d.ts: line 1: the model does not represent the `symbol` type")
      )])
    );
  }

  #[test]
  fn an_interface_keeps_what_lowers_and_records_each_member_it_drops() {
    // Test: `P` keeps its construct signature (first file) and `size` (second file) and drops `all`, whose type
    // parameter is constrained by a `readonly` type operator, recording the second file, the line and the reason; `D`,
    // kept without its one member in the first file and then aliased to a `symbol` type, is left out and keeps no
    // dropped members.
    // Justification: the agreement check reads `PromiseConstructor`'s construct signature from this model, which the
    // lib re-opens with members the model cannot represent; holding none of it would check nothing, and a dropped
    // member that was not recorded, or recorded for a name the model left out, would misstate what the model holds.
    let es = match modelled(&[
      (
        "a.d.ts",
        "interface P { new (a: string): P; }\ninterface D { all<U extends readonly unknown[]>(values: U): U; }\n",
      ),
      (
        "b.d.ts",
        "interface P { all<U extends readonly unknown[]>(values: U): U; size: number; }\ntype D = symbol;\n",
      ),
    ]) {
      std::result::Result::Ok(es) => es,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let p = &es.declarations.interfaces["P"];
    std::assert_eq!(p.members.len(), 2);
    std::assert!(std::matches!(
      p.members[0].kind,
      crate::member_kind::MemberKind::Constructor { .. }
    ));
    std::assert_eq!(
      es.dropped,
      std::collections::BTreeMap::from([(
        std::string::String::from("P"),
        std::vec![std::string::String::from(
          "b.d.ts: line 1: the model does not represent a `readonly` type operator"
        )]
      )])
    );
    std::assert!(!es.declarations.interfaces.contains_key("D"));
    std::assert_eq!(
      es.unrepresented.get("D").map(std::string::String::as_str),
      std::option::Option::Some("b.d.ts: line 2: the model does not represent the `symbol` type")
    );
  }
}
