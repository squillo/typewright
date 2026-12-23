//! `contract_declaration`: the declaration file (`.d.ts`) of a module a consumer's contract describes.
//!
//! A program that imports a module (`Block::dynamic_import`) checks its namespace against the consumer's contract at
//! run time (`Ex<Unknown>::narrow`). TypeScript, checking that program, needs a declaration of the module at the path
//! it imports, or it refuses the import (TS2307). The contract is that declaration, so this prints it from the same
//! `ExportSpec`s the run-time check reads, each type by the one type printer: one ambient constant per export, in the
//! contract's order, each named by a generator temporary, then one `export { … }` that names each under its exported
//! name. An export name is an IdentifierName (`MemberName`), which `as` takes even when it is a reserved word, so
//! `default` is the module's default export and needs no other form:
//!
//! ```text
//! declare const typewright$export0: (a: string) => Promise< unknown>;
//! declare const typewright$export1: () => string;
//! export { typewright$export0 as default, typewright$export1 as version };
//! ```
//!
//! Revision History
//! - 2026-12-12T16:58:10Z @AI(typewright-v1 0.2.0 Phase A, on the owner's ruling "Close all four as 0.2.0 (Recommended)"): NEW. The
//!   declaration the strict TypeScript check of a program that imports a contracted module reads beside it.
//! - 2026-12-14T15:04:03Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): the tests' contracts and exports are declared with `module_contract!` and `module_export!`, the only implementations of the now sealed traits, except `InnerHtml`, whose name `module_export!` refuses at `cargo check`: it implements the trait and its seal by hand, as only a bypass through `__private` could, so the refused-name half of its test is the backstop's; no assertion or expected value changes, and the function is unchanged.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): each export is read by `ExportSpec::member`, which `Namespace`'s spelling shares, so the function never refuses as `Unannotatable`: only a bypassed seal's backstop refuses (a name's identifier refusal, or `Data` for a signature naming a decoded record); the errors say so; the `Document` contract's test pins its declaration in place of the refusal, the `innerHTML` backstop asserts its identifier refusal, and a test of a bypassed signature naming a decoded record, appended last.

/// The `.d.ts` text of the module whose namespace the contract `C` describes, ending with one newline.
///
/// # Errors
///
/// Only the refusal of an export whose seal was bypassed through `__private`, the backstop of that bypass
/// (`ExportSpec::member`, which `Namespace<C>`'s spelling shares, so `narrow` refuses the same contract): the
/// identifier area's refusal of a name that is not a member name, and `Data` for a signature that names a decoded record's
/// interface, which no declaration file can spell. `module_export!` refuses both at `cargo check`, and every export it
/// declares is spelled (the owner's ruling "Spell all (Recommended)").
pub fn contract_declaration<C: crate::rust::module_contract::ModuleContract>()
-> std::result::Result<std::string::String, crate::error::build_error::BuildError> {
  let mut exports = std::vec::Vec::new();
  for spec in C::exports() {
    exports.push(spec.member()?);
  }
  let mut writer = crate::domain::ts_module::script_writer::ScriptWriter::new(
    crate::domain::ts_module::print_style::PrintStyle::DoubleQuote,
  );
  for (index, (_, ty)) in exports.iter().enumerate() {
    writer.token(crate::domain::ts_module::token::Token::Declare);
    writer.space();
    writer.token(crate::domain::ts_module::token::Token::Const);
    writer.space();
    writer.ident(&crate::domain::js_literal::js_ident::JsIdent::export_temporary(index));
    writer.token(crate::domain::ts_module::token::Token::Colon);
    writer.space();
    crate::domain::ts_module::type_printer::print_type(&mut writer, ty);
    writer.token(crate::domain::ts_module::token::Token::Semicolon);
    writer.newline();
  }
  writer.token(crate::domain::ts_module::token::Token::Export);
  writer.space();
  writer.token(crate::domain::ts_module::token::Token::OpenBrace);
  for (index, (name, _)) in exports.iter().enumerate() {
    if index > 0 {
      writer.fixed(crate::domain::js_literal::list_separator::LIST_SEPARATOR);
    } else {
      writer.space();
    }
    writer.ident(&crate::domain::js_literal::js_ident::JsIdent::export_temporary(index));
    writer.spaced(crate::domain::ts_module::token::Token::As);
    writer.member_name(name);
  }
  if !exports.is_empty() {
    writer.space();
  }
  writer.token(crate::domain::ts_module::token::Token::CloseBrace);
  writer.token(crate::domain::ts_module::token::Token::Semicolon);
  writer.newline();
  std::result::Result::Ok(writer.finish())
}

#[cfg(test)]
mod tests {
  type Text = crate::rust::ts_string::TsString;

  /// A contract of three exports: the default, a reserved word, and one taking a nullable string.
  struct Three;

  crate::module_contract! {
    impl ModuleContract for Three {
      exports = [Init, Delete, Row];
    }
  }

  /// `default(a: string): Promise<unknown>`.
  struct Init;

  crate::module_export! {
    impl ModuleExport for Init {
      type Contract = Three;
      type Signature =
        crate::rust::fn1::Fn1<Text, crate::rust::promise::Promise<crate::rust::unknown::Unknown>>;
      const NAME = "default";
    }
  }

  /// `delete(): string`: a reserved word, which only `as` can name.
  struct Delete;

  crate::module_export! {
    impl ModuleExport for Delete {
      type Contract = Three;
      type Signature = crate::rust::fn0::Fn0<Text>;
      const NAME = "delete";
    }
  }

  /// `row(a: string | null, b: string): string`.
  struct Row;

  crate::module_export! {
    impl ModuleExport for Row {
      type Contract = Three;
      type Signature = crate::rust::fn2::Fn2<crate::rust::nullable::Nullable<Text>, Text, Text>;
      const NAME = "row";
    }
  }

  /// A contract of no export.
  struct Empty;

  crate::module_contract! {
    impl ModuleContract for Empty {
      exports = [];
    }
  }

  /// A contract whose one export takes a `Document`.
  struct Pages;

  crate::module_contract! {
    impl ModuleContract for Pages {
      exports = [Open];
    }
  }

  /// `open(a: Document): string`.
  struct Open;

  crate::module_export! {
    impl ModuleExport for Open {
      type Contract = Pages;
      type Signature = crate::rust::fn1::Fn1<crate::rust::document::Document, Text>;
      const NAME = "open";
    }
  }

  /// A contract whose one export is named by an HTML sink, which a member read refuses.
  struct Sink;

  crate::module_contract! {
    impl ModuleContract for Sink {
      exports = [InnerHtml];
    }
  }

  /// `innerHTML(): string`. `module_export!` refuses its name at `cargo check`, so it implements the trait and its
  /// seal by hand (the seal last in this module), as a program could only through `__private`: what lets it reach the
  /// backstop.
  struct InnerHtml;

  impl crate::rust::module_export::ModuleExport for InnerHtml {
    type Contract = Sink;
    type Signature = crate::rust::fn0::Fn0<Text>;
    const NAME: &'static str = "innerHTML";
  }

  #[test]
  fn each_export_is_an_ambient_constant_named_by_one_export_list_in_the_contracts_order() {
    // Test: `Three` prints one `declare const typewright$exportN: T;` line per export, in its order, each `T` as the
    // namespace type spells it, then `export { typewright$export0 as default, … };`, ending with one newline.
    // Justification: TypeScript reads this file for the module a program imports; a type that differed from the one
    // `narrow` asserts, a name exported under another export's temporary, or a dropped export would let the strict
    // check pass a program against a module the run-time check does not describe.
    std::assert_eq!(
      super::contract_declaration::<Three>(),
      std::result::Result::Ok(std::string::String::from(
        "declare const typewright$export0: (a: string) => Promise< unknown>;\n\
         declare const typewright$export1: () => string;\n\
         declare const typewright$export2: (a: string | null, b: string) => string;\n\
         export { typewright$export0 as default, typewright$export1 as delete, typewright$export2 as row };\n"
      ))
    );
  }

  #[test]
  fn a_contract_of_no_export_declares_an_empty_module() {
    // Test: `Empty` prints `export {};` and one newline.
    // Justification: the file must still be a module, or TypeScript reads it as a script and the import is refused.
    std::assert_eq!(
      super::contract_declaration::<Empty>(),
      std::result::Result::Ok(std::string::String::from("export {};\n"))
    );
  }

  #[test]
  fn an_export_of_a_document_is_declared_and_a_refused_name_is_the_backstops() {
    // Test: `Pages` (a `Document` parameter) declares `(a: Document) => string`; `Sink` (an export named `innerHTML`)
    // is refused with the identifier area's refusal of that member name.
    // Justification: every marker is spelled (the owner's ruling "Spell all (Recommended)"), so a contract of a
    // `Document` parameter is declared as `narrow` asserts it; a declaration printed without the export would describe
    // a module the program cannot use. `module_export!` refuses the name `innerHTML` at `cargo check`, so `Sink`'s
    // half is the backstop of an export whose seal was bypassed through `__private`.
    std::assert_eq!(
      super::contract_declaration::<Pages>(),
      std::result::Result::Ok(std::string::String::from(
        "declare const typewright$export0: (a: Document) => string;\n\
         export { typewright$export0 as open };\n"
      ))
    );
    std::assert_eq!(
      super::contract_declaration::<Sink>(),
      std::result::Result::Err(
        crate::domain::ts_module::member_name::MemberName::new("innerHTML")
          .map(|_| ())
          .map_err(crate::error::build_error::BuildError::from)
          .unwrap_err()
      )
    );
  }

  // `InnerHtml`'s seal, written by hand as only a bypass through `__private` could: what lets it reach the backstop.
  impl crate::__private::module_export_seal::ModuleExportSeal for InnerHtml {}

  // A decoded record, which only the script that declares it can spell.
  #[cfg(feature = "serde-trace")]
  crate::data_record! {
    #[derive(serde::Deserialize, serde::Serialize)]
    pub struct Sheet {
      pub title: String,
    }
  }

  /// A contract whose one export takes a decoded record.
  #[cfg(feature = "serde-trace")]
  struct Records;

  #[cfg(feature = "serde-trace")]
  crate::module_contract! {
    impl ModuleContract for Records {
      exports = [Keep];
    }
  }

  /// `keep(a: Sheet): string`. `module_export!` refuses a signature that names a decoded record at `cargo check`, so
  /// it implements the trait and its seal by hand, as a program could only through `__private`: what lets it reach
  /// the backstop.
  #[cfg(feature = "serde-trace")]
  struct Keep;

  #[cfg(feature = "serde-trace")]
  impl crate::rust::module_export::ModuleExport for Keep {
    type Contract = Records;
    type Signature = crate::rust::fn1::Fn1<crate::rust::serde_trace::data::Data<Sheet>, Text>;
    const NAME: &'static str = "keep";
  }

  #[cfg(feature = "serde-trace")]
  impl crate::__private::module_export_seal::ModuleExportSeal for Keep {}

  #[cfg(feature = "serde-trace")]
  #[test]
  fn an_export_that_names_a_decoded_record_is_the_backstops_data_refusal() {
    // Test: `Records`, whose one export takes a `Data<Sheet>`, is refused as `Data` naming the export `keep`, and so
    // is `narrow`'s namespace type of it.
    // Justification: the record's interface is declared only inside a script, so a declaration file that named it
    // would leave TypeScript a name it cannot find; `module_export!` refuses the signature at `cargo check`, so this
    // is the backstop of an export whose seal was bypassed through `__private`.
    let refused = std::result::Result::Err(crate::error::build_error::BuildError::Data {
      rust: std::string::String::from("keep"),
      reason: std::string::String::from(
        "the export's signature names a decoded record's interface, which only the script that declares the record \
         can spell: declare the export with `module_export!`, which refuses it",
      ),
    });
    std::assert_eq!(super::contract_declaration::<Records>(), refused);
    std::assert_eq!(
      <crate::rust::namespace::Namespace<Records> as crate::rust::ty::Ty>::spelling().map(|_| ()),
      refused.map(|_: std::string::String| ())
    );
  }
}
