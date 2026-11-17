//! The ONE TypeScript type-syntax printer: a `TsType` in, its type syntax through the writer.
//!
//! Part of THE ONE PRINTER (`printer`'s `//!` lists the parts). `print_type` is the only place a type
//! is spelled: a DOM interface by `dom_interface::DomInterface::text` (the table the `instanceof`
//! class read prints from too), `void` and `null` by the token table. The erasable `: Type` slot is
//! `annotation_printer`'s, which calls this. UCE-JOINT question 7: the nlang_x engine's TypeScript
//! target prints type SYNTAX through this printer once M1B opens it to that caller.
//!
//! A union prints right-nested flat and left-nested in parentheses: `Union(A, Union(B, C))` is
//! `A | B | C` and `Union(Union(A, B), C)` is `(A | B) | C`. Both read back as the same type, but two
//! different values never print the same text (injective, SQUILLO_BOOK ch15 §151), and no union
//! needs a validating constructor (there is no empty or one-member union).
//!
//! Revision History
//! - 2026-10-15T19:50:00Z @AI(PRD-875 M1A + M1B partial, the subset the first generated seam needs):
//!   NEW. `print_type` (named types and binary unions) and `print_annotation`.
//! - 2026-10-15T20:30:00Z @AI(PRD-875 M1A + M1B partial, review fix): one item per file:
//!   `print_annotation` moved to `annotation_printer.rs` with its test. The five inline DOM names are
//!   gone: `TsType::Dom` prints `DomInterface::text`, the one spelling table.
//! - 2026-10-20T00:00:00Z @AI(PRD-608-EXT ONS-6, the verify-card seam): `TsType::String`, `TsType::Number` and
//!   `TsType::Boolean` print their keyword tokens; the named-type pin covers them.
//! - 2026-11-01T18:28:33Z @AI(PRD-875-EXT P11 step A1, step 10): its 1 `space, token, space` site(s) call `ScriptWriter::spaced`; no printed byte changes.
//! - 2026-11-17T19:40:00Z @AI(PRD-875-EXT TW-11 L10): `undefined`, `unknown`, `T[]` (a union element grouped), `Promise<T>` and `Record<string, T>`, with a byte pin.

/// Writes `ty`'s TypeScript syntax.
pub(crate) fn print_type(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  ty: &crate::domain::ts_module::types::TsType,
) {
  match ty {
    crate::domain::ts_module::types::TsType::Dom(interface) => writer.fixed(
      crate::domain::ts_module::dom_interface::DomInterface::text(*interface),
    ),
    crate::domain::ts_module::types::TsType::Void => {
      writer.token(crate::domain::ts_module::token::Token::Void)
    }
    crate::domain::ts_module::types::TsType::Null => {
      writer.token(crate::domain::ts_module::token::Token::Null)
    }
    crate::domain::ts_module::types::TsType::String => {
      writer.token(crate::domain::ts_module::token::Token::StringType)
    }
    crate::domain::ts_module::types::TsType::Number => {
      writer.token(crate::domain::ts_module::token::Token::NumberType)
    }
    crate::domain::ts_module::types::TsType::Boolean => {
      writer.token(crate::domain::ts_module::token::Token::BooleanType)
    }
    crate::domain::ts_module::types::TsType::Union(left, right) => {
      let grouped = std::matches!(**left, crate::domain::ts_module::types::TsType::Union(_, _));
      if grouped {
        writer.token(crate::domain::ts_module::token::Token::OpenParen);
      }
      print_type(writer, left);
      if grouped {
        writer.token(crate::domain::ts_module::token::Token::CloseParen);
      }
      writer.spaced(crate::domain::ts_module::token::Token::Pipe);
      print_type(writer, right);
    }
    crate::domain::ts_module::types::TsType::Undefined => {
      writer.token(crate::domain::ts_module::token::Token::UndefinedType)
    }
    crate::domain::ts_module::types::TsType::Unknown => {
      writer.token(crate::domain::ts_module::token::Token::UnknownType)
    }
    crate::domain::ts_module::types::TsType::ArrayOf(element) => {
      // `A | B[]` is a union whose second member is an array, so a union element is grouped.
      let grouped = is_union(element);
      if grouped {
        writer.token(crate::domain::ts_module::token::Token::OpenParen);
      }
      print_type(writer, element);
      if grouped {
        writer.token(crate::domain::ts_module::token::Token::CloseParen);
      }
      writer.token(crate::domain::ts_module::token::Token::OpenBracket);
      writer.token(crate::domain::ts_module::token::Token::CloseBracket);
    }
    crate::domain::ts_module::types::TsType::PromiseOf(value) => {
      writer.token(crate::domain::ts_module::token::Token::PromiseType);
      writer.token(crate::domain::ts_module::token::Token::LessThan);
      print_type(writer, value);
      writer.token(crate::domain::ts_module::token::Token::GreaterThan);
    }
    crate::domain::ts_module::types::TsType::RecordOf(value) => {
      writer.token(crate::domain::ts_module::token::Token::RecordType);
      writer.token(crate::domain::ts_module::token::Token::LessThan);
      writer.token(crate::domain::ts_module::token::Token::StringType);
      writer.fixed(crate::domain::js_literal::list_separator::LIST_SEPARATOR);
      print_type(writer, value);
      writer.token(crate::domain::ts_module::token::Token::GreaterThan);
    }
  }
}

/// Whether `ty` is a union, the one type that needs a group before `[]`.
fn is_union(ty: &crate::domain::ts_module::types::TsType) -> bool {
  std::matches!(ty, crate::domain::ts_module::types::TsType::Union(_, _))
}

#[cfg(test)]
mod tests {
  /// `ty` printed alone.
  fn typed(ty: &crate::domain::ts_module::types::TsType) -> std::string::String {
    let mut writer = crate::domain::ts_module::script_writer::ScriptWriter::new(
      crate::domain::ts_module::print_style::PrintStyle::HouseClassic,
    );
    super::print_type(&mut writer, ty);
    writer.finish()
  }

  /// The DOM type `interface`.
  fn dom(
    interface: crate::domain::ts_module::dom_interface::DomInterface,
  ) -> crate::domain::ts_module::types::TsType {
    crate::domain::ts_module::types::TsType::Dom(interface)
  }

  #[test]
  fn every_named_type_prints_its_typescript_spelling() {
    // Test: each DOM type prints exactly its `DomInterface::text`, and `void` and `null` their
    // keywords.
    // Justification: these bytes are what the QA type verdict reads; a misspelling is an unknown type.
    let cases = [
      (
        dom(crate::domain::ts_module::dom_interface::DomInterface::Element),
        "Element",
      ),
      (
        dom(crate::domain::ts_module::dom_interface::DomInterface::HtmlElement),
        "HTMLElement",
      ),
      (
        dom(crate::domain::ts_module::dom_interface::DomInterface::HtmlVideoElement),
        "HTMLVideoElement",
      ),
      (
        dom(crate::domain::ts_module::dom_interface::DomInterface::Event),
        "Event",
      ),
      (
        dom(crate::domain::ts_module::dom_interface::DomInterface::MouseEvent),
        "MouseEvent",
      ),
      (crate::domain::ts_module::types::TsType::Void, "void"),
      (crate::domain::ts_module::types::TsType::Null, "null"),
      (crate::domain::ts_module::types::TsType::String, "string"),
      (crate::domain::ts_module::types::TsType::Number, "number"),
      (crate::domain::ts_module::types::TsType::Boolean, "boolean"),
    ];
    for (ty, expected) in cases {
      std::assert_eq!(typed(&ty), expected, "{ty:?}");
    }
  }

  #[test]
  fn union_nesting_prints_two_different_texts() {
    // Test: `A | B | C` (nested right, flat) and `(A | B) | C` (nested left, grouped).
    // Justification: two different type values must never print the same text (injective).
    let video = dom(crate::domain::ts_module::dom_interface::DomInterface::HtmlVideoElement);
    let element = dom(crate::domain::ts_module::dom_interface::DomInterface::HtmlElement);
    let null = crate::domain::ts_module::types::TsType::Null;
    let right = crate::domain::ts_module::types::TsType::union(
      video.clone(),
      crate::domain::ts_module::types::TsType::union(element.clone(), null.clone()),
    );
    let left = crate::domain::ts_module::types::TsType::union(
      crate::domain::ts_module::types::TsType::union(video, element),
      null,
    );
    std::assert_eq!(typed(&right), "HTMLVideoElement | HTMLElement | null");
    std::assert_eq!(typed(&left), "(HTMLVideoElement | HTMLElement) | null");
  }
  #[test]
  fn the_container_types_print_their_typescript_spelling() {
    // Test: `undefined`, `unknown`, an array, an array of a union, an array of arrays, a promise, a promise of
    // a promise and a record of arrays.
    // Justification: `(A | B)[]` and `A | B[]` are different types, so the union element keeps its group.
    // The writer puts a space between `<` and a letter everywhere, so that no printed text can hold `<script`;
    // a type-argument list is not exempt, and `Promise< void>` is the same type.
    let ty = |value: &crate::domain::ts_module::types::TsType| typed(value);
    let string = crate::domain::ts_module::types::TsType::String;
    let array = crate::domain::ts_module::types::TsType::array;
    let promise = crate::domain::ts_module::types::TsType::promise;
    std::assert_eq!(
      ty(&crate::domain::ts_module::types::TsType::Undefined),
      "undefined"
    );
    std::assert_eq!(
      ty(&crate::domain::ts_module::types::TsType::Unknown),
      "unknown"
    );
    std::assert_eq!(ty(&array(string.clone())), "string[]");
    std::assert_eq!(ty(&array(string.clone().or_null())), "(string | null)[]");
    std::assert_eq!(ty(&array(string.clone()).or_null()), "string[] | null");
    std::assert_eq!(ty(&array(array(string.clone()))), "string[][]");
    std::assert_eq!(
      ty(&promise(crate::domain::ts_module::types::TsType::Void)),
      "Promise< void>"
    );
    std::assert_eq!(
      ty(&promise(promise(string.clone()))),
      "Promise< Promise< string>>"
    );
    std::assert_eq!(
      ty(&crate::domain::ts_module::types::TsType::record(array(
        string
      ))),
      "Record< string, string[]>"
    );
  }
}
