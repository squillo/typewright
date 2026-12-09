//! `TsRsAgreement`: the check that ts-rs's declarations say what the serde trace says, before a program imports them.
//!
//! The serde trace is the source of truth for the wire (the owner's ruling "Trace its serde impl"): the decoder is
//! built from it, so a value that reaches the program has the trace's shape. ts-rs reads the same Rust type through
//! its own derive and `#[ts(…)]` attributes, which serde never sees. An import is printed only when the two agree on
//! every name, every field, every optionality, every enum tag and every element and number type, and on which types
//! are declared at all. A disagreement is a refusal (`TsRsError`), at build time.
//!
//! How they are compared: each declaration of the trace is written as the one ts-rs spelling that says the same
//! wire (`TsRsAgreement::expected`), ts-rs's declaration text is read (`TsRsType::declaration`), and the two values
//! must be equal; the first place they differ is named in the refusal. The closed mapping of spellings that
//! legitimately differ between typewright's own declarations and ts-rs's (anything outside it is a disagreement):
//!
//! | Serde trace (data model) | typewright declares | ts-rs must write |
//! |---|---|---|
//! | `bool` | `boolean` | `boolean` |
//! | `String` | `string` | `string` |
//! | `u8` to `u32`, `i8` to `i32`, `f32`, `f64` | `number` | `number` |
//! | `u64`, `i64` | `number` | `number`: ts-rs's large-integer setting must be `number` (`TS_RS_LARGE_INT=number`, `Config::with_large_int`). Its default, `bigint`, is refused: serde_json writes the value as a JSON number and `JSON.parse` reads a `number`, never a `bigint` |
//! | `Option<T>` | `T \| null` | `T \| null`, a required member: `#[ts(optional)]` (`a?: T`) is refused, since serde writes `null` |
//! | `Vec<T>`, a set | `T[]` | `Array<T>` |
//! | a map keyed by strings | `Record<string, T>` | `{ [key in string]: T }`; the optional form `{ [key in string]?: T }` is refused |
//! | `Result<T, E>` | `{ Ok: T } \| { Err: E }` | `{ Ok: T } \| { Err: E }` |
//! | a struct or enum, by name | its name | the same name |
//! | a struct with named fields | `interface N { a: T; }` | `type N = { a: T, };`, the same keys in the same order |
//! | a struct with no fields | `interface N {}` | `type N = Record<symbol, never>;` |
//! | an enum, externally tagged | `'Unit' \| { Tag: T } \| { Tag: { a: T } }` | `"Unit" \| { "Tag": T } \| { "Tag": { a: T, } }`, the same variants in the same order |
//! | a newtype struct | `type N = T;` | `type N = T;` |
//!
//! Quoting (`'a'` or `"a"`, `"key"` or `key`), trailing commas, whitespace and documentation comments are spelling,
//! not type, and are read away. Every type the serde trace declares must be among ts-rs's, and every type ts-rs
//! reaches from the root must be among the trace's, under one name.
//!
//! Revision History
//! - 2026-12-09T03:27:05Z @AI(typewright-v1 ts-rs integration, on the owner's ruling "Build option A (Recommended)"): NEW.

/// The agreement check of ts-rs's declarations with a serde trace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TsRsAgreement;

impl TsRsAgreement {
  /// Refused unless `ts_rs`, ts-rs's declaration texts of every type the root reaches (`TS::decl`), declare exactly
  /// the types `serde` declares, each one as the closed mapping says.
  ///
  /// ```
  /// type DataType = typewright::domain::data_model::data_type::DataType;
  /// let name = typewright::domain::ts_module::type_name::TypeName::new(
  ///   typewright::domain::js_literal::js_ident::JsIdent::new("Page")?,
  /// )?;
  /// let field = typewright::domain::data_model::data_field::DataField::new(
  ///   typewright::domain::ts_module::member_name::MemberName::new("total")?,
  ///   DataType::Scalar(typewright::domain::data_model::scalar::Scalar::U64),
  /// );
  /// let serde = [typewright::domain::data_model::data_decl::DataDecl::new(
  ///   name,
  ///   typewright::domain::data_model::data_shape::DataShape::Record(std::vec![field]),
  /// )];
  /// let agree = typewright::domain::data_model::ts_rs_agreement::TsRsAgreement::check;
  /// std::assert!(agree(&serde, &[std::string::String::from("type Page = { total: number, };")]).is_ok());
  /// std::assert!(agree(&serde, &[std::string::String::from("type Page = { total: bigint, };")]).is_err());
  /// # std::result::Result::Ok::<(), std::boxed::Box<dyn std::error::Error>>(())
  /// ```
  pub fn check(
    serde: &[crate::domain::data_model::data_decl::DataDecl],
    ts_rs: &[std::string::String],
  ) -> std::result::Result<(), crate::error::ts_rs_error::TsRsError> {
    let mut read = std::vec::Vec::with_capacity(ts_rs.len());
    for text in ts_rs {
      read.push(crate::domain::data_model::ts_rs_type::TsRsType::declaration(text)?);
    }
    for decl in serde {
      let name = decl.name.ident().as_str();
      let (_, written) = read
        .iter()
        .find(|(declared, _)| declared == name)
        .ok_or_else(|| crate::error::ts_rs_error::TsRsError::Missing {
          rust: std::string::String::from(name),
        })?;
      TsRsAgreement::compare(name, name, written, &TsRsAgreement::shape(&decl.shape))?;
    }
    match read.iter().find(|(declared, _)| {
      !serde
        .iter()
        .any(|decl| decl.name.ident().as_str() == declared)
    }) {
      std::option::Option::Some((declared, _)) => {
        std::result::Result::Err(crate::error::ts_rs_error::TsRsError::Unshared {
          ts_rs: declared.clone(),
        })
      }
      std::option::Option::None => std::result::Result::Ok(()),
    }
  }

  /// The one ts-rs spelling of `ty`'s wire, by the closed mapping.
  pub fn expected(
    ty: &crate::domain::data_model::data_type::DataType,
  ) -> crate::domain::data_model::ts_rs_type::TsRsType {
    type T = crate::domain::data_model::ts_rs_type::TsRsType;
    type D = crate::domain::data_model::data_type::DataType;
    let name = |text: &str| T::Name(std::string::String::from(text));
    match ty {
      D::Scalar(crate::domain::data_model::scalar::Scalar::Bool) => name("boolean"),
      D::Scalar(crate::domain::data_model::scalar::Scalar::Str) => name("string"),
      D::Scalar(_) => name("number"),
      D::Option(of) => TsRsAgreement::union(std::vec![TsRsAgreement::expected(of), name("null")]),
      D::List(of) => T::Generic(
        std::string::String::from("Array"),
        std::vec![TsRsAgreement::expected(of)],
      ),
      D::Map(of) => T::Index(
        false,
        std::boxed::Box::new(name("string")),
        std::boxed::Box::new(TsRsAgreement::expected(of)),
      ),
      D::Result(ok, err) => TsRsAgreement::union(std::vec![
        TsRsAgreement::tagged("Ok", TsRsAgreement::expected(ok)),
        TsRsAgreement::tagged("Err", TsRsAgreement::expected(err)),
      ]),
      D::Named(named) => name(named.ident().as_str()),
      D::OneOf(texts) => TsRsAgreement::union(texts.iter().cloned().map(T::Literal).collect()),
    }
  }

  /// The one ts-rs spelling of a declaration of shape `shape`, by the closed mapping.
  fn shape(
    shape: &crate::domain::data_model::data_shape::DataShape,
  ) -> crate::domain::data_model::ts_rs_type::TsRsType {
    type V = crate::domain::data_model::data_variant::DataVariant;
    type T = crate::domain::data_model::ts_rs_type::TsRsType;
    match shape {
      crate::domain::data_model::data_shape::DataShape::Record(fields) => {
        TsRsAgreement::record(fields)
      }
      crate::domain::data_model::data_shape::DataShape::Enum(variants) => TsRsAgreement::union(
        variants
          .iter()
          .map(|variant| match variant {
            V::Unit(text) => T::Literal(text.clone()),
            V::Newtype(tag, payload) => {
              TsRsAgreement::tagged(tag.as_str(), TsRsAgreement::expected(payload))
            }
            V::Struct(tag, fields) => {
              TsRsAgreement::tagged(tag.as_str(), TsRsAgreement::record(fields))
            }
          })
          .collect(),
      ),
      crate::domain::data_model::data_shape::DataShape::Alias(ty) => TsRsAgreement::expected(ty),
    }
  }

  /// The object of `fields`, in order; `Record<symbol, never>` when there are none.
  fn record(
    fields: &[crate::domain::data_model::data_field::DataField],
  ) -> crate::domain::data_model::ts_rs_type::TsRsType {
    type T = crate::domain::data_model::ts_rs_type::TsRsType;
    if fields.is_empty() {
      return T::Generic(
        std::string::String::from("Record"),
        std::vec![
          T::Name(std::string::String::from("symbol")),
          T::Name(std::string::String::from("never")),
        ],
      );
    }
    T::Object(
      fields
        .iter()
        .map(|field| {
          (
            std::string::String::from(field.name.as_str()),
            false,
            TsRsAgreement::expected(&field.ty),
          )
        })
        .collect(),
    )
  }

  /// `{ tag: payload }`.
  fn tagged(
    tag: &str,
    payload: crate::domain::data_model::ts_rs_type::TsRsType,
  ) -> crate::domain::data_model::ts_rs_type::TsRsType {
    crate::domain::data_model::ts_rs_type::TsRsType::Object(std::vec![(
      std::string::String::from(tag),
      false,
      payload
    )])
  }

  /// The union of `members`, flattened as ts-rs's text reads (a member that is a union adds its members); one
  /// member is itself.
  fn union(
    members: std::vec::Vec<crate::domain::data_model::ts_rs_type::TsRsType>,
  ) -> crate::domain::data_model::ts_rs_type::TsRsType {
    type T = crate::domain::data_model::ts_rs_type::TsRsType;
    let mut flat = std::vec::Vec::with_capacity(members.len());
    for member in members {
      match member {
        T::Union(inner) => flat.extend(inner),
        other => flat.push(other),
      }
    }
    match flat.len() {
      1 => flat.remove(0),
      _ => T::Union(flat),
    }
  }

  /// Refused at the first place under `at` where `written` (ts-rs's) differs from `needed` (the trace's).
  fn compare(
    rust: &str,
    at: &str,
    written: &crate::domain::data_model::ts_rs_type::TsRsType,
    needed: &crate::domain::data_model::ts_rs_type::TsRsType,
  ) -> std::result::Result<(), crate::error::ts_rs_error::TsRsError> {
    type T = crate::domain::data_model::ts_rs_type::TsRsType;
    let differs = |at: &str, written: std::string::String, needed: std::string::String| {
      std::result::Result::Err(crate::error::ts_rs_error::TsRsError::Disagrees {
        rust: std::string::String::from(rust),
        at: std::string::String::from(at),
        ts_rs: written,
        serde: needed,
      })
    };
    match (written, needed) {
      _ if written == needed => std::result::Result::Ok(()),
      (T::Object(left), T::Object(right)) if left.len() == right.len() => {
        for ((key, optional, ty), (wanted, wanted_optional, wanted_ty)) in left.iter().zip(right) {
          let place = std::format!("{at}.{wanted}");
          if key != wanted || optional != wanted_optional {
            return differs(
              &place,
              T::Object(std::vec![(key.clone(), *optional, ty.clone())]).to_string(),
              T::Object(std::vec![(
                wanted.clone(),
                *wanted_optional,
                wanted_ty.clone()
              )])
              .to_string(),
            );
          }
          TsRsAgreement::compare(rust, &place, ty, wanted_ty)?;
        }
        std::result::Result::Ok(())
      }
      (T::Union(left), T::Union(right)) if left.len() == right.len() => {
        for (index, (member, wanted)) in left.iter().zip(right).enumerate() {
          TsRsAgreement::compare(rust, &std::format!("{at}|{index}"), member, wanted)?;
        }
        std::result::Result::Ok(())
      }
      (T::Generic(name, left), T::Generic(wanted, right))
        if name == wanted && left.len() == right.len() =>
      {
        for (index, (argument, wanted)) in left.iter().zip(right).enumerate() {
          TsRsAgreement::compare(rust, &std::format!("{at}<{index}>"), argument, wanted)?;
        }
        std::result::Result::Ok(())
      }
      (T::Index(optional, key, value), T::Index(wanted_optional, wanted_key, wanted_value))
        if optional == wanted_optional && key == wanted_key =>
      {
        TsRsAgreement::compare(rust, &std::format!("{at}[{key}]"), value, wanted_value)
      }
      _ => differs(at, written.to_string(), needed.to_string()),
    }
  }
}

#[cfg(test)]
mod tests {
  type A = super::TsRsAgreement;
  type D = crate::domain::data_model::data_type::DataType;
  type S = crate::domain::data_model::scalar::Scalar;
  type V = crate::domain::data_model::data_variant::DataVariant;
  type E = crate::error::ts_rs_error::TsRsError;
  type T = crate::domain::data_model::ts_rs_type::TsRsType;
  type Decl = crate::domain::data_model::data_decl::DataDecl;
  type Field = crate::domain::data_model::data_field::DataField;

  fn type_name(text: &str) -> crate::domain::ts_module::type_name::TypeName {
    crate::domain::ts_module::type_name::TypeName::new(
      crate::domain::js_literal::js_ident::JsIdent::new(text).expect("an identifier"),
    )
    .expect("a type name")
  }

  fn member(text: &str) -> crate::domain::ts_module::member_name::MemberName {
    crate::domain::ts_module::member_name::MemberName::new(text).expect("a member name")
  }

  fn field(name: &str, ty: D) -> Field {
    Field::new(member(name), ty)
  }

  fn record(name: &str, fields: std::vec::Vec<Field>) -> Decl {
    Decl::new(
      type_name(name),
      crate::domain::data_model::data_shape::DataShape::Record(fields),
    )
  }

  fn text(value: &str) -> std::string::String {
    std::string::String::from(value)
  }

  /// The serde trace of a page holding every field form, and the enum, records and alias it names.
  fn model() -> std::vec::Vec<Decl> {
    std::vec![
      record(
        "Page",
        std::vec![
          field("items", D::list(D::Named(type_name("Item")))),
          field("nextPage", D::option(D::Scalar(S::U8))),
          field("total", D::Scalar(S::U64)),
          field("tags", D::map(D::Scalar(S::F64))),
          field("state", D::Named(type_name("State"))),
          field("myX", D::Scalar(S::Bool)),
          field("nested", D::list(D::option(D::list(D::Scalar(S::Str))))),
          field("r", D::result(D::Scalar(S::I32), D::Scalar(S::Str))),
          field("level", D::OneOf(std::vec![text("low"), text("high")])),
          field("maybe", D::option(D::Named(type_name("State")))),
        ],
      ),
      record("Item", std::vec![field("name", D::Scalar(S::Str))]),
      Decl::new(
        type_name("State"),
        crate::domain::data_model::data_shape::DataShape::Enum(std::vec![
          V::Unit(text("Idle")),
          V::Struct(
            member("Failed"),
            std::vec![field("reason", D::option(D::Scalar(S::Str)))]
          ),
          V::Newtype(member("Code"), D::Scalar(S::I16)),
        ]),
      ),
      record("Empty", std::vec::Vec::new()),
      Decl::new(
        type_name("Names"),
        crate::domain::data_model::data_shape::DataShape::Alias(D::list(D::Scalar(S::Str))),
      ),
    ]
  }

  /// ts-rs's texts for `model()`, as ts-rs 12 writes them with the large-integer setting `number`.
  fn written() -> std::vec::Vec<std::string::String> {
    std::vec![
      text(
        "type Page = { items: Array<Item>, nextPage: number | null, total: number, tags: { [key in string]: number \
         }, state: State, \"myX\": boolean, nested: Array<Array<string> | null>, r: { Ok : number } | { Err : string \
         }, level: \"low\" | \"high\", maybe: State | null, };"
      ),
      text("type Item = { name: string, };"),
      text(
        "type State = \"Idle\" | { \"Failed\": { reason: string | null, } } | { \"Code\": number };"
      ),
      text("type Empty = Record<symbol, never>;"),
      text("type Names = Array<string>;"),
    ]
  }

  /// `written()` with `from` replaced by `to` in its text number `index`.
  fn edited(index: usize, from: &str, to: &str) -> std::vec::Vec<std::string::String> {
    let mut texts = written();
    std::assert!(texts[index].contains(from), "{from}");
    texts[index] = texts[index].replacen(from, to, 1);
    texts
  }

  fn disagrees(rust: &str, at: &str, ts_rs: &str, serde: &str) -> std::result::Result<(), E> {
    std::result::Result::Err(E::Disagrees {
      rust: text(rust),
      at: text(at),
      ts_rs: text(ts_rs),
      serde: text(serde),
    })
  }

  #[test]
  fn ts_rs_texts_that_say_the_trace_s_wire_agree() {
    // Test: ts-rs's texts for a page of every field form, an enum of every variant form, an empty record and an
    // alias agree with the trace that declares them, in any order of the texts.
    // Justification: the closed mapping's rows; a check that refused these would make the integration unusable
    // for the forms the data model has.
    std::assert_eq!(A::check(&model(), &written()), std::result::Result::Ok(()));
    let mut reversed = written();
    reversed.reverse();
    std::assert_eq!(A::check(&model(), &reversed), std::result::Result::Ok(()));
  }

  #[test]
  fn each_place_ts_rs_and_serde_differ_is_refused_and_named() {
    // Test: a renamed field, an optional field, a bigint (ts-rs's default large integer), an optional index
    // signature, a swapped union order, a lowercase result tag, a wrong element type, a missing null, a wrong map
    // value, an extra field, a renamed variant tag, a struct variant's field type, a missing variant, an alias of
    // another element, another generic, an empty object for an empty record and a named type for a string are each
    // refused at the place they differ, quoting both sides.
    // Justification: the owner's ruling: any disagreement of field names, optionality, enum tagging, element and
    // number types is a build error, so no program imports a ts-rs type that lies about the wire.
    let cases = [
      (
        edited(0, "total: number", "count: number"),
        disagrees(
          "Page",
          "Page.total",
          "{ count: number }",
          "{ total: number }",
        ),
      ),
      (
        edited(0, "\"myX\": boolean", "\"myX\"?: boolean"),
        disagrees("Page", "Page.myX", "{ myX?: boolean }", "{ myX: boolean }"),
      ),
      (
        edited(0, "total: number", "total: bigint"),
        disagrees("Page", "Page.total", "bigint", "number"),
      ),
      (
        edited(
          0,
          "{ [key in string]: number }",
          "{ [key in string]?: number }",
        ),
        disagrees(
          "Page",
          "Page.tags",
          "{ [key in string]?: number }",
          "{ [key in string]: number }",
        ),
      ),
      (
        edited(0, "\"low\" | \"high\"", "\"high\" | \"low\""),
        disagrees("Page", "Page.level|0", "\"high\"", "\"low\""),
      ),
      (
        edited(0, "{ Ok : number }", "{ ok : number }"),
        disagrees("Page", "Page.r|0.Ok", "{ ok: number }", "{ Ok: number }"),
      ),
      (
        edited(
          0,
          "Array<Array<string> | null>",
          "Array<Array<number> | null>",
        ),
        disagrees("Page", "Page.nested<0>|0<0>", "number", "string"),
      ),
      (
        edited(0, "nextPage: number | null", "nextPage: number"),
        disagrees("Page", "Page.nextPage", "number", "number | null"),
      ),
      (
        edited(
          0,
          "tags: { [key in string]: number }",
          "tags: { [key in string]: string }",
        ),
        disagrees("Page", "Page.tags[string]", "string", "number"),
      ),
      (
        edited(1, "name: string, ", "name: string, extra: number, "),
        disagrees(
          "Item",
          "Item",
          "{ name: string, extra: number }",
          "{ name: string }",
        ),
      ),
      (
        edited(2, "\"Failed\"", "\"failed\""),
        disagrees(
          "State",
          "State|1.Failed",
          "{ failed: { reason: string | null } }",
          "{ Failed: { reason: string | null } }",
        ),
      ),
      (
        edited(2, "reason: string | null", "reason: number | null"),
        disagrees("State", "State|1.Failed.reason|0", "number", "string"),
      ),
      (
        edited(2, "\"Idle\" | ", ""),
        disagrees(
          "State",
          "State",
          "{ Failed: { reason: string | null } } | { Code: number }",
          "\"Idle\" | { Failed: { reason: string | null } } | { Code: number }",
        ),
      ),
      (
        edited(4, "Array<string>", "Array<number>"),
        disagrees("Names", "Names<0>", "number", "string"),
      ),
      (
        edited(4, "Array<string>", "Set<string>"),
        disagrees("Names", "Names", "Set<string>", "Array<string>"),
      ),
      (
        edited(3, "Record<symbol, never>", "{ }"),
        disagrees("Empty", "Empty", "{ }", "Record<symbol, never>"),
      ),
      (
        edited(1, "name: string", "name: Item"),
        disagrees("Item", "Item.name", "Item", "string"),
      ),
    ];
    for (texts, refusal) in cases {
      std::assert_eq!(A::check(&model(), &texts), refusal, "{texts:?}");
    }
  }

  #[test]
  fn a_type_one_side_declares_and_the_other_does_not_is_refused() {
    // Test: a trace type ts-rs renamed (`#[ts(rename)]`) is `Missing`, and a type ts-rs reaches that the trace does
    // not declare is `Unshared`; a text outside the grammar is `Unreadable`.
    // Justification: the program imports every trace type from ts-rs's files by its trace name, so each must exist
    // there under that name; a ts-rs type the trace does not know is a wire the decoder does not check.
    std::assert_eq!(
      A::check(&model(), &edited(1, "type Item", "type ItemDto")),
      std::result::Result::Err(E::Missing { rust: text("Item") })
    );
    let mut more = written();
    more.push(text("type Other = string;"));
    std::assert_eq!(
      A::check(&model(), &more),
      std::result::Result::Err(E::Unshared {
        ts_rs: text("Other")
      })
    );
    std::assert_eq!(
      A::check(&model(), &edited(4, "type Names", "type Names<T>")),
      std::result::Result::Err(E::Unreadable {
        text: text("type Names<T> = Array<string>;"),
        at: 10
      })
    );
  }

  #[test]
  fn every_scalar_width_has_its_one_ts_rs_spelling() {
    // Test: `bool` is `boolean`, a string is `string`, and every integer and float width, `u64` and `i64` too, is
    // `number`; a nested option is one flat union, and a closed set of one string is that literal.
    // Justification: the mapping's scalar rows: serde_json writes every width as a JSON number, so ts-rs's
    // `bigint` for 64-bit integers is not the wire, and only `number` agrees; a union is compared as ts-rs's text
    // reads it.
    let spelled = |scalar| A::expected(&D::Scalar(scalar)).to_string();
    std::assert_eq!(spelled(S::Bool), "boolean");
    std::assert_eq!(spelled(S::Str), "string");
    for width in [
      S::U8,
      S::U16,
      S::U32,
      S::U64,
      S::I8,
      S::I16,
      S::I32,
      S::I64,
      S::F32,
      S::F64,
    ] {
      std::assert_eq!(spelled(width), "number", "{width:?}");
    }
    let name = |value: &str| T::Name(text(value));
    std::assert_eq!(
      A::expected(&D::option(D::option(D::Scalar(S::Bool)))),
      T::Union(std::vec![name("boolean"), name("null"), name("null")])
    );
    std::assert_eq!(
      A::expected(&D::OneOf(std::vec![text("only")])),
      T::Literal(text("only"))
    );
  }
}
