//! The ONE TypeScript type-syntax printer: a `TsType` in, its type syntax through the writer.
//!
//! Part of THE ONE PRINTER (`printer`'s `//!` lists the parts). `print_type` is the only place a type
//! is spelled: a host interface by the vocabulary's `interface_text` (for `Page`,
//! `dom_interface::DomInterface::text`, the table the `instanceof` class read prints from too), `void`
//! and `null` by the token table. The erasable `: Type` slot is
//! `annotation_printer`'s, which calls this. UCE-JOINT question 7: the nlang_x engine's TypeScript
//! target prints type SYNTAX through this printer once M1B opens it to that caller.
//!
//! A union prints right-nested flat and left-nested in parentheses: `Union(A, Union(B, C))` is
//! `A | B | C` and `Union(Union(A, B), C)` is `(A | B) | C`. Both read back as the same type, but two
//! different values never print the same text (injective, the design book ch15 §151), and no union
//! needs a validating constructor (there is no empty or one-member union).
//!
//! Revision History
//! - 2026-10-15T19:50:00Z @AI(typewright-v1 M1A + M1B partial, the subset the first generated seam needs):
//!   NEW. `print_type` (named types and binary unions) and `print_annotation`.
//! - 2026-10-15T20:30:00Z @AI(typewright-v1 M1A + M1B partial, review fix): one item per file:
//!   `print_annotation` moved to `annotation_printer.rs` with its test. The five inline DOM names are
//!   gone: `TsType::Dom` prints `DomInterface::text`, the one spelling table.
//! - 2026-10-20T00:00:00Z @AI(PRD-608-EXT ONS-6, the verify-card seam): `TsType::String`, `TsType::Number` and
//!   `TsType::Boolean` print their keyword tokens; the named-type pin covers them.
//! - 2026-11-01T18:28:33Z @AI(typewright-v1 P11 step A1, step 10): its 1 `space, token, space` site(s) call `ScriptWriter::spaced`; no printed byte changes.
//! - 2026-11-17T19:40:00Z @AI(typewright-v1 TW-11 L10): `undefined`, `unknown`, `T[]` (a union element grouped), `Promise<T>` and `Record<string, T>`, with a byte pin.
//! - 2026-11-18T01:00:00Z @AI(typewright-v1 TW-11 L10): `any`, function types and object types; a function type is grouped as a union member and an array element; `print_group` writes every group.
//! - 2026-11-18T02:50:00Z @AI(typewright-v1 TW-11 L10): `NodeListOf< T>`, with a byte pin.
//! - 2026-11-18T13:04:00Z @AI(typewright-v1 TW-11 L10, named types): a named type prints its name, and a generic its name and its arguments `Name< A, B>`; a byte pin.
//! - 2026-11-19T04:42:12Z @AI(typewright-v1, literal types, for the a consumer lane's ports (a `Result` as a tagged union, a closed refusal set as a union of string literals); the owner's word "work this together" via the a consumer lane): a string literal type prints through the one string encoder (`'text'`), a boolean literal type as `true` or `false`.
//! - 2026-11-19T04:44:06Z @AI(typewright-v1, literal types, for the a consumer lane's ports): one test, `a_literal_type_prints_its_one_value_through_the_one_encoder`.
//! - 2026-11-20T16:21:14Z @AI(typewright-v1 TW-10 E8 stage 2, on the owner's ruling "Generic now, Page in core"): `print_type` writes a type in any vocabulary; `TsType::Dom` and `TsType::NodeListOf` are spelled by `Vocabulary::interface_text` and `node_interface_text`; no printed byte changes.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-11-21T01:12:27Z @AI(typewright-v1 TW-7 step (b), on the owner's rulings "Refuse every lib name" and "Two tables"): `TsType::Lib` prints the vocabulary's `lib_type_text` through the writer's closed-table `fixed`, as `Dom` does; no existing byte changes.
//! - 2026-11-26T13:31:07Z @AI(typewright-v1 TW-7 arrays, on the owner's ruling "New `TsReadonlyArray<T>`"): `TsType::ReadonlyArrayOf` prints `readonly T[]`, grouping a union, function or readonly-array element; an array of readonly arrays groups its element, `(readonly T[])[]`; `is_readonly_array`, appended last; no existing byte changes.
//! - 2026-11-27T23:05:48Z @AI(typewright-v1, the arrays ruling name in rustdoc): docs only: `TsReadonlyArray<T>` is in backticks wherever a doc comment names it, as in the ruling name "New `TsReadonlyArray<T>`", since rustdoc reads a bare `<T>` as an unclosed HTML tag and step 5 of verify.sh denies that warning; no other word changed.
//! - 2026-11-29T19:27:07Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): print the checked head and reuse the type argument printer.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-10T02:53:19Z @AI(typewright-v1 G11-G14 for the STC popup, on the owner's word "CODE EVERYTHING WE CAN!"): `TsType::Qualified` prints its namespace and each member joined by `.` (`chrome.runtime.Port`), never grouped; a byte pin, appended last; no existing byte changes.
//! - 2026-12-12T16:45:17Z @AI(typewright-v1 G24-G26, for the PRD-824-EXT STC lead): `TsType::Never` prints `never` (G24); `TsType::FunctionWithRest` prints `(a: A, ...rest: E[]) => R` (G25) through `print_function`, the one function-type printer `FunctionOf` now calls too, and writes its rest's `E[]` through `print_array_of`, the one array printer `ArrayOf` now calls too, so `E` is grouped exactly as an array element is; `is_function` holds both function variants, so a function with a rest is grouped wherever a function type is. `print_array_of` and `print_function`, NEW, appended last; no existing byte changes.
//! - 2026-12-22T03:36:29Z @AI(typewright-v1 0.2.0 Phase C TsRs, on the owner's ruling "Everywhere, bytes kept (Recommended)"): `TsType::Import` prints `import('specifier').Name`, the specifier through the one string encoder, never grouped; a byte pin, appended last; no existing byte changes.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): `TsType::TypeofGlobalThis` prints `typeof globalThis` and `TsType::TypeofClass` `typeof C`, the class's name from the vocabulary's `interface_text`, the table its class read prints from; a type query is a primary type, so neither is grouped (`typeof C[]` is an array of the class); no existing byte changes; a test, appended last.

/// Writes `ty`'s TypeScript syntax.
pub(crate) fn print_type<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  ty: &crate::domain::ts_module::types::TsType<V>,
) {
  match ty {
    crate::domain::ts_module::types::TsType::Dom(interface) => {
      writer.fixed(V::interface_text(interface))
    }
    crate::domain::ts_module::types::TsType::Lib(lib) => writer.fixed(V::lib_type_text(lib)),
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
      // A function type in a union is grouped on either side: `() => A | B` is a function returning `A | B`.
      print_group(writer, left, is_union(left) || is_function(left));
      writer.spaced(crate::domain::ts_module::token::Token::Pipe);
      print_group(writer, right, is_function(right));
    }
    crate::domain::ts_module::types::TsType::Undefined => {
      writer.token(crate::domain::ts_module::token::Token::UndefinedType)
    }
    crate::domain::ts_module::types::TsType::Unknown => {
      writer.token(crate::domain::ts_module::token::Token::UnknownType)
    }
    crate::domain::ts_module::types::TsType::ArrayOf(element) => print_array_of(writer, element),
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
    crate::domain::ts_module::types::TsType::Any => {
      writer.token(crate::domain::ts_module::token::Token::AnyType)
    }
    crate::domain::ts_module::types::TsType::FunctionOf { params, returns } => {
      print_function(writer, params, std::option::Option::None, returns)
    }
    crate::domain::ts_module::types::TsType::ObjectOf(members) => {
      writer.token(crate::domain::ts_module::token::Token::OpenBrace);
      for (index, member) in members.iter().enumerate() {
        match index {
          0 => writer.space(),
          _ => {
            writer.token(crate::domain::ts_module::token::Token::Semicolon);
            writer.space();
          }
        }
        writer.member_name(&member.name);
        if member.optional {
          writer.token(crate::domain::ts_module::token::Token::Question);
        }
        writer.token(crate::domain::ts_module::token::Token::Colon);
        writer.space();
        print_type(writer, &member.ty);
      }
      if !members.is_empty() {
        writer.space();
      }
      writer.token(crate::domain::ts_module::token::Token::CloseBrace);
    }
    crate::domain::ts_module::types::TsType::NodeListOf(of) => {
      writer.token(crate::domain::ts_module::token::Token::NodeListOfType);
      writer.token(crate::domain::ts_module::token::Token::LessThan);
      writer.fixed(V::node_interface_text(of));
      writer.token(crate::domain::ts_module::token::Token::GreaterThan);
    }
    crate::domain::ts_module::types::TsType::Named(name) => writer.ident(name.ident()),
    crate::domain::ts_module::types::TsType::StringLiteral(text) => writer.string_literal(text),
    crate::domain::ts_module::types::TsType::BooleanLiteral(value) => writer.token(match value {
      true => crate::domain::ts_module::token::Token::True,
      false => crate::domain::ts_module::token::Token::False,
    }),
    crate::domain::ts_module::types::TsType::Generic(generic) => {
      writer.ident(generic.name().ident());
      print_arguments(writer, generic.arguments());
    }
    crate::domain::ts_module::types::TsType::ReadonlyArrayOf(element) => {
      // `readonly` reads the array type after it, so its element is grouped where `T[]`'s is, and where it is
      // itself a readonly array: `readonly readonly A[][]` is not a type.
      writer.token(crate::domain::ts_module::token::Token::Readonly);
      writer.space();
      print_group(
        writer,
        element,
        is_union(element) || is_function(element) || is_readonly_array(element),
      );
      writer.token(crate::domain::ts_module::token::Token::OpenBracket);
      writer.token(crate::domain::ts_module::token::Token::CloseBracket);
    }
    crate::domain::ts_module::types::TsType::DomOf(generic) => {
      writer.fixed(V::lib_generic_text(generic.name()));
      print_arguments(writer, generic.arguments());
    }
    crate::domain::ts_module::types::TsType::Qualified(name) => {
      writer.ident(name.namespace().ident());
      for member in name.members() {
        writer.token(crate::domain::ts_module::token::Token::Dot);
        writer.ident(member);
      }
    }
    crate::domain::ts_module::types::TsType::Never => {
      writer.token(crate::domain::ts_module::token::Token::NeverType)
    }
    crate::domain::ts_module::types::TsType::FunctionWithRest {
      params,
      rest,
      returns,
    } => print_function(writer, params, std::option::Option::Some(rest), returns),
    crate::domain::ts_module::types::TsType::Import {
      specifier,
      name: exported,
    } => {
      writer.token(crate::domain::ts_module::token::Token::Import);
      writer.token(crate::domain::ts_module::token::Token::OpenParen);
      writer.string_literal(specifier);
      writer.token(crate::domain::ts_module::token::Token::CloseParen);
      writer.token(crate::domain::ts_module::token::Token::Dot);
      writer.ident(exported);
    }
    crate::domain::ts_module::types::TsType::TypeofGlobalThis => {
      writer.token(crate::domain::ts_module::token::Token::TypeOf);
      writer.space();
      writer.fixed("globalThis");
    }
    crate::domain::ts_module::types::TsType::TypeofClass(interface) => {
      writer.token(crate::domain::ts_module::token::Token::TypeOf);
      writer.space();
      writer.fixed(V::interface_text(interface));
    }
  }
}

fn print_arguments<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  arguments: &[crate::domain::ts_module::types::TsType<V>],
) {
  writer.token(crate::domain::ts_module::token::Token::LessThan);
  for (index, argument) in arguments.iter().enumerate() {
    if index > 0 {
      writer.fixed(crate::domain::js_literal::list_separator::LIST_SEPARATOR);
    }
    print_type(writer, argument);
  }
  writer.token(crate::domain::ts_module::token::Token::GreaterThan);
}

/// Writes `ty`, in parentheses when `grouped`.
fn print_group<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  ty: &crate::domain::ts_module::types::TsType<V>,
  grouped: bool,
) {
  if grouped {
    writer.token(crate::domain::ts_module::token::Token::OpenParen);
  }
  print_type(writer, ty);
  if grouped {
    writer.token(crate::domain::ts_module::token::Token::CloseParen);
  }
}

/// Whether `ty` is a function type, which needs a group in a union and before `[]`.
fn is_function<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  ty: &crate::domain::ts_module::types::TsType<V>,
) -> bool {
  std::matches!(
    ty,
    crate::domain::ts_module::types::TsType::FunctionOf { .. }
      | crate::domain::ts_module::types::TsType::FunctionWithRest { .. }
  )
}

/// Whether `ty` is a union, the one type that needs a group before `[]`.
fn is_union<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  ty: &crate::domain::ts_module::types::TsType<V>,
) -> bool {
  std::matches!(ty, crate::domain::ts_module::types::TsType::Union(_, _))
}

/// Whether `ty` is a readonly array, which needs a group before `[]` and after `readonly`.
fn is_readonly_array<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  ty: &crate::domain::ts_module::types::TsType<V>,
) -> bool {
  std::matches!(
    ty,
    crate::domain::ts_module::types::TsType::ReadonlyArrayOf(_)
  )
}

/// Writes `element[]`, the one array spelling: `TsType::ArrayOf` and the rest of `TsType::FunctionWithRest` both print
/// here, so a rest's element is grouped exactly as an array's is.
fn print_array_of<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  element: &crate::domain::ts_module::types::TsType<V>,
) {
  // `A | B[]` is a union whose second member is an array, and `() => A[]` a function returning an array,
  // so a union or a function element is grouped. `readonly A[][]` is a readonly array of `A[]`, so a readonly
  // array element is grouped too: `(readonly A[])[]`.
  if is_readonly_array(element) {
    print_group(writer, element, true);
  } else {
    print_group(writer, element, is_union(element) || is_function(element));
  }
  writer.token(crate::domain::ts_module::token::Token::OpenBracket);
  writer.token(crate::domain::ts_module::token::Token::CloseBracket);
}

/// Writes `(name: T, …) => returns`, and with a `rest` (its name and ELEMENT type) `(name: T, …, ...rest: E[]) =>
/// returns`: the one function-type spelling, for `TsType::FunctionOf` and `TsType::FunctionWithRest` alike.
fn print_function<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  params: &[(
    crate::domain::js_literal::js_ident::JsIdent,
    crate::domain::ts_module::types::TsType<V>,
  )],
  rest: std::option::Option<&(
    crate::domain::js_literal::js_ident::JsIdent,
    std::boxed::Box<crate::domain::ts_module::types::TsType<V>>,
  )>,
  returns: &crate::domain::ts_module::types::TsType<V>,
) {
  writer.token(crate::domain::ts_module::token::Token::OpenParen);
  for (index, (name, param)) in params.iter().enumerate() {
    if index > 0 {
      writer.fixed(crate::domain::js_literal::list_separator::LIST_SEPARATOR);
    }
    writer.ident(name);
    writer.token(crate::domain::ts_module::token::Token::Colon);
    writer.space();
    print_type(writer, param);
  }
  if let std::option::Option::Some((name, element)) = rest {
    // The rest is the last parameter, after a separator when any parameter comes before it.
    if !params.is_empty() {
      writer.fixed(crate::domain::js_literal::list_separator::LIST_SEPARATOR);
    }
    writer.token(crate::domain::ts_module::token::Token::Spread);
    writer.ident(name);
    writer.token(crate::domain::ts_module::token::Token::Colon);
    writer.space();
    print_array_of(writer, element);
  }
  writer.token(crate::domain::ts_module::token::Token::CloseParen);
  writer.spaced(crate::domain::ts_module::token::Token::Arrow);
  print_type(writer, returns);
}

#[cfg(test)]
mod tests {
  /// `ty` printed alone.
  fn typed(ty: &crate::domain::ts_module::types::TsType) -> std::string::String {
    let mut writer = crate::domain::ts_module::script_writer::ScriptWriter::new(
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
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
  fn a_literal_type_prints_its_one_value_through_the_one_encoder() {
    // Test: the string literal type `NotFound` prints `'NotFound'`, one holding a quote and `</script>` prints the
    // encoder's escapes, and the boolean literal types print `true` and `false`; a union of two string literals
    // prints both, joined by `|`.
    // Justification: a literal type is a value in a type position, so it carries the same hazards as a string
    // literal and must go through the one encoder; a printer that wrote the text raw could end a script element.
    let literal = |text: &str| {
      crate::domain::ts_module::types::TsType::StringLiteral(std::string::String::from(text))
    };
    std::assert_eq!(typed(&literal("NotFound")), "'NotFound'");
    let mut writer = crate::domain::ts_module::script_writer::ScriptWriter::new(
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
    );
    writer.string_literal("it's </script>");
    std::assert_eq!(typed(&literal("it's </script>")), writer.finish());
    std::assert!(!typed(&literal("it's </script>")).contains("</script"));
    std::assert_eq!(
      typed(&crate::domain::ts_module::types::TsType::BooleanLiteral(
        true
      )),
      "true"
    );
    std::assert_eq!(
      typed(&crate::domain::ts_module::types::TsType::BooleanLiteral(
        false
      )),
      "false"
    );
    std::assert_eq!(
      typed(&crate::domain::ts_module::types::TsType::union(
        literal("NotFound"),
        literal("Busy")
      )),
      "'NotFound' | 'Busy'"
    );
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

  #[test]
  fn any_function_and_object_types_print_their_typescript_spelling() {
    // Test: `any`; function types with no parameter and with two; a function type on each side of a union, as an
    // array element, returning an array, a function and a union; object types empty, with a required and an
    // optional member, holding a function type, and as an array element.
    // Justification: `() => void | null` is a function returning `void | null`, and `() => string[]` one returning
    // an array, so a function type is grouped as a union member and an array element, and nowhere else.
    let name = |text: &str| match crate::domain::js_literal::js_ident::JsIdent::new(text) {
      std::result::Result::Ok(ident) => ident,
      std::result::Result::Err(refusal) => std::panic!("fixture name {text:?}: {refusal}"),
    };
    let member = |text: &str| match crate::domain::ts_module::member_name::MemberName::new(text) {
      std::result::Result::Ok(member) => member,
      std::result::Result::Err(refusal) => std::panic!("fixture member {text:?}: {refusal}"),
    };
    let string = crate::domain::ts_module::types::TsType::String;
    let void = crate::domain::ts_module::types::TsType::Void;
    let function = crate::domain::ts_module::types::TsType::function;
    let object = crate::domain::ts_module::types::TsType::object;
    let array = crate::domain::ts_module::types::TsType::array;
    let required = crate::domain::ts_module::type_member::TypeMember::required;
    let optional = crate::domain::ts_module::type_member::TypeMember::optional;
    let callback = || function(std::vec![], void.clone());
    let cases = [
      (crate::domain::ts_module::types::TsType::Any, "any"),
      (callback(), "() => void"),
      (
        function(
          std::vec![
            (name("a"), string.clone()),
            (name("b"), crate::domain::ts_module::types::TsType::Number)
          ],
          crate::domain::ts_module::types::TsType::Boolean,
        ),
        "(a: string, b: number) => boolean",
      ),
      (callback().or_null(), "(() => void) | null"),
      (
        crate::domain::ts_module::types::TsType::union(
          crate::domain::ts_module::types::TsType::Null,
          callback(),
        ),
        "null | (() => void)",
      ),
      (array(callback()), "(() => void)[]"),
      (
        function(std::vec![], array(string.clone())),
        "() => string[]",
      ),
      (function(std::vec![], callback()), "() => () => void"),
      (
        function(std::vec![], string.clone().or_null()),
        "() => string | null",
      ),
      (object(std::vec![]), "{}"),
      (
        object(std::vec![
          required(member("a"), string.clone()),
          optional(member("b"), crate::domain::ts_module::types::TsType::Number)
        ]),
        "{ a: string; b?: number }",
      ),
      (
        object(std::vec![required(member("onDone"), callback())]),
        "{ onDone: () => void }",
      ),
      (
        array(object(std::vec![required(member("a"), string.clone())])),
        "{ a: string }[]",
      ),
    ];
    for (ty, expected) in cases {
      std::assert_eq!(typed(&ty), expected, "{ty:?}");
    }
  }

  #[test]
  fn a_node_list_prints_its_typescript_spelling() {
    // Test: `NodeListOf` of `HTMLElement` alone, in a union with `null`, and as an array element.
    // Justification: the writer's boundary rule spaces a `<` before a letter, so the type reads `NodeListOf<
    // HTMLElement>`; it is a type reference, which needs no group as a union member or an array element.
    let node =
      |interface| match crate::domain::ts_module::node_interface::NodeInterface::new(interface) {
        std::result::Result::Ok(node) => node,
        std::result::Result::Err(refusal) => std::panic!("fixture node {interface:?}: {refusal}"),
      };
    let list = crate::domain::ts_module::types::TsType::node_list(node(
      crate::domain::ts_module::dom_interface::DomInterface::HtmlElement,
    ));
    std::assert_eq!(typed(&list), "NodeListOf< HTMLElement>");
    std::assert_eq!(
      typed(&list.clone().or_null()),
      "NodeListOf< HTMLElement> | null"
    );
    std::assert_eq!(
      typed(&crate::domain::ts_module::types::TsType::array(list)),
      "NodeListOf< HTMLElement>[]"
    );
  }

  #[test]
  fn a_named_type_prints_its_name_and_a_generic_its_arguments_in_order() {
    // Test: `Point` alone, as a union member and an array element; `Map< string, Point>`; a generic holding a union,
    // a function type and another generic; a generic in a union and as an array element.
    // Justification: a type reference needs no group as a union member or an array element, and an argument list is
    // comma-separated, so a union or a function type in it needs none either; the writer's boundary rule spaces a
    // `<` before a letter and a `(`. Arguments keep their order (`Map<K, V>`).
    type Ty = crate::domain::ts_module::types::TsType;
    let name = |text: &str| match crate::domain::js_literal::js_ident::JsIdent::new(text)
      .map_err(|refusal| refusal.to_string())
      .and_then(|ident| {
        crate::domain::ts_module::type_name::TypeName::new(ident)
          .map_err(|refusal| refusal.to_string())
      }) {
      std::result::Result::Ok(name) => name,
      std::result::Result::Err(refusal) => std::panic!("fixture name {text}: {refusal}"),
    };
    let generic = |text: &str, arguments: std::vec::Vec<Ty>| {
      match crate::domain::ts_module::generic_type::GenericType::new(name(text), arguments) {
        std::result::Result::Ok(generic) => Ty::Generic(generic),
        std::result::Result::Err(refusal) => std::panic!("fixture generic {text}: {refusal}"),
      }
    };
    let point = Ty::Named(name("Point"));
    let map = generic("Map", std::vec![Ty::String, point.clone()]);
    let cases = [
      (point.clone(), "Point"),
      (point.clone().or_null(), "Point | null"),
      (Ty::array(point.clone()), "Point[]"),
      (map.clone(), "Map< string, Point>"),
      (
        generic(
          "Box",
          std::vec![
            Ty::String.or_null(),
            Ty::function(std::vec::Vec::new(), Ty::Void),
            map.clone(),
          ],
        ),
        "Box< string | null, () => void, Map< string, Point>>",
      ),
      (map.clone().or_null(), "Map< string, Point> | null"),
      (Ty::array(map), "Map< string, Point>[]"),
    ];
    for (ty, expected) in cases {
      std::assert_eq!(typed(&ty), expected, "{ty:?}");
    }
  }

  #[test]
  fn a_lib_name_prints_its_spelling_from_its_table() {
    // Test: `Dom(Lib(HtmlDivElement))` prints `HTMLDivElement`, `Lib(ParentNode)` prints `ParentNode`, and
    // `Lib(ParentNode) | null` prints `ParentNode | null`.
    // Justification: a lib name reaches the text only through its generated table's `text`, by the writer's closed
    // `fixed`; another spelling would name a type the file does not declare.
    std::assert_eq!(
      typed(&crate::domain::ts_module::types::TsType::Dom(
        crate::domain::ts_module::dom_interface::DomInterface::Lib(
          crate::domain::ts_module::lib_class::LibClass::HtmlDivElement
        )
      )),
      "HTMLDivElement"
    );
    let parent = crate::domain::ts_module::types::TsType::Lib(
      crate::domain::ts_module::lib_type::LibType::ParentNode,
    );
    std::assert_eq!(typed(&parent), "ParentNode");
    std::assert_eq!(typed(&parent.or_null()), "ParentNode | null");
  }

  #[test]
  fn a_readonly_array_prints_readonly_and_groups_only_where_typescript_reads_another_type() {
    // Test: `readonly string[]`; a union, function and readonly-array element grouped after `readonly`; a readonly
    // array of mutable arrays bare; an array of readonly arrays grouped; and a readonly array bare in a union, as a
    // function's result and as a type argument.
    // Justification: `readonly A[][]` is a readonly array of `A[]` and `readonly readonly A[]` is not a type, so the
    // group decides which of two types is printed; a group where TypeScript needs none would still be the same type,
    // but the printer prints one text per value, so each place is pinned.
    let string = crate::domain::ts_module::types::TsType::String;
    let array = crate::domain::ts_module::types::TsType::array;
    let readonly = crate::domain::ts_module::types::TsType::readonly_array;
    let callback = || {
      crate::domain::ts_module::types::TsType::function(
        std::vec![],
        crate::domain::ts_module::types::TsType::Void,
      )
    };
    let cases = [
      (readonly(string.clone()), "readonly string[]"),
      (
        readonly(string.clone().or_null()),
        "readonly (string | null)[]",
      ),
      (readonly(callback()), "readonly (() => void)[]"),
      (
        readonly(readonly(string.clone())),
        "readonly (readonly string[])[]",
      ),
      (readonly(array(string.clone())), "readonly string[][]"),
      (array(readonly(string.clone())), "(readonly string[])[]"),
      (
        readonly(string.clone()).or_null(),
        "readonly string[] | null",
      ),
      (
        crate::domain::ts_module::types::TsType::union(string.clone(), readonly(string.clone())),
        "string | readonly string[]",
      ),
      (
        crate::domain::ts_module::types::TsType::function(std::vec![], readonly(string.clone())),
        "() => readonly string[]",
      ),
      (
        crate::domain::ts_module::types::TsType::promise(readonly(string)),
        "Promise< readonly string[]>",
      ),
    ];
    for (ty, expected) in cases {
      std::assert_eq!(typed(&ty), expected, "{ty:?}");
    }
  }

  #[test]
  fn checked_collections_print_with_the_original_generic_spacing() {
    // Test: print a type-only node list and an element collection in every array and nullable position.
    // Justification: only the outer constructor determines grouping and the generic name comes from its vocabulary.
    type Ty = crate::domain::ts_module::types::TsType;
    type Head = crate::domain::ts_module::lib_generic::LibGeneric;
    let children = Ty::dom_of(
      Head::NodeListOf,
      vec![Ty::Lib(
        crate::domain::ts_module::lib_type::LibType::ChildNode,
      )],
    )
    .unwrap();
    let forms = Ty::dom_of(
      Head::HtmlCollectionOf,
      vec![Ty::Dom(
        crate::domain::ts_module::dom_interface::DomInterface::HtmlFormElement,
      )],
    )
    .unwrap();
    for (ty, text) in [
      (children, "NodeListOf< ChildNode>"),
      (forms, "HTMLCollectionOf< HTMLFormElement>"),
    ] {
      assert_eq!(typed(&ty), text);
      assert_eq!(typed(&ty.clone().or_null()), std::format!("{text} | null"));
      assert_eq!(typed(&Ty::array(ty.clone())), std::format!("{text}[]"));
      assert_eq!(
        typed(&Ty::readonly_array(ty)),
        std::format!("readonly {text}[]")
      );
    }
  }

  #[test]
  fn a_qualified_type_prints_its_namespace_and_members_joined_by_dots() {
    // Test: `chrome` with `runtime` prints `chrome.runtime`; with `Port` added, `chrome.runtime.Port`; that type
    // prints ungrouped as a union member, an array element, a parameter and a type argument.
    // Justification: TypeScript resolves the reference segment by segment, so a dropped or reordered member, or a
    // missing dot, names another type or none; a qualified name binds as tightly as a bare name, so it needs no group.
    type Ty = crate::domain::ts_module::types::TsType;
    let ident = |text: &str| crate::domain::js_literal::js_ident::JsIdent::new(text).unwrap();
    let chrome = crate::domain::ts_module::type_name::TypeName::new(ident("chrome")).unwrap();
    let runtime = crate::domain::ts_module::qualified_type_name::QualifiedTypeName::new(
      chrome,
      ident("runtime"),
    );
    assert_eq!(typed(&Ty::Qualified(runtime.clone())), "chrome.runtime");
    let port = Ty::Qualified(runtime.member(ident("Port")));
    assert_eq!(typed(&port), "chrome.runtime.Port");
    assert_eq!(typed(&port.clone().or_null()), "chrome.runtime.Port | null");
    assert_eq!(typed(&Ty::array(port.clone())), "chrome.runtime.Port[]");
    assert_eq!(
      typed(&Ty::function(
        std::vec![(ident("port"), port.clone())],
        Ty::Void
      )),
      "(port: chrome.runtime.Port) => void"
    );
    let map = crate::domain::ts_module::generic_type::GenericType::new(
      crate::domain::ts_module::type_name::TypeName::new(ident("Map")).unwrap(),
      std::vec![Ty::String, port],
    )
    .unwrap();
    assert_eq!(
      typed(&Ty::Generic(map)),
      "Map< string, chrome.runtime.Port>"
    );
  }

  #[test]
  fn an_import_type_prints_its_specifier_through_the_one_encoder_and_its_name() {
    // Test: `./bindings/Page` with `Page` prints `import('./bindings/Page').Page`, in double quotes in the double-quote
    // style; a specifier holding a quote and `</script>` prints the encoder's escapes; the type prints ungrouped as a
    // union member, an array element and a parameter.
    // Justification: a classic script names a ts-rs type only through this spelling, so a lost specifier, name or dot
    // names another type or none; the specifier is a string in the printed text and carries a string's hazards, so it
    // goes through the one encoder; and an import type binds as tightly as a bare name, so it needs no group.
    type Ty = crate::domain::ts_module::types::TsType;
    let ident = |text: &str| crate::domain::js_literal::js_ident::JsIdent::new(text).unwrap();
    let import = |specifier: &str| Ty::Import {
      specifier: std::string::String::from(specifier),
      name: ident("Page"),
    };
    let page = import("./bindings/Page");
    assert_eq!(typed(&page), "import('./bindings/Page').Page");
    let mut double = crate::domain::ts_module::script_writer::ScriptWriter::new(
      crate::domain::ts_module::print_style::PrintStyle::DoubleQuote,
    );
    super::print_type(&mut double, &page);
    assert_eq!(double.finish(), "import(\"./bindings/Page\").Page");
    let mut writer = crate::domain::ts_module::script_writer::ScriptWriter::new(
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
    );
    writer.string_literal("it's </script>");
    assert_eq!(
      typed(&import("it's </script>")),
      ["import(", &writer.finish(), ").Page"].concat()
    );
    assert!(!typed(&import("it's </script>")).contains("</script"));
    assert_eq!(
      typed(&page.clone().or_null()),
      "import('./bindings/Page').Page | null"
    );
    assert_eq!(
      typed(&Ty::array(page.clone())),
      "import('./bindings/Page').Page[]"
    );
    assert_eq!(
      typed(&Ty::function(std::vec![(ident("page"), page)], Ty::Void)),
      "(page: import('./bindings/Page').Page) => void"
    );
  }

  #[test]
  fn a_type_query_prints_typeof_and_its_name_ungrouped() {
    // Test: `TypeofGlobalThis` prints `typeof globalThis` and `TypeofClass(AbortSignal)` `typeof AbortSignal`; each
    // prints ungrouped as a union member, an array element, a readonly array element, a parameter and a type argument.
    // Justification: a type query is a primary type, so `typeof C[]` is an array of the class and `typeof C | null`
    // a union with it; a group would be noise, and a missing `typeof` would name the instance type, not the class.
    type Ty = crate::domain::ts_module::types::TsType;
    let ident = |text: &str| crate::domain::js_literal::js_ident::JsIdent::new(text).unwrap();
    for (ty, text) in [
      (Ty::TypeofGlobalThis, "typeof globalThis"),
      (
        Ty::TypeofClass(crate::domain::ts_module::dom_interface::DomInterface::Lib(
          crate::domain::ts_module::lib_class::LibClass::AbortSignal,
        )),
        "typeof AbortSignal",
      ),
    ] {
      assert_eq!(typed(&ty), text);
      assert_eq!(typed(&ty.clone().or_null()), std::format!("{text} | null"));
      assert_eq!(typed(&Ty::array(ty.clone())), std::format!("{text}[]"));
      assert_eq!(
        typed(&Ty::readonly_array(ty.clone())),
        std::format!("readonly {text}[]")
      );
      assert_eq!(
        typed(&Ty::function(
          std::vec![(ident("of"), ty.clone())],
          Ty::Void
        )),
        std::format!("(of: {text}) => void")
      );
      assert_eq!(
        typed(&Ty::record(ty)),
        std::format!("Record< string, {text}>")
      );
    }
  }
}
