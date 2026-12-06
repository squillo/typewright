//! `DataType`: the type of a field, a variant's payload or an alias in the data model.
//!
//! A `Result` is the enum `Ok(T) | Err(E)` it is declared as in Rust and in N Lang's std, so its spelling is two
//! newtype variants under the one enum rule, `{ Ok: T } | { Err: E }`, and not §24.8's `{ ok: T } | { err: E }`
//! (the owner's ruling "{ Ok: T } | { Err: E }": the type matches the wire for both). A closed set of strings is
//! refused when it is empty or names one string twice.
//!
//! Revision History
//! - 2026-11-19T13:51:00Z @AI(typewright-v1, the data model, on the owner's rulings "One Rust-semantic core" and "{ Ok: T } | { Err: E }"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A type of the data model.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DataType {
  /// A boolean, string or number.
  Scalar(crate::domain::data_model::scalar::Scalar),
  /// `Option<T>`: a `T`, or nothing, written `null`.
  Option(std::boxed::Box<DataType>),
  /// `Vec<T>` in Rust, `[T..]` in N Lang.
  List(std::boxed::Box<DataType>),
  /// A map from strings to `T`.
  Map(std::boxed::Box<DataType>),
  /// `Result<T, E>`: the enum `Ok(T) | Err(E)`.
  Result(std::boxed::Box<DataType>, std::boxed::Box<DataType>),
  /// A type declared by name (a `DataDecl`, or a type the reader declares).
  Named(crate::domain::ts_module::type_name::TypeName),
  /// One string of a closed set, in its order.
  OneOf(std::vec::Vec<std::string::String>),
}

impl DataType {
  /// `Option<of>`.
  pub fn option(of: DataType) -> DataType {
    DataType::Option(std::boxed::Box::new(of))
  }

  /// A list of `of`.
  pub fn list(of: DataType) -> DataType {
    DataType::List(std::boxed::Box::new(of))
  }

  /// A map from strings to `of`.
  pub fn map(of: DataType) -> DataType {
    DataType::Map(std::boxed::Box::new(of))
  }

  /// `Result<ok, err>`.
  pub fn result(ok: DataType, err: DataType) -> DataType {
    DataType::Result(std::boxed::Box::new(ok), std::boxed::Box::new(err))
  }

  /// The TypeScript type of a value of this type on the wire; refused for an empty or repeating closed set.
  pub fn ts_type(
    &self,
  ) -> std::result::Result<
    crate::domain::ts_module::types::TsType,
    crate::error::data_model_error::DataModelError,
  > {
    std::result::Result::Ok(match self {
      DataType::Scalar(scalar) => scalar.ts_type(),
      DataType::Option(of) => of.ts_type()?.or_null(),
      DataType::List(of) => crate::domain::ts_module::types::TsType::array(of.ts_type()?),
      DataType::Map(of) => crate::domain::ts_module::types::TsType::record(of.ts_type()?),
      DataType::Result(ok, err) => crate::domain::ts_module::types::TsType::union(
        crate::domain::data_model::data_variant::DataVariant::Newtype(
          crate::domain::ts_module::member_name::MemberName::fixed("Ok"),
          (**ok).clone(),
        )
        .ts_type()?,
        crate::domain::data_model::data_variant::DataVariant::Newtype(
          crate::domain::ts_module::member_name::MemberName::fixed("Err"),
          (**err).clone(),
        )
        .ts_type()?,
      ),
      DataType::Named(name) => crate::domain::ts_module::types::TsType::Named(name.clone()),
      DataType::OneOf(texts) => {
        for (index, text) in texts.iter().enumerate() {
          if texts[..index].contains(text) {
            return std::result::Result::Err(
              crate::error::data_model_error::DataModelError::DuplicateInOneOf {
                text: text.clone(),
              },
            );
          }
        }
        crate::domain::data_model::union_of::union_of(
          texts
            .iter()
            .map(|text| crate::domain::ts_module::types::TsType::StringLiteral(text.clone()))
            .collect(),
        )
        .ok_or(crate::error::data_model_error::DataModelError::EmptyOneOf)?
      }
    })
  }
}

#[cfg(test)]
mod tests {
  type TsType = crate::domain::ts_module::types::TsType;

  fn str_type() -> super::DataType {
    super::DataType::Scalar(crate::domain::data_model::scalar::Scalar::Str)
  }

  fn tagged(tag: &str, ty: TsType) -> TsType {
    TsType::object(std::vec![
      crate::domain::ts_module::type_member::TypeMember::required(
        crate::domain::ts_module::member_name::MemberName::new(tag).expect("a member name"),
        ty,
      )
    ])
  }

  #[test]
  fn each_constructor_spells_its_wire_type() {
    // Test: an option is `T | null`, a list `T[]`, a map `Record<string, T>`, a named type its name, and a scalar
    // its §24.8 type.
    // Justification: these are the rows of the one mapping; each is what serde_json and N Lang's JSON write.
    std::assert_eq!(
      super::DataType::option(str_type()).ts_type(),
      std::result::Result::Ok(TsType::String.or_null())
    );
    std::assert_eq!(
      super::DataType::list(str_type()).ts_type(),
      std::result::Result::Ok(TsType::array(TsType::String))
    );
    std::assert_eq!(
      super::DataType::map(str_type()).ts_type(),
      std::result::Result::Ok(TsType::record(TsType::String))
    );
    let name = crate::domain::ts_module::type_name::TypeName::new(
      crate::domain::js_literal::js_ident::JsIdent::new("Point").expect("an identifier"),
    )
    .expect("a type name");
    std::assert_eq!(
      super::DataType::Named(name.clone()).ts_type(),
      std::result::Result::Ok(TsType::Named(name))
    );
  }

  #[test]
  fn a_result_is_the_enum_ok_or_err() {
    // Test: `Result<string, number>` is `{ Ok: string } | { Err: number }`.
    // Justification: the owner's ruling "{ Ok: T } | { Err: E }": Result is the enum it is declared as, externally
    // tagged, so the TypeScript type is what the wire holds, `{ "Ok": v }`, for Rust and N Lang alike.
    std::assert_eq!(
      super::DataType::result(
        str_type(),
        super::DataType::Scalar(crate::domain::data_model::scalar::Scalar::I32)
      )
      .ts_type(),
      std::result::Result::Ok(TsType::union(
        tagged("Ok", TsType::String),
        tagged("Err", TsType::Number)
      ))
    );
  }

  #[test]
  fn a_closed_set_is_a_union_of_its_strings_in_order() {
    // Test: `OneOf(["NotFound", "Busy"])` is `'NotFound' | 'Busy'`; an empty set and a set naming one string twice
    // are refused.
    // Justification: a closed set is a union of literal types; an empty one has no spelling, and a repeated one is
    // a declaration error the reader would never see in the union.
    let literal = |text: &str| TsType::StringLiteral(std::string::String::from(text));
    std::assert_eq!(
      super::DataType::OneOf(std::vec![
        std::string::String::from("NotFound"),
        std::string::String::from("Busy")
      ])
      .ts_type(),
      std::result::Result::Ok(TsType::union(literal("NotFound"), literal("Busy")))
    );
    std::assert_eq!(
      super::DataType::OneOf(std::vec::Vec::new()).ts_type(),
      std::result::Result::Err(crate::error::data_model_error::DataModelError::EmptyOneOf)
    );
    std::assert_eq!(
      super::DataType::OneOf(std::vec![
        std::string::String::from("a"),
        std::string::String::from("b"),
        std::string::String::from("a")
      ])
      .ts_type(),
      std::result::Result::Err(
        crate::error::data_model_error::DataModelError::DuplicateInOneOf {
          text: std::string::String::from("a")
        }
      )
    );
  }

  #[test]
  fn a_refusal_inside_a_type_reaches_the_reader() {
    // Test: an empty closed set inside an option, a list, a map and either side of a result is refused.
    // Justification: each constructor maps its inner type with `?`; one that dropped the refusal would print a
    // type the declaration does not have.
    let empty = || super::DataType::OneOf(std::vec::Vec::new());
    for outer in [
      super::DataType::option(empty()),
      super::DataType::list(empty()),
      super::DataType::map(empty()),
      super::DataType::result(empty(), str_type()),
      super::DataType::result(str_type(), empty()),
    ] {
      std::assert_eq!(
        outer.ts_type(),
        std::result::Result::Err(crate::error::data_model_error::DataModelError::EmptyOneOf),
        "{outer:?}"
      );
    }
  }
}
