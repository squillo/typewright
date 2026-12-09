//! `TsRsType`: a type as ts-rs spells it, read from ts-rs's own declaration text, in a closed grammar.
//!
//! ts-rs's API gives a declaration as text (`TS::decl`, such as
//! `type Page = { items: Array<Item>, next: number | null, };`), so the agreement check reads that text back into
//! this value and compares values, never strings. The grammar is the part of ts-rs's output a serde data model can
//! need, and nothing more:
//!
//! | Text | Value |
//! |---|---|
//! | a name (`string`, `number`, `bigint`, `null`, `Item`) | `Name` |
//! | a string literal (`"Idle"`) | `Literal` |
//! | `N<A, B>` (`Array<T>`, `Record<symbol, never>`) | `Generic` |
//! | `{ a: T, "b-c"?: U, }` | `Object`, each member's key, whether it has `?`, and its type, in order |
//! | `{ [key in K]: V }` and `{ [key in K]?: V }` | `Index` |
//! | `A \| B \| C` | `Union`, its members in order (a union of one member is that member) |
//!
//! Whitespace and block comments (`/** … */`, which ts-rs writes for documented fields) are skipped. Anything
//! else, a generic declaration (`type N<T> = …`), a tuple, an intersection, parentheses, a string escape other
//! than `\"` and `\\`, is refused (`TsRsError::Unreadable`, with the byte where reading stopped), never guessed.
//!
//! `Display` writes a value back in ts-rs's spelling, for the refusal messages.
//!
//! Revision History
//! - 2026-12-09T03:27:05Z @AI(typewright-v1 ts-rs integration, on the owner's ruling "Build option A (Recommended)"): NEW.

/// A type in ts-rs's spelling.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TsRsType {
  /// A keyword type or a declared type, by name.
  Name(std::string::String),
  /// A string literal type, by its text.
  Literal(std::string::String),
  /// A generic type applied to its arguments, in order.
  Generic(std::string::String, std::vec::Vec<TsRsType>),
  /// An object type: each member's key, whether it is optional (`?`), and its type, in order.
  Object(std::vec::Vec<(std::string::String, bool, TsRsType)>),
  /// An index signature `{ [key in K]: V }`: whether it is optional (`?`), the key type and the value type.
  Index(bool, std::boxed::Box<TsRsType>, std::boxed::Box<TsRsType>),
  /// A union of two or more members, in order.
  Union(std::vec::Vec<TsRsType>),
}

impl TsRsType {
  /// The name and type of the declaration `text`, written `type Name = T;`; refused outside the closed grammar.
  ///
  /// ```
  /// type T = typewright::domain::data_model::ts_rs_type::TsRsType;
  /// let (name, ty) = T::declaration("type Page = { items: Array<string>, };")?;
  /// std::assert_eq!(name, "Page");
  /// std::assert_eq!(ty.to_string(), "{ items: Array<string> }");
  /// # std::result::Result::Ok::<(), typewright::error::ts_rs_error::TsRsError>(())
  /// ```
  pub fn declaration(
    text: &str,
  ) -> std::result::Result<(std::string::String, TsRsType), crate::error::ts_rs_error::TsRsError>
  {
    let mut at = 0;
    if TsRsType::ident(text, &mut at)? != "type" {
      return TsRsType::refused(text, 0);
    }
    let name = TsRsType::ident(text, &mut at)?;
    TsRsType::expect(text, &mut at, '=')?;
    let ty = TsRsType::union(text, &mut at)?;
    TsRsType::expect(text, &mut at, ';')?;
    if TsRsType::peek(text, &mut at).is_some() {
      return TsRsType::refused(text, at);
    }
    std::result::Result::Ok((name, ty))
  }

  /// `Unreadable` for `text`, stopped at `at`.
  fn refused<T>(
    text: &str,
    at: usize,
  ) -> std::result::Result<T, crate::error::ts_rs_error::TsRsError> {
    std::result::Result::Err(crate::error::ts_rs_error::TsRsError::Unreadable {
      text: std::string::String::from(text),
      at,
    })
  }

  /// The next character after whitespace and block comments, with `at` moved to it; `None` at the end.
  fn peek(text: &str, at: &mut usize) -> std::option::Option<char> {
    loop {
      let rest = &text[*at..];
      let trimmed = rest.trim_start();
      *at += rest.len() - trimmed.len();
      match trimmed
        .strip_prefix("/*")
        .and_then(|comment| comment.find("*/"))
      {
        std::option::Option::Some(end) => *at += end + 4,
        std::option::Option::None => return trimmed.chars().next(),
      }
    }
  }

  /// Takes the character `wanted`, or refuses.
  fn expect(
    text: &str,
    at: &mut usize,
    wanted: char,
  ) -> std::result::Result<(), crate::error::ts_rs_error::TsRsError> {
    if TsRsType::peek(text, at) == std::option::Option::Some(wanted) {
      *at += wanted.len_utf8();
      std::result::Result::Ok(())
    } else {
      TsRsType::refused(text, *at)
    }
  }

  /// Takes an identifier, or refuses.
  fn ident(
    text: &str,
    at: &mut usize,
  ) -> std::result::Result<std::string::String, crate::error::ts_rs_error::TsRsError> {
    TsRsType::peek(text, at);
    let start = *at;
    let length = text[start..]
      .char_indices()
      .find(|(index, c)| {
        !(c.is_ascii_alphabetic() || *c == '_' || *c == '$' || (*index > 0 && c.is_ascii_digit()))
      })
      .map_or(text.len() - start, |(index, _)| index);
    if length == 0 {
      return TsRsType::refused(text, start);
    }
    *at += length;
    std::result::Result::Ok(std::string::String::from(&text[start..*at]))
  }

  /// Takes a string literal, `"…"` with `\"` and `\\` as its only escapes, or refuses.
  fn literal(
    text: &str,
    at: &mut usize,
  ) -> std::result::Result<std::string::String, crate::error::ts_rs_error::TsRsError> {
    TsRsType::expect(text, at, '"')?;
    let mut value = std::string::String::new();
    let mut chars = text[*at..].char_indices();
    while let std::option::Option::Some((index, c)) = chars.next() {
      match c {
        '"' => {
          *at += index + 1;
          return std::result::Result::Ok(value);
        }
        '\\' => match chars.next() {
          std::option::Option::Some((_, escaped @ ('"' | '\\'))) => value.push(escaped),
          _ => return TsRsType::refused(text, *at + index),
        },
        other => value.push(other),
      }
    }
    TsRsType::refused(text, text.len())
  }

  /// A union of one or more members.
  fn union(
    text: &str,
    at: &mut usize,
  ) -> std::result::Result<TsRsType, crate::error::ts_rs_error::TsRsError> {
    let mut members = std::vec![TsRsType::member(text, at)?];
    while TsRsType::peek(text, at) == std::option::Option::Some('|') {
      *at += 1;
      members.push(TsRsType::member(text, at)?);
    }
    std::result::Result::Ok(match members.len() {
      1 => members.remove(0),
      _ => TsRsType::Union(members),
    })
  }

  /// One member of a union: a literal, an object or index signature, or a name with its arguments.
  fn member(
    text: &str,
    at: &mut usize,
  ) -> std::result::Result<TsRsType, crate::error::ts_rs_error::TsRsError> {
    match TsRsType::peek(text, at) {
      std::option::Option::Some('"') => TsRsType::literal(text, at).map(TsRsType::Literal),
      std::option::Option::Some('{') => TsRsType::object(text, at),
      _ => {
        let name = TsRsType::ident(text, at)?;
        if TsRsType::peek(text, at) != std::option::Option::Some('<') {
          return std::result::Result::Ok(TsRsType::Name(name));
        }
        *at += 1;
        let mut arguments = std::vec![TsRsType::union(text, at)?];
        while TsRsType::peek(text, at) == std::option::Option::Some(',') {
          *at += 1;
          arguments.push(TsRsType::union(text, at)?);
        }
        TsRsType::expect(text, at, '>')?;
        std::result::Result::Ok(TsRsType::Generic(name, arguments))
      }
    }
  }

  /// An object type or an index signature, from its `{`.
  fn object(
    text: &str,
    at: &mut usize,
  ) -> std::result::Result<TsRsType, crate::error::ts_rs_error::TsRsError> {
    TsRsType::expect(text, at, '{')?;
    if TsRsType::peek(text, at) == std::option::Option::Some('[') {
      *at += 1;
      TsRsType::ident(text, at)?;
      if TsRsType::ident(text, at)? != "in" {
        return TsRsType::refused(text, *at);
      }
      let key = TsRsType::union(text, at)?;
      TsRsType::expect(text, at, ']')?;
      let optional = TsRsType::optional(text, at);
      TsRsType::expect(text, at, ':')?;
      let value = TsRsType::union(text, at)?;
      TsRsType::expect(text, at, '}')?;
      return std::result::Result::Ok(TsRsType::Index(
        optional,
        std::boxed::Box::new(key),
        std::boxed::Box::new(value),
      ));
    }
    let mut members = std::vec::Vec::new();
    while TsRsType::peek(text, at) != std::option::Option::Some('}') {
      let key = match TsRsType::peek(text, at) {
        std::option::Option::Some('"') => TsRsType::literal(text, at)?,
        _ => TsRsType::ident(text, at)?,
      };
      let optional = TsRsType::optional(text, at);
      TsRsType::expect(text, at, ':')?;
      members.push((key, optional, TsRsType::union(text, at)?));
      if TsRsType::peek(text, at) == std::option::Option::Some(',') {
        *at += 1;
      } else {
        break;
      }
    }
    TsRsType::expect(text, at, '}')?;
    std::result::Result::Ok(TsRsType::Object(members))
  }

  /// Takes a `?`, if there is one.
  fn optional(text: &str, at: &mut usize) -> bool {
    let found = TsRsType::peek(text, at) == std::option::Option::Some('?');
    if found {
      *at += 1;
    }
    found
  }
}

impl std::fmt::Display for TsRsType {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    let quoted =
      |text: &str| std::format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""));
    match self {
      TsRsType::Name(name) => f.write_str(name),
      TsRsType::Literal(text) => f.write_str(&quoted(text)),
      TsRsType::Generic(name, arguments) => {
        let arguments: std::vec::Vec<std::string::String> = arguments
          .iter()
          .map(std::string::ToString::to_string)
          .collect();
        write!(f, "{name}<{}>", arguments.join(", "))
      }
      TsRsType::Object(members) => {
        let members: std::vec::Vec<std::string::String> = members
          .iter()
          .map(|(key, optional, ty)| {
            let plain = key.chars().enumerate().all(|(index, c)| {
              c.is_ascii_alphabetic() || c == '_' || c == '$' || (index > 0 && c.is_ascii_digit())
            }) && !key.is_empty();
            let key = if plain { key.clone() } else { quoted(key) };
            std::format!("{key}{}: {ty}", if *optional { "?" } else { "" })
          })
          .collect();
        match members.is_empty() {
          true => f.write_str("{ }"),
          false => write!(f, "{{ {} }}", members.join(", ")),
        }
      }
      TsRsType::Index(optional, key, value) => write!(
        f,
        "{{ [key in {key}]{}: {value} }}",
        if *optional { "?" } else { "" }
      ),
      TsRsType::Union(members) => {
        let members: std::vec::Vec<std::string::String> = members
          .iter()
          .map(std::string::ToString::to_string)
          .collect();
        f.write_str(&members.join(" | "))
      }
    }
  }
}

#[cfg(test)]
mod tests {
  type T = super::TsRsType;

  fn name(text: &str) -> T {
    T::Name(std::string::String::from(text))
  }

  fn member(key: &str, optional: bool, ty: T) -> (std::string::String, bool, T) {
    (std::string::String::from(key), optional, ty)
  }

  /// The type of `type X = <ty>;`.
  fn read(ty: &str) -> std::result::Result<T, crate::error::ts_rs_error::TsRsError> {
    T::declaration(&std::format!("type X = {ty};")).map(|(_, ty)| ty)
  }

  #[test]
  fn every_form_ts_rs_writes_for_a_serde_model_is_read()
  -> std::result::Result<(), crate::error::ts_rs_error::TsRsError> {
    // Test: the text ts-rs 12 wrote for a record with every field form (probed from `TS::decl`) reads as the value
    // of its parts: names, `Array<…>`, a nullable union, an index signature, a quoted key, an optional member, a
    // nested array, and `{ Ok : T } | { Err : E }` with ts-rs's space before the colon.
    // Justification: the agreement check compares these values; a form misread here would agree with a wrong
    // serde type or refuse a right one.
    let (named, ty) = T::declaration(
      "type Page = { items: Array<Item>, nextPage: number | null, total: bigint, tags: { [key in string]: number }, \
       state: State, \"my-x\": boolean, o?: string, nested: Array<Array<string> | null>, r: { Ok : number } | { Err \
       : string }, };",
    )?;
    std::assert_eq!(named, "Page");
    let array = |of: T| T::Generic(std::string::String::from("Array"), std::vec![of]);
    std::assert_eq!(
      ty,
      T::Object(std::vec![
        member("items", false, array(name("Item"))),
        member(
          "nextPage",
          false,
          T::Union(std::vec![name("number"), name("null")])
        ),
        member("total", false, name("bigint")),
        member(
          "tags",
          false,
          T::Index(
            false,
            std::boxed::Box::new(name("string")),
            std::boxed::Box::new(name("number"))
          )
        ),
        member("state", false, name("State")),
        member("my-x", false, name("boolean")),
        member("o", true, name("string")),
        member(
          "nested",
          false,
          array(T::Union(std::vec![array(name("string")), name("null")]))
        ),
        member(
          "r",
          false,
          T::Union(std::vec![
            T::Object(std::vec![member("Ok", false, name("number"))]),
            T::Object(std::vec![member("Err", false, name("string"))]),
          ])
        ),
      ])
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn an_enum_an_alias_an_empty_record_and_an_optional_index_are_read()
  -> std::result::Result<(), crate::error::ts_rs_error::TsRsError> {
    // Test: an externally tagged enum's text (a literal, a struct variant with no trailing comma after its one
    // member, a newtype variant), `Record<symbol, never>`, `{ [key in string]?: T }`, an escaped literal, a
    // documented field (`/** … */`) and an empty object read as their values.
    // Justification: these are the other forms ts-rs writes for a serde model; the comment is how ts-rs prints a
    // field's documentation, which says nothing about the wire.
    std::assert_eq!(
      read("\"Idle\" | { \"Failed\": { reason: string | null, } } | { \"Code\": number }")?,
      T::Union(std::vec![
        T::Literal(std::string::String::from("Idle")),
        T::Object(std::vec![member(
          "Failed",
          false,
          T::Object(std::vec![member(
            "reason",
            false,
            T::Union(std::vec![name("string"), name("null")])
          )])
        )]),
        T::Object(std::vec![member("Code", false, name("number"))]),
      ])
    );
    std::assert_eq!(
      read("Record<symbol, never>")?,
      T::Generic(
        std::string::String::from("Record"),
        std::vec![name("symbol"), name("never")]
      )
    );
    std::assert_eq!(
      read("{ [key in string]?: number }")?,
      T::Index(
        true,
        std::boxed::Box::new(name("string")),
        std::boxed::Box::new(name("number"))
      )
    );
    std::assert_eq!(
      read("\"a\\\"b\\\\c\"")?,
      T::Literal(std::string::String::from("a\"b\\c"))
    );
    std::assert_eq!(
      read("{ /**\n * The count.\n */\ncount: number, }")?,
      T::Object(std::vec![member("count", false, name("number"))])
    );
    std::assert_eq!(read("{ }")?, T::Object(std::vec::Vec::new()));
    std::result::Result::Ok(())
  }

  #[test]
  fn text_outside_the_grammar_is_refused_where_reading_stopped() {
    // Test: a generic declaration, a tuple, an intersection, parentheses, an unknown escape, an unclosed literal,
    // a missing `;`, text after the `;`, a declaration that is not `type`, an index signature without `in`, an
    // empty union member, an unclosed argument list and two members without a comma are refused, each at the byte
    // where reading stopped.
    // Justification: the check compares only what it can read exactly; a declaration it half-read would agree
    // by accident.
    let cases = [
      ("type X<T> = T;", 6),
      ("type X = [number, string];", 9),
      ("type X = A & B;", 11),
      ("type X = (A);", 9),
      ("type X = \"a\\nb\";", 11),
      ("type X = \"ab;", 13),
      ("type X = A", 10),
      ("type X = A; B", 12),
      ("interface X {}", 0),
      ("type X = { [key of string]: A };", 18),
      ("type X = A | ;", 13),
      ("type X = Array<A;", 16),
      ("type X = { a: A b: B };", 16),
    ];
    for (text, at) in cases {
      std::assert_eq!(
        T::declaration(text),
        std::result::Result::Err(crate::error::ts_rs_error::TsRsError::Unreadable {
          text: std::string::String::from(text),
          at
        }),
        "{text}"
      );
    }
  }

  #[test]
  fn a_value_is_written_back_in_ts_rs_spelling()
  -> std::result::Result<(), crate::error::ts_rs_error::TsRsError> {
    // Test: each form reads and writes back as ts-rs spells it, with a key quoted only when it is not a name, an
    // optional `?` kept, and a quote or backslash in a literal escaped.
    // Justification: a refusal message quotes both sides in this spelling; a message that misquoted a key or
    // dropped a `?` would point the reader at the wrong difference.
    for text in [
      "{ items: Array<Item>, \"my-x\"?: boolean, a1: \"x\\\"y\" }",
      "{ [key in string]?: number | null }",
      "{ [key in string]: Record<symbol, never> }",
      "\"Idle\" | { \"1a\": number }",
      "{ }",
    ] {
      std::assert_eq!(read(text)?.to_string(), text);
    }
    std::result::Result::Ok(())
  }
}
