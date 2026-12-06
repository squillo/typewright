//! The items of an ES module printed: `import`, `export const`, `export let`, and the house IIFE.
//!
//! Part of THE ONE PRINTER (`printer`'s `//!` lists the parts). One item per line, in order, no
//! wrapper, each ending in `;`, so no item relies on ASI. A named import is `import { a, b as c }
//! from 'specifier';` with one space inside the braces and the one list separator between entries
//! (`import {} from 'specifier';` when the list is empty); a side-effect import is `import
//! 'specifier';`. The specifier goes through the one string encoder, so it carries the same hazard
//! guards as every other string (`</script`, `<!--`, U+2028, U+2029). An export is the statement
//! printer's declaration behind `export `. An empty module prints `export {};`, the idiom that keeps a
//! file a module, so a module's text is never empty.
//!
//! A type import (`import type { … } from 'specifier';`) prints in the TypeScript projection only. When the
//! JavaScript projection erases it and no other import or export is left, the JavaScript ends with `export {};`,
//! which is what TypeScript's emit and oxc's strip write, so the file stays a module. An exported interface
//! (`interface_printer`) and an exported type alias (`export type Name = T;`) are erased the same way.
//!
//! Revision History
//! - 2026-10-23T18:41:00Z @AI(typewright-v1 P1): NEW leaf: `print_items` and its private helpers.
//! - 2026-11-01T18:28:33Z @AI(typewright-v1 P11 step A1, step 10): its 2 `space, token, space` site(s) call `ScriptWriter::spaced`; no printed byte changes.
//! - 2026-11-15T02:05:00Z @AI(typewright-v1 TW-11 S1, L11): the `ModuleItem::Comment` arm, printed by `comment_printer`.
//! - 2026-11-15T03:40:00Z @AI(typewright-v1 TW-11 S1, L1): the `ModuleItem::ExportFunction` arm: `export ` then the declaration.
//! - 2026-11-15T06:20:00Z @AI(typewright-v1 TW-11 L9): `export default value;`, `import local from`, `import * as local from`.
//! - 2026-11-18T03:20:00Z @AI(typewright-v1 TW-11 L8): the `ModuleItem::ExportClass` arm: `export ` then the class.
//! - 2026-11-18T13:21:00Z @AI(typewright-v1 TW-11 L9, type imports): `ModuleItem::ImportType` prints `import type { … } from '…';` in TypeScript and is erased from JavaScript; a JavaScript left with no import or export ends with `export {};`. `is_shown` and `is_module_declaration` are exhaustive; two byte-pin tests.
//! - 2026-11-18T19:46:00Z @AI(typewright-v1 TW-11, Trusted Types, on the owner's rulings "Always", "Per-script, closure-held" and "One ambient declaration"): `print_items` takes `with_prelude`; when set, the Trusted Types declaration (TypeScript) and the module-private wrapper print after the imports. The declaration is `declare global` when the printed file is a module by its syntax (an import or an export is shown) and `declare var` when it is not: TypeScript reads such a file as a script, where `declare global` is refused (TS2669).
//! - 2026-11-19T03:57:44Z @AI(typewright-v1, declaration slice, on the owner's rulings "Both" and "Next, after keyed record"): `export interface` (by `interface_printer`) and `export type Name = T;`, in the TypeScript projection only; both are module declarations, so `is_shown` and `is_module_declaration` stay exhaustive.
//! - 2026-11-20T16:21:14Z @AI(typewright-v1 TW-10 E8 stage 2, on the owner's ruling "Generic now, Page in core"): the items print in any vocabulary; a `Run` is an IIFE with no lead, and the module's wrapper still prints as a statement of its own after the imports; no printed byte changes.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-11-28T21:06:10Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): Support consumer-declared globals and constant script URLs.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Writes `items`, one per line (`export {};` when there are none).
pub(crate) fn print_items<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  items: &[crate::domain::ts_module::module_item::ModuleItem<V>],
  projection: crate::domain::ts_module::projection::Projection,
  with_prelude: bool,
  foreign: &[crate::domain::ts_module::decl::ForeignDecl],
) {
  let shown: std::vec::Vec<&crate::domain::ts_module::module_item::ModuleItem<V>> = items
    .iter()
    .filter(|item| is_shown(item, projection))
    .collect();
  let imports = shown
    .iter()
    .take_while(|item| {
      std::matches!(
        item,
        crate::domain::ts_module::module_item::ModuleItem::Import { .. }
          | crate::domain::ts_module::module_item::ModuleItem::ImportType { .. }
      )
    })
    .count();
  // TypeScript reads a file with no import or export as a script, where `declare global` is refused (TS2669),
  // so the declaration takes the module form only when the printed file is a module by its own syntax.
  let in_module = shown.is_empty() || shown.iter().any(|item| is_module_declaration(item));
  for item in &shown[..imports] {
    print_item(writer, item, projection);
    writer.newline();
  }
  crate::domain::ts_module::trusted_types_declaration_printer::print_declarations(
    writer,
    projection,
    in_module,
    foreign,
    with_prelude,
  );
  if with_prelude {
    print_prelude(writer, projection);
  }
  for item in &shown[imports..] {
    print_item(writer, item, projection);
    writer.newline();
  }
  // Keep an empty or erased module a module by its printed syntax.
  let erased = shown.len() < items.len();
  if shown.is_empty() || (erased && !shown.iter().any(|item| is_module_declaration(item))) {
    writer.token(crate::domain::ts_module::token::Token::Export);
    writer.space();
    writer.token(crate::domain::ts_module::token::Token::OpenBrace);
    writer.token(crate::domain::ts_module::token::Token::CloseBrace);
    writer.token(crate::domain::ts_module::token::Token::Semicolon);
    writer.newline();
  }
}

/// The closure-held HTML wrapper, at module scope after the imports and declarations.
fn print_prelude(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  projection: crate::domain::ts_module::projection::Projection,
) {
  crate::domain::ts_module::stmt_printer::print_stmt(
    writer,
    &crate::domain::ts_module::trusted_types_prelude::trusted_types_prelude(),
    projection,
  );
  writer.newline();
}

/// Whether `item` prints in `projection`: a type import is erased from the JavaScript, and every other item
/// prints in both.
fn is_shown<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  item: &crate::domain::ts_module::module_item::ModuleItem<V>,
  projection: crate::domain::ts_module::projection::Projection,
) -> bool {
  match item {
    crate::domain::ts_module::module_item::ModuleItem::ImportType { .. }
    | crate::domain::ts_module::module_item::ModuleItem::ExportInterface(_)
    | crate::domain::ts_module::module_item::ModuleItem::ExportTypeAlias(_) => {
      crate::domain::ts_module::projection::Projection::prints_types(projection)
    }
    crate::domain::ts_module::module_item::ModuleItem::Import { .. }
    | crate::domain::ts_module::module_item::ModuleItem::ExportConst { .. }
    | crate::domain::ts_module::module_item::ModuleItem::ExportLet { .. }
    | crate::domain::ts_module::module_item::ModuleItem::Run(_)
    | crate::domain::ts_module::module_item::ModuleItem::Comment(_)
    | crate::domain::ts_module::module_item::ModuleItem::ExportFunction(_)
    | crate::domain::ts_module::module_item::ModuleItem::ExportDefault(_)
    | crate::domain::ts_module::module_item::ModuleItem::ExportClass(_) => true,
  }
}

/// Whether `item` is an import or an export, which makes a file a module.
fn is_module_declaration<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  item: &crate::domain::ts_module::module_item::ModuleItem<V>,
) -> bool {
  match item {
    crate::domain::ts_module::module_item::ModuleItem::Import { .. }
    | crate::domain::ts_module::module_item::ModuleItem::ImportType { .. }
    | crate::domain::ts_module::module_item::ModuleItem::ExportConst { .. }
    | crate::domain::ts_module::module_item::ModuleItem::ExportLet { .. }
    | crate::domain::ts_module::module_item::ModuleItem::ExportFunction(_)
    | crate::domain::ts_module::module_item::ModuleItem::ExportDefault(_)
    | crate::domain::ts_module::module_item::ModuleItem::ExportClass(_)
    | crate::domain::ts_module::module_item::ModuleItem::ExportInterface(_)
    | crate::domain::ts_module::module_item::ModuleItem::ExportTypeAlias(_) => true,
    crate::domain::ts_module::module_item::ModuleItem::Run(_)
    | crate::domain::ts_module::module_item::ModuleItem::Comment(_) => false,
  }
}

/// Writes one item, without its line break.
fn print_item<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  item: &crate::domain::ts_module::module_item::ModuleItem<V>,
  projection: crate::domain::ts_module::projection::Projection,
) {
  match item {
    crate::domain::ts_module::module_item::ModuleItem::Import { specifier, clause } => {
      print_import(writer, specifier, clause)
    }
    crate::domain::ts_module::module_item::ModuleItem::ExportConst { binding, init } => {
      writer.token(crate::domain::ts_module::token::Token::Export);
      writer.space();
      crate::domain::ts_module::stmt_printer::print_declaration(
        writer,
        crate::domain::ts_module::token::Token::Const,
        binding,
        std::option::Option::Some(init),
        projection,
      );
    }
    crate::domain::ts_module::module_item::ModuleItem::ExportLet { binding, init } => {
      writer.token(crate::domain::ts_module::token::Token::Export);
      writer.space();
      crate::domain::ts_module::stmt_printer::print_declaration(
        writer,
        crate::domain::ts_module::token::Token::Let,
        binding,
        init.as_ref(),
        projection,
      );
    }
    crate::domain::ts_module::module_item::ModuleItem::Run(body) => {
      crate::domain::ts_module::iife_printer::print_iife(
        writer,
        std::option::Option::None,
        body,
        projection,
      )
    }
    crate::domain::ts_module::module_item::ModuleItem::Comment(comment) => {
      crate::domain::ts_module::comment_printer::print_comment(writer, comment)
    }
    crate::domain::ts_module::module_item::ModuleItem::ExportDefault(value) => {
      writer.token(crate::domain::ts_module::token::Token::Export);
      writer.space();
      writer.token(crate::domain::ts_module::token::Token::Default);
      writer.space();
      crate::domain::ts_module::expr_printer::print_expr(writer, value, projection);
      writer.token(crate::domain::ts_module::token::Token::Semicolon);
    }
    crate::domain::ts_module::module_item::ModuleItem::ExportFunction(declared) => {
      writer.token(crate::domain::ts_module::token::Token::Export);
      writer.space();
      crate::domain::ts_module::function_decl_printer::print_function_decl(
        writer, declared, projection,
      );
    }
    crate::domain::ts_module::module_item::ModuleItem::ExportClass(declared) => {
      writer.token(crate::domain::ts_module::token::Token::Export);
      writer.space();
      crate::domain::ts_module::class_printer::print_class(writer, declared, projection);
    }
    crate::domain::ts_module::module_item::ModuleItem::ImportType { specifier, names } => {
      writer.token(crate::domain::ts_module::token::Token::Import);
      writer.space();
      writer.token(crate::domain::ts_module::token::Token::TypeKeyword);
      writer.space();
      print_names(writer, names);
      writer.spaced(crate::domain::ts_module::token::Token::From);
      writer.string_literal(specifier);
      writer.token(crate::domain::ts_module::token::Token::Semicolon);
    }
    crate::domain::ts_module::module_item::ModuleItem::ExportInterface(declared) => {
      writer.token(crate::domain::ts_module::token::Token::Export);
      writer.space();
      crate::domain::ts_module::interface_printer::print_interface(writer, declared);
    }
    crate::domain::ts_module::module_item::ModuleItem::ExportTypeAlias(declared) => {
      writer.token(crate::domain::ts_module::token::Token::Export);
      writer.space();
      writer.token(crate::domain::ts_module::token::Token::TypeKeyword);
      writer.space();
      writer.ident(declared.name().ident());
      writer.spaced(crate::domain::ts_module::token::Token::Assign);
      crate::domain::ts_module::type_printer::print_type(writer, declared.aliased());
      writer.token(crate::domain::ts_module::token::Token::Semicolon);
    }
  }
}

/// Writes `import 'specifier';` or `import { names } from 'specifier';`.
fn print_import(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  specifier: &str,
  clause: &crate::domain::ts_module::import_clause::ImportClause,
) {
  writer.token(crate::domain::ts_module::token::Token::Import);
  writer.space();
  match clause {
    crate::domain::ts_module::import_clause::ImportClause::SideEffect => {}
    crate::domain::ts_module::import_clause::ImportClause::Named(names) => {
      print_names(writer, names);
      writer.spaced(crate::domain::ts_module::token::Token::From);
    }
    crate::domain::ts_module::import_clause::ImportClause::Default(local) => {
      writer.ident(local);
      writer.spaced(crate::domain::ts_module::token::Token::From);
    }
    crate::domain::ts_module::import_clause::ImportClause::Namespace(local) => {
      writer.token(crate::domain::ts_module::token::Token::Star);
      writer.spaced(crate::domain::ts_module::token::Token::As);
      writer.ident(local);
      writer.spaced(crate::domain::ts_module::token::Token::From);
    }
  }
  writer.string_literal(specifier);
  writer.token(crate::domain::ts_module::token::Token::Semicolon);
}

/// Writes `{ a, b as c }` (`{}` when empty): one space inside each brace, entries joined by the one
/// list separator, a name written once when it is imported under its own name.
fn print_names(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  names: &[crate::domain::ts_module::import_name::ImportName],
) {
  writer.token(crate::domain::ts_module::token::Token::OpenBrace);
  if names.is_empty() {
    writer.token(crate::domain::ts_module::token::Token::CloseBrace);
    return;
  }
  writer.space();
  for (index, name) in names.iter().enumerate() {
    if index > 0 {
      writer.fixed(crate::domain::js_literal::list_separator::LIST_SEPARATOR);
    }
    writer.ident(name.imported());
    if name.imported() != name.local() {
      writer.spaced(crate::domain::ts_module::token::Token::As);
      writer.ident(name.local());
    }
  }
  writer.space();
  writer.token(crate::domain::ts_module::token::Token::CloseBrace);
}

#[cfg(test)]
mod tests {
  /// A string carrying every D5 hazard class: the house quote, a backslash, `</script`, `<!--`,
  /// U+2028, U+2029 and a newline.
  const HAZARD: &str = "it's \\ </script> <!-- \u{2028}\u{2029}\n";

  /// `HAZARD` as the one encoder prints it in the house (single) quote.
  const ENCODED: &str = "'it\\'s \\\\ \\u003c/script> \\u003c!-- \\u2028\\u2029\\n'";

  /// A checked name.
  fn ident(text: &str) -> crate::domain::js_literal::js_ident::JsIdent {
    match crate::domain::js_literal::js_ident::JsIdent::new(text) {
      std::result::Result::Ok(ident) => ident,
      std::result::Result::Err(refusal) => std::panic!("fixture name {text:?}: {refusal}"),
    }
  }

  /// `import { names } from 'specifier'` where each name is `(imported, local)`.
  fn named(
    specifier: &str,
    names: &[(&str, &str)],
  ) -> crate::domain::ts_module::module_item::ModuleItem {
    crate::domain::ts_module::module_item::ModuleItem::Import {
      specifier: std::string::String::from(specifier),
      clause: crate::domain::ts_module::import_clause::ImportClause::Named(
        names
          .iter()
          .map(|(imported, local)| {
            crate::domain::ts_module::import_name::ImportName::new(ident(imported), ident(local))
          })
          .collect(),
      ),
    }
  }

  /// `items` printed as a module in `projection`.
  fn printed(
    items: std::vec::Vec<crate::domain::ts_module::module_item::ModuleItem>,
    projection: crate::domain::ts_module::projection::Projection,
  ) -> std::string::String {
    let module = crate::domain::ts_module::module::TsModule::module(
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      items,
    );
    crate::domain::ts_module::printer::print_module(&module, projection)
  }

  /// `items` printed in both projections, which must agree (nothing here is erasable).
  fn same_in_both(
    items: std::vec::Vec<crate::domain::ts_module::module_item::ModuleItem>,
  ) -> std::string::String {
    let ts = printed(
      items.clone(),
      crate::domain::ts_module::projection::Projection::TypeScript,
    );
    let js = printed(
      items,
      crate::domain::ts_module::projection::Projection::JavaScript,
    );
    std::assert_eq!(ts, js, "an unannotated module prints one way");
    js
  }

  #[test]
  fn a_side_effect_import_is_the_specifier_alone() {
    // Test: `import 'stub';` and nothing bound.
    // Justification: the form that loads a module for its effects must not print a brace list, or it
    // would be the (different) empty named import.
    let item = crate::domain::ts_module::module_item::ModuleItem::Import {
      specifier: std::string::String::from("stub"),
      clause: crate::domain::ts_module::import_clause::ImportClause::SideEffect,
    };
    std::assert_eq!(same_in_both(std::vec![item]), "import 'stub';\n");
  }

  #[test]
  fn a_named_import_lists_its_names_and_a_rename_prints_as() {
    // Test: names are comma separated inside one-space braces; a name imported under its own name is
    // written once, and a renamed one prints `imported as local`.
    // Justification: `{ a, b as c }` is the whole grammar of the list; a doubled `a as a` would be a
    // different (if equivalent) program text for one model.
    std::assert_eq!(
      same_in_both(std::vec![named("stub", &[("a", "a"), ("b", "c")])]),
      "import { a, b as c } from 'stub';\n"
    );
  }

  #[test]
  fn an_empty_named_import_is_its_own_program() {
    // Test: an empty list prints `import {} from 'stub';`, not the side-effect form.
    // Justification: the two load the module identically but are different text, and the printer is
    // injective: two models never share one text.
    std::assert_eq!(
      same_in_both(std::vec![named("stub", &[])]),
      "import {} from 'stub';\n"
    );
  }

  #[test]
  fn an_export_is_the_declaration_behind_export() {
    // Test: `export const x = 1;`, `export let y;` and `export let z = 2;`, with the annotation in the
    // TypeScript projection only.
    // Justification: an export reuses the statement printer's declaration, so an export and a local
    // declaration can never spell their initializer differently, and the erasure holds for exports.
    let items = std::vec![
      crate::domain::ts_module::module_item::ModuleItem::ExportConst {
        binding: crate::domain::ts_module::binding::Binding::typed(
          ident("x"),
          crate::domain::ts_module::types::TsType::Number,
        ),
        init: crate::domain::ts_module::expr::Expr::number(1.0),
      },
      crate::domain::ts_module::module_item::ModuleItem::ExportLet {
        binding: crate::domain::ts_module::binding::Binding::untyped(ident("y")),
        init: std::option::Option::None,
      },
      crate::domain::ts_module::module_item::ModuleItem::ExportLet {
        binding: crate::domain::ts_module::binding::Binding::untyped(ident("z")),
        init: std::option::Option::Some(crate::domain::ts_module::expr::Expr::number(2.0)),
      },
    ];
    std::assert_eq!(
      printed(
        items.clone(),
        crate::domain::ts_module::projection::Projection::TypeScript
      ),
      "export const x: number = 1;\nexport let y;\nexport let z = 2;\n"
    );
    std::assert_eq!(
      printed(
        items,
        crate::domain::ts_module::projection::Projection::JavaScript
      ),
      "export const x = 1;\nexport let y;\nexport let z = 2;\n"
    );
  }

  #[test]
  fn a_run_is_the_house_iife_and_items_keep_their_order() {
    // Test: an import, a run and an export print in the order given, the run as the house IIFE.
    // Justification: order is the program: an IIFE that reads an import must follow it textually in the
    // output exactly as the model orders it, and a `return` inside a run is valid because the run is
    // a function body.
    let run = crate::domain::ts_module::module_item::ModuleItem::Run(std::vec![
      crate::domain::ts_module::stmt::Stmt::Return(std::option::Option::None)
    ]);
    let export = crate::domain::ts_module::module_item::ModuleItem::ExportConst {
      binding: crate::domain::ts_module::binding::Binding::untyped(ident("done")),
      init: crate::domain::ts_module::expr::Expr::number(0.0),
    };
    std::assert_eq!(
      same_in_both(std::vec![named("stub", &[("a", "a")]), run, export]),
      "import { a } from 'stub';\n(function () {\n  return;\n})();\nexport const done = 0;\n"
    );
  }

  #[test]
  fn an_empty_module_prints_export_braces() {
    // Test: no items print `export {};`, never the empty string.
    // Justification: an empty module must still be a module (the idiom), and a module's text is never
    // empty, so an artifact's text always ends in a newline.
    std::assert_eq!(same_in_both(std::vec![]), "export {};\n");
  }

  /// `import type { names } from 'specifier'` where each name is `(imported, local)`.
  fn type_import(
    specifier: &str,
    names: &[(&str, &str)],
  ) -> crate::domain::ts_module::module_item::ModuleItem {
    crate::domain::ts_module::module_item::ModuleItem::ImportType {
      specifier: std::string::String::from(specifier),
      names: names
        .iter()
        .map(|(imported, local)| {
          crate::domain::ts_module::import_name::ImportName::new(ident(imported), ident(local))
        })
        .collect(),
    }
  }

  #[test]
  fn a_type_import_prints_in_typescript_and_is_erased_from_javascript() {
    // Test: a type import beside a value import and an export prints `import type { A, B as C } from 'stub';` in
    // TypeScript and nothing in JavaScript; an empty one prints `import type {} from 'stub';`.
    // Justification: a type import loads nothing, so TypeScript's emit drops it whole; the names list is the
    // value import's own, so the two can never spell a name differently.
    let export = crate::domain::ts_module::module_item::ModuleItem::ExportConst {
      binding: crate::domain::ts_module::binding::Binding::untyped(ident("done")),
      init: crate::domain::ts_module::expr::Expr::number(0.0),
    };
    let items = std::vec![
      type_import("stub", &[("A", "A"), ("B", "C")]),
      named("stub", &[("a", "a")]),
      type_import("empty", &[]),
      export,
    ];
    std::assert_eq!(
      printed(
        items.clone(),
        crate::domain::ts_module::projection::Projection::TypeScript
      ),
      "import type { A, B as C } from 'stub';\nimport { a } from 'stub';\nimport type {} from 'empty';\nexport const done = 0;\n"
    );
    std::assert_eq!(
      printed(
        items,
        crate::domain::ts_module::projection::Projection::JavaScript
      ),
      "import { a } from 'stub';\nexport const done = 0;\n"
    );
  }

  #[test]
  fn a_javascript_left_with_no_import_or_export_ends_with_export_braces() {
    // Test: a type import before a run prints the run then `export {};` in JavaScript; a type import alone prints
    // only `export {};`; a type import before a comment prints the comment then `export {};`. Each TypeScript
    // keeps the import and adds nothing.
    // Justification: once the type import is erased nothing else makes the file a module, and TypeScript's emit and
    // oxc's strip both end such a file with `export {};`; the TypeScript is a module through its import.
    let run = crate::domain::ts_module::module_item::ModuleItem::Run(std::vec![
      crate::domain::ts_module::stmt::Stmt::Return(std::option::Option::None)
    ]);
    let comment = crate::domain::ts_module::module_item::ModuleItem::Comment(
      crate::domain::ts_module::comment::Comment::block("note"),
    );
    let cases = [
      (
        std::vec![type_import("stub", &[("A", "A")]), run],
        "import type { A } from 'stub';\n(function () {\n  return;\n})();\n",
        "(function () {\n  return;\n})();\nexport {};\n",
      ),
      (
        std::vec![type_import("stub", &[("A", "A")])],
        "import type { A } from 'stub';\n",
        "export {};\n",
      ),
      (
        std::vec![type_import("stub", &[("A", "A")]), comment],
        "import type { A } from 'stub';\n/* note */\n",
        "/* note */\nexport {};\n",
      ),
    ];
    for (items, typescript, javascript) in cases {
      std::assert_eq!(
        printed(
          items.clone(),
          crate::domain::ts_module::projection::Projection::TypeScript
        ),
        typescript
      );
      std::assert_eq!(
        printed(
          items,
          crate::domain::ts_module::projection::Projection::JavaScript
        ),
        javascript
      );
    }
  }

  #[test]
  fn a_specifier_goes_through_the_one_string_encoder() {
    // Test: a specifier carrying every hazard class prints exactly as any other string literal does.
    // Justification: a specifier is script text in an HTML-embeddable artifact; a second, hand-rolled
    // quote would reopen the `</script` and line-separator hazards the one encoder closed.
    let item = crate::domain::ts_module::module_item::ModuleItem::Import {
      specifier: std::string::String::from(HAZARD),
      clause: crate::domain::ts_module::import_clause::ImportClause::SideEffect,
    };
    std::assert_eq!(
      same_in_both(std::vec![item]),
      std::format!("import {ENCODED};\n")
    );
  }
}
