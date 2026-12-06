//! `Decoders`: the checking decoders of the data model's declarations, printed as model statements.
//!
//! the owner's ruling "Decoder from data model (Recommended)" (tour gap G7): a value from the wire reaches a typed program
//! only through a decoder printed from the declaration of its type, a pure function from `unknown` that gives the
//! typed value or rejects. This is the "code later" half of the data model ("Types now, code later"): the decoder and
//! the TypeScript type (`DataDecl::module_item`) are printed from the same declarations, so a field the type has, the
//! decoder checks, under the same name and at the same type, and nothing else.
//!
//! Every type a script decodes has exactly ONE decoder, a `const` holding an arrow with an expression body, named
//! `typewright$decode$` and the type's spelling: `typewright$decode$Page` for the declaration `Page`,
//! `typewright$decode$list$string` for a list of strings. A decoder calls the decoders of the types it holds by name,
//! so a nested, repeated or recursive type is checked by one function. A declaration's decoder takes the value only
//! (`(value: unknown): Page`), so it can be handed to `then` as it is; any other decoder also takes `at`, the text
//! the failure names. The one statement that throws is the shared `typewright$fail`, whose return type TypeScript
//! infers as `never`, so a conditional with it on one side has the type of the other. A list's elements pass through
//! the shared `typewright$elements` (`readonly unknown[]` in and out), because `Array.isArray` narrows to `any[]`;
//! with it, the compiler refuses a list decoder that hands the array on without checking each element.
//!
//! The data shapes checked by the decoder:
//!
//! | Data model | Accepted | Gives |
//! |---|---|---|
//! | `Scalar::Str` | a string | it |
//! | `Scalar::Bool` | a boolean | it |
//! | `Scalar::F32`, `Scalar::F64` | a number | it |
//! | `Scalar::U8` to `Scalar::U32`, `Scalar::I8` to `Scalar::I32` | an integer in the width's range | it |
//! | `Scalar::U64`, `Scalar::I64` | a safe integer (for `U64`, not negative) | it |
//! | `Option(T)` | `null`, an absent key or a `T` | `null` or the `T` |
//! | `List(T)` | an array of `T` | a new array |
//! | a record | an object that is not an array, each field read as its OWN key; other keys ignored | a new object of exactly its fields |
//! | an enum of unit variants only | one of their texts | it |
//! | an alias of `T` | a `T` | it |
//!
//! Maps decode each own key. A tagged union requires a single own tag. A closed string set checks each literal.
//! The helpers read Object, Array, Number, Reflect and TypeError.
//!
//! Revision History
//! - 2026-12-01T19:07:01Z @AI(typewright-v1 tour gap G7 design spike, on the owner's ruling "Decoder from data model (Recommended)"): NEW.
//! - 2026-12-03T21:09:14Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Derive checking expressions from the data declarations.
//! - 2026-12-03T21:27:02Z @AI(typewright-v1 G7, on the owner's ruling "typewright$ prefix (Recommended)"): Reserve the helper namespace for generated bindings.
//! - 2026-12-03T21:41:58Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Refuse conflicting declarations and preserve empty record shapes.
//! - 2026-12-03T23:27:00Z @AI(typewright-v1 G7 DEC, on the owner's instruction to build the recommended options ("get to work on the obvious")): Preserve a declared __proto__ field as an own data property.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The decoders a script needs, each printed once, by name.
pub struct Decoders {
  conflict: Option<String>,
  /// The declarations a `Named` type refers to, by name.
  decls:
    std::collections::BTreeMap<std::string::String, crate::domain::data_model::data_decl::DataDecl>,
  /// Each decoder named so far: the type it decodes, and its statement once printed.
  printed: std::collections::BTreeMap<
    std::string::String,
    (
      crate::domain::data_model::data_type::DataType,
      std::option::Option<crate::domain::ts_module::stmt::Stmt>,
    ),
  >,
}

impl Decoders {
  /// No decoder yet, over the declarations `decls` (one trace's, or one N Lang module's).
  pub fn new(decls: std::vec::Vec<crate::domain::data_model::data_decl::DataDecl>) -> Decoders {
    let mut declarations = std::collections::BTreeMap::new();
    let mut conflict = None;
    for decl in decls {
      let key = decl.name.ident().as_str().to_owned();
      if let Some(previous) = declarations.get(&key)
        && previous != &decl
      {
        conflict = Some(key);
        break;
      }
      declarations.insert(key, decl);
    }
    Decoders {
      conflict,
      decls: declarations,
      printed: std::collections::BTreeMap::new(),
    }
  }

  /// The name of the decoder of `ty`: `typewright$decode$` and the type's spelling.
  pub fn name_of(
    ty: &crate::domain::data_model::data_type::DataType,
  ) -> std::result::Result<
    crate::domain::js_literal::js_ident::JsIdent,
    crate::error::data_model_error::DataModelError,
  > {
    std::result::Result::Ok(crate::domain::js_literal::js_ident::JsIdent::decoder(
      &Decoders::spelling(ty)?,
    )?)
  }

  /// Prints the decoder of `ty` and of every type it holds, each once, and gives its name. Refused when a named type
  /// has no declaration here, or when different types would share a decoder name.
  pub fn need(
    &mut self,
    ty: &crate::domain::data_model::data_type::DataType,
  ) -> std::result::Result<
    crate::domain::js_literal::js_ident::JsIdent,
    crate::error::data_model_error::DataModelError,
  > {
    if let Some(name) = &self.conflict {
      return Err(
        crate::error::data_model_error::DataModelError::DecoderClash { name: name.clone() },
      );
    }
    let saved = self.printed.clone();
    match self.need_inner(ty) {
      Ok(name) => Ok(name),
      Err(error) => {
        self.printed = saved;
        Err(error)
      }
    }
  }

  fn need_inner(
    &mut self,
    ty: &crate::domain::data_model::data_type::DataType,
  ) -> Result<
    crate::domain::js_literal::js_ident::JsIdent,
    crate::error::data_model_error::DataModelError,
  > {
    ty.ts_type()?;
    let name = Decoders::name_of(ty)?;
    let key = std::string::String::from(name.as_str());
    match self.printed.get(&key) {
      std::option::Option::Some((seen, _)) if seen == ty => return std::result::Result::Ok(name),
      std::option::Option::Some(_) => {
        return std::result::Result::Err(
          crate::error::data_model_error::DataModelError::DecoderClash { name: key },
        );
      }
      std::option::Option::None => {}
    }
    // The name is taken before the body is printed, so a type that holds itself ends at its own name.
    self
      .printed
      .insert(key.clone(), (ty.clone(), std::option::Option::None));
    let decoder = self.decoder(ty, &name)?;
    self
      .printed
      .insert(key, (ty.clone(), std::option::Option::Some(decoder)));
    std::result::Result::Ok(name)
  }

  /// The statements: `typewright$fail`, then `typewright$elements` when a list is decoded, then every decoder in name
  /// order; nothing when no decoder was needed.
  pub fn statements(self) -> std::vec::Vec<crate::domain::ts_module::stmt::Stmt> {
    type Expr = crate::domain::ts_module::expr::Expr;
    type TsType = crate::domain::ts_module::types::TsType;
    type Binding = crate::domain::ts_module::binding::Binding;
    let lists = self
      .printed
      .values()
      .any(|(ty, _)| std::matches!(ty, crate::domain::data_model::data_type::DataType::List(_)));
    let decoders: std::vec::Vec<_> = self
      .printed
      .into_values()
      .filter_map(|(_, decoder)| decoder)
      .collect();
    if decoders.is_empty() {
      return decoders;
    }
    let elements = lists.then(|| {
      let value = Decoders::value();
      crate::domain::ts_module::stmt::Stmt::Const {
        binding: Binding::untyped(Decoders::elements_name()),
        init: Expr::value_arrow(
          std::vec![Binding::typed(
            value.clone(),
            TsType::readonly_array(TsType::Unknown)
          )],
          std::option::Option::Some(TsType::readonly_array(TsType::Unknown)),
          Expr::ident(value),
        ),
      }
    });
    let at = crate::domain::js_literal::js_ident::JsIdent::fixed("at");
    let fail = crate::domain::ts_module::stmt::Stmt::Const {
      binding: crate::domain::ts_module::binding::Binding::untyped(Decoders::fail_name()),
      init: Expr::arrow(
        std::vec![crate::domain::ts_module::binding::Binding::typed(
          at.clone(),
          crate::domain::ts_module::types::TsType::String
        )],
        std::option::Option::None,
        std::vec![crate::domain::ts_module::stmt::Stmt::Throw(
          Expr::construct(
            Expr::ident(crate::domain::js_literal::js_ident::JsIdent::fixed(
              "TypeError"
            )),
            std::vec![Expr::ident(at)],
          )
        )],
      ),
    };
    std::iter::once(fail)
      .chain(elements)
      .chain(decoders)
      .collect()
  }

  /// The type's spelling in its decoder's name: a declaration by its name, a scalar by its Rust name, an option, a
  /// list, a map or a `Result` by `option$`, `list$`, `map$` or `result$` before what it holds.
  fn spelling(
    ty: &crate::domain::data_model::data_type::DataType,
  ) -> std::result::Result<std::string::String, crate::error::data_model_error::DataModelError> {
    type DataType = crate::domain::data_model::data_type::DataType;
    type Scalar = crate::domain::data_model::scalar::Scalar;
    std::result::Result::Ok(match ty {
      DataType::Scalar(scalar) => std::string::String::from(match scalar {
        Scalar::Bool => "boolean",
        Scalar::Str => "string",
        Scalar::U8 => "u8",
        Scalar::U16 => "u16",
        Scalar::U32 => "u32",
        Scalar::U64 => "u64",
        Scalar::I8 => "i8",
        Scalar::I16 => "i16",
        Scalar::I32 => "i32",
        Scalar::I64 => "i64",
        Scalar::F32 => "f32",
        Scalar::F64 => "f64",
      }),
      DataType::Option(of) => std::format!("option${}", Decoders::spelling(of)?),
      DataType::List(of) => std::format!("list${}", Decoders::spelling(of)?),
      DataType::Map(of) => std::format!("map${}", Decoders::spelling(of)?),
      DataType::Result(ok, err) => std::format!(
        "result${}${}",
        Decoders::spelling(ok)?,
        Decoders::spelling(err)?
      ),
      DataType::Named(name) => std::string::String::from(name.ident().as_str()),
      DataType::OneOf(texts) => {
        let mut name = String::from("oneOf");
        for text in texts {
          name.push('$');
          for byte in text.as_bytes() {
            name.push_str(&format!("{byte:02x}"));
          }
        }
        name
      }
    })
  }

  /// `const name = (value: unknown[, at: string]): T => …;`, the decoder of `ty`.
  fn decoder(
    &mut self,
    ty: &crate::domain::data_model::data_type::DataType,
    name: &crate::domain::js_literal::js_ident::JsIdent,
  ) -> std::result::Result<
    crate::domain::ts_module::stmt::Stmt,
    crate::error::data_model_error::DataModelError,
  > {
    type Binding = crate::domain::ts_module::binding::Binding;
    type TsType = crate::domain::ts_module::types::TsType;
    let value = Binding::typed(Decoders::value(), TsType::Unknown);
    let (params, returns, body) = match ty {
      crate::domain::data_model::data_type::DataType::Named(type_name) => {
        let decl = self.decls.get(type_name.ident().as_str()).cloned().ok_or(
          crate::error::data_model_error::DataModelError::NoDecoder {
            form: "a named type with no declaration",
          },
        )?;
        decl.module_item()?;
        (
          std::vec![value],
          TsType::Named(type_name.clone()),
          self.declared(&decl)?,
        )
      }
      other => (
        std::vec![
          value,
          Binding::typed(
            crate::domain::js_literal::js_ident::JsIdent::fixed("at"),
            TsType::String
          ),
        ],
        other.ts_type()?,
        self.anonymous(other)?,
      ),
    };
    std::result::Result::Ok(crate::domain::ts_module::stmt::Stmt::Const {
      binding: Binding::untyped(name.clone()),
      init: crate::domain::ts_module::expr::Expr::value_arrow(
        params,
        std::option::Option::Some(returns),
        body,
      ),
    })
  }

  /// The body of a declaration's decoder: a record's object check and new object, an alias's one call, a unit
  /// enum's texts.
  fn declared(
    &mut self,
    decl: &crate::domain::data_model::data_decl::DataDecl,
  ) -> std::result::Result<
    crate::domain::ts_module::expr::Expr,
    crate::error::data_model_error::DataModelError,
  > {
    type Expr = crate::domain::ts_module::expr::Expr;
    let here = decl.name.ident().as_str();
    match &decl.shape {
      crate::domain::data_model::data_shape::DataShape::Record(fields) => {
        let mut entries = std::vec::Vec::with_capacity(fields.len());
        for field in fields {
          let read = Decoders::own(&field.name);
          let at = std::format!("{here}.{}", field.name.as_str());
          entries.push((field.name.as_str(), self.checked(&field.ty, read, &at)?));
        }
        std::result::Result::Ok(Expr::conditional(
          Decoders::is_object(),
          Self::data_object(entries)?,
          Decoders::fail(Expr::string(here)),
        ))
      }
      crate::domain::data_model::data_shape::DataShape::Alias(aliased) => {
        self.checked(aliased, Expr::ident(Decoders::value()), here)
      }
      crate::domain::data_model::data_shape::DataShape::Enum(variants) => {
        self.variants(variants, Expr::string(here))
      }
    }
  }

  /// The body of the decoder of a type with no name of its own, whose failure names `at`.
  fn anonymous(
    &mut self,
    ty: &crate::domain::data_model::data_type::DataType,
  ) -> std::result::Result<
    crate::domain::ts_module::expr::Expr,
    crate::error::data_model_error::DataModelError,
  > {
    type DataType = crate::domain::data_model::data_type::DataType;
    type Expr = crate::domain::ts_module::expr::Expr;
    type BinaryOp = crate::domain::ts_module::binary_op::BinaryOp;
    type Binding = crate::domain::ts_module::binding::Binding;
    let value = || Expr::ident(Decoders::value());
    let at = || Expr::ident(crate::domain::js_literal::js_ident::JsIdent::fixed("at"));
    match ty {
      DataType::Scalar(scalar) => std::result::Result::Ok(Expr::conditional(
        Decoders::scalar_test(*scalar),
        value(),
        Decoders::fail(at()),
      )),
      DataType::Option(of) => std::result::Result::Ok(Expr::conditional(
        Expr::binary(
          BinaryOp::Or,
          Expr::binary(BinaryOp::StrictEquals, value(), Expr::undefined()),
          Expr::binary(BinaryOp::StrictEquals, value(), Expr::null()),
        ),
        Expr::null(),
        self.checked_at(of, value(), at())?,
      )),
      DataType::List(of) => {
        let item = crate::domain::js_literal::js_ident::JsIdent::fixed("item");
        let each = Expr::value_arrow(
          std::vec![Binding::typed(
            item.clone(),
            crate::domain::ts_module::types::TsType::Unknown
          )],
          std::option::Option::Some(of.ts_type()?),
          self.checked_at(of, Expr::ident(item), at())?,
        );
        std::result::Result::Ok(Expr::conditional(
          Decoders::global_call("Array", "isArray", value()),
          Expr::method_call(
            Expr::call(Expr::ident(Decoders::elements_name()), std::vec![value()]),
            crate::domain::ts_module::member_name::MemberName::fixed("map"),
            std::vec![each],
          ),
          Decoders::fail(at()),
        ))
      }
      DataType::Map(of) => self.map_body(of),
      DataType::Result(ok, err) => self.variants(
        &[
          crate::domain::data_model::data_variant::DataVariant::Newtype(
            crate::domain::ts_module::member_name::MemberName::fixed("Ok"),
            (**ok).clone(),
          ),
          crate::domain::data_model::data_variant::DataVariant::Newtype(
            crate::domain::ts_module::member_name::MemberName::fixed("Err"),
            (**err).clone(),
          ),
        ],
        at(),
      ),
      DataType::OneOf(texts) => {
        let test = texts
          .iter()
          .map(|text| Expr::binary(BinaryOp::StrictEquals, value(), Expr::string(text)))
          .reduce(|a, b| Expr::binary(BinaryOp::Or, a, b))
          .ok_or(crate::error::data_model_error::DataModelError::EmptyOneOf)?;
        Ok(Expr::conditional(test, value(), Decoders::fail(at())))
      }
      DataType::Named(_) => Err(crate::error::data_model_error::DataModelError::NoDecoder {
        form: "a missing named declaration",
      }),
    }
  }

  /// Decode string-keyed JSON objects with own keys and computed output properties.
  fn map_body(
    &mut self,
    of: &crate::domain::data_model::data_type::DataType,
  ) -> Result<crate::domain::ts_module::expr::Expr, crate::error::data_model_error::DataModelError>
  {
    type E = crate::domain::ts_module::expr::Expr;
    type T = crate::domain::ts_module::types::TsType;
    type B = crate::domain::ts_module::binding::Binding;
    type P = crate::domain::ts_module::object_property::ObjectProperty;
    let value = E::ident(Self::value());
    let key = crate::domain::js_literal::js_ident::JsIdent::fixed("key");
    let output = crate::domain::js_literal::js_ident::JsIdent::fixed("output");
    let at = E::ident(crate::domain::js_literal::js_ident::JsIdent::fixed("at"));
    let key_expr = E::ident(key.clone());
    let item = E::method_call(
      E::ident(crate::domain::js_literal::js_ident::JsIdent::fixed(
        "Reflect",
      )),
      crate::domain::ts_module::member_name::MemberName::fixed("get"),
      vec![value.clone(), key_expr.clone()],
    );
    let decoded = self.checked_at(of, item, at.clone())?;
    let record = T::record(of.ts_type()?);
    let step = E::value_arrow(
      vec![
        B::typed(output.clone(), record.clone()),
        B::typed(key, T::String),
      ],
      Some(record),
      E::Object(vec![
        P::Spread(E::ident(output)),
        P::Computed {
          key: key_expr,
          value: decoded,
        },
      ]),
    );
    let keys = Self::global_call("Object", "keys", value);
    let entries = E::method_call(
      keys,
      crate::domain::ts_module::member_name::MemberName::fixed("reduce"),
      vec![step, E::object(vec![])?],
    );
    Ok(E::conditional(Self::is_object(), entries, Self::fail(at)))
  }

  /// External tags must be the only own key. Bind a struct payload once before checking its fields.
  fn variants(
    &mut self,
    variants: &[crate::domain::data_model::data_variant::DataVariant],
    at: crate::domain::ts_module::expr::Expr,
  ) -> Result<crate::domain::ts_module::expr::Expr, crate::error::data_model_error::DataModelError>
  {
    type E = crate::domain::ts_module::expr::Expr;
    type Op = crate::domain::ts_module::binary_op::BinaryOp;
    type V = crate::domain::data_model::data_variant::DataVariant;
    type M = crate::domain::ts_module::member_name::MemberName;
    let value = E::ident(Self::value());
    let mut body = Self::fail(at.clone());
    for variant in variants.iter().rev() {
      let tag = variant.wire();
      if let V::Unit(text) = variant {
        body = E::conditional(
          E::binary(Op::StrictEquals, value.clone(), E::string(text)),
          E::string(text),
          body,
        );
        continue;
      }
      let name = M::new(tag)?;
      let test = E::binary(
        Op::And,
        Self::is_object(),
        E::binary(
          Op::And,
          E::binary(
            Op::StrictEquals,
            E::member(
              Self::global_call("Object", "keys", value.clone()),
              M::fixed("length"),
            ),
            E::number(1.0),
          ),
          E::binary(
            Op::StrictEquals,
            E::index(
              Self::global_call("Object", "keys", value.clone()),
              crate::domain::ts_module::index_key::IndexKey::computed(E::number(0.0)),
            ),
            E::string(tag),
          ),
        ),
      );
      let payload = Self::own(&name);
      let checked = match variant {
        V::Newtype(_, ty) => self.checked_at(ty, payload, at.clone())?,
        V::Struct(_, fields) => {
          let mut entries = Vec::new();
          for field in fields {
            let text = field.name.as_str();
            entries.push((
              text,
              self.checked(&field.ty, Self::own(&field.name), &format!("{tag}.{text}"))?,
            ));
          }
          let narrowed = E::conditional(
            Self::is_object(),
            Self::data_object(entries)?,
            Self::fail(at.clone()),
          );
          let arrow = E::value_arrow(
            vec![crate::domain::ts_module::binding::Binding::typed(
              Self::value(),
              crate::domain::ts_module::types::TsType::Unknown,
            )],
            None,
            narrowed,
          );
          E::call(arrow, vec![payload])
        }
        V::Unit(_) => unreachable!(),
      };
      body = E::conditional(test, Self::data_object(vec![(tag, checked)])?, body);
    }
    Ok(body)
  }

  /// `decoder(value)` for a declaration, `decoder(value, 'at')` for any other type: `value` checked as `ty`.
  fn checked(
    &mut self,
    ty: &crate::domain::data_model::data_type::DataType,
    value: crate::domain::ts_module::expr::Expr,
    at: &str,
  ) -> std::result::Result<
    crate::domain::ts_module::expr::Expr,
    crate::error::data_model_error::DataModelError,
  > {
    self.checked_at(ty, value, crate::domain::ts_module::expr::Expr::string(at))
  }

  /// `checked`, with the failure's text an expression (the enclosing decoder's `at`).
  fn checked_at(
    &mut self,
    ty: &crate::domain::data_model::data_type::DataType,
    value: crate::domain::ts_module::expr::Expr,
    at: crate::domain::ts_module::expr::Expr,
  ) -> std::result::Result<
    crate::domain::ts_module::expr::Expr,
    crate::error::data_model_error::DataModelError,
  > {
    let name = self.need_inner(ty)?;
    let args = match ty {
      crate::domain::data_model::data_type::DataType::Named(_) => std::vec![value],
      _ => std::vec![value, at],
    };
    std::result::Result::Ok(crate::domain::ts_module::expr::Expr::call(
      crate::domain::ts_module::expr::Expr::ident(name),
      args,
    ))
  }

  /// The test a scalar's value passes: its `typeof`, and for an integer width the range TypeScript cannot say.
  fn scalar_test(
    scalar: crate::domain::data_model::scalar::Scalar,
  ) -> crate::domain::ts_module::expr::Expr {
    type Expr = crate::domain::ts_module::expr::Expr;
    type BinaryOp = crate::domain::ts_module::binary_op::BinaryOp;
    type Scalar = crate::domain::data_model::scalar::Scalar;
    let value = || Expr::ident(Decoders::value());
    let type_is = |text: &str| {
      Expr::binary(
        BinaryOp::StrictEquals,
        Expr::type_of(value()),
        Expr::string(text),
      )
    };
    let and = |left, right| Expr::binary(BinaryOp::And, left, right);
    let range = |low: f64, high: f64| {
      and(
        and(
          and(
            type_is("number"),
            Decoders::global_call("Number", "isInteger", value()),
          ),
          Expr::binary(BinaryOp::GreaterThanOrEqual, value(), Expr::number(low)),
        ),
        Expr::binary(BinaryOp::LessThanOrEqual, value(), Expr::number(high)),
      )
    };
    let safe = || {
      and(
        type_is("number"),
        Decoders::global_call("Number", "isSafeInteger", value()),
      )
    };
    match scalar {
      Scalar::Bool => type_is("boolean"),
      Scalar::Str => type_is("string"),
      Scalar::F32 | Scalar::F64 => type_is("number"),
      Scalar::U8 => range(0.0, 255.0),
      Scalar::U16 => range(0.0, 65_535.0),
      Scalar::U32 => range(0.0, 4_294_967_295.0),
      Scalar::I8 => range(-128.0, 127.0),
      Scalar::I16 => range(-32_768.0, 32_767.0),
      Scalar::I32 => range(-2_147_483_648.0, 2_147_483_647.0),
      Scalar::U64 => and(
        safe(),
        Expr::binary(BinaryOp::GreaterThanOrEqual, value(), Expr::number(0.0)),
      ),
      Scalar::I64 => safe(),
    }
  }

  /// `typeof value === 'object' && value !== null && !Array.isArray(value)`: a record's value is an object and not
  /// an array, which TypeScript narrows `value` to `object` on.
  fn is_object() -> crate::domain::ts_module::expr::Expr {
    type Expr = crate::domain::ts_module::expr::Expr;
    type BinaryOp = crate::domain::ts_module::binary_op::BinaryOp;
    let value = || Expr::ident(Decoders::value());
    Expr::binary(
      BinaryOp::And,
      Expr::binary(
        BinaryOp::And,
        Expr::binary(
          BinaryOp::StrictEquals,
          Expr::type_of(value()),
          Expr::string("object"),
        ),
        Expr::binary(BinaryOp::StrictNotEquals, value(), Expr::null()),
      ),
      Expr::logical_not(Decoders::global_call("Array", "isArray", value())),
    )
  }

  /// `Object.prototype.hasOwnProperty.call(value, 'key') && 'key' in value ? value.key : undefined`: the record's
  /// OWN value at `key`, or `undefined` (the owner's ruling "Own-property guard"). The `in` test is what TypeScript
  /// narrows `value` on, so the read is `unknown`, never `any`.
  fn own(
    key: &crate::domain::ts_module::member_name::MemberName,
  ) -> crate::domain::ts_module::expr::Expr {
    type Expr = crate::domain::ts_module::expr::Expr;
    type BinaryOp = crate::domain::ts_module::binary_op::BinaryOp;
    type MemberName = crate::domain::ts_module::member_name::MemberName;
    let value = || Expr::ident(Decoders::value());
    let has_own = Expr::method_call(
      Expr::member(
        Expr::member(
          Expr::ident(crate::domain::js_literal::js_ident::JsIdent::fixed(
            "Object",
          )),
          MemberName::fixed("prototype"),
        ),
        MemberName::fixed("hasOwnProperty"),
      ),
      MemberName::fixed("call"),
      std::vec![value(), Expr::string(key.as_str())],
    );
    Expr::conditional(
      Expr::binary(
        BinaryOp::And,
        has_own,
        Expr::binary(BinaryOp::In, Expr::string(key.as_str()), value()),
      ),
      Expr::member(value(), key.clone()),
      Expr::undefined(),
    )
  }

  /// `Global.method(argument)`, a call of a static of a global class.
  fn global_call(
    global: &'static str,
    method: &'static str,
    argument: crate::domain::ts_module::expr::Expr,
  ) -> crate::domain::ts_module::expr::Expr {
    crate::domain::ts_module::expr::Expr::method_call(
      crate::domain::ts_module::expr::Expr::ident(
        crate::domain::js_literal::js_ident::JsIdent::fixed(global),
      ),
      crate::domain::ts_module::member_name::MemberName::fixed(method),
      std::vec![argument],
    )
  }

  /// `typewright$fail(at)`.
  fn fail(at: crate::domain::ts_module::expr::Expr) -> crate::domain::ts_module::expr::Expr {
    crate::domain::ts_module::expr::Expr::call(
      crate::domain::ts_module::expr::Expr::ident(Decoders::fail_name()),
      std::vec![at],
    )
  }

  /// `typewright$fail`, the one function that throws.
  fn fail_name() -> crate::domain::js_literal::js_ident::JsIdent {
    crate::domain::js_literal::js_ident::JsIdent::generated(
      crate::domain::js_literal::generator_name::GeneratorName::DecodeFail,
    )
  }

  /// `typewright$elements`, the identity on `readonly unknown[]`: `Array.isArray` narrows to `any[]`, and passing that
  /// through this function makes the elements `unknown` again, so the compiler refuses a list decoder that hands the
  /// array on unchecked.
  fn elements_name() -> crate::domain::js_literal::js_ident::JsIdent {
    crate::domain::js_literal::js_ident::JsIdent::generated(
      crate::domain::js_literal::generator_name::GeneratorName::DecodeElements,
    )
  }

  /// `value`, every decoder's parameter.
  fn value() -> crate::domain::js_literal::js_ident::JsIdent {
    crate::domain::js_literal::js_ident::JsIdent::fixed("value")
  }

  /// Construct an own data property even for the special object-literal key.
  fn data_object(
    entries: Vec<(&str, crate::domain::ts_module::expr::Expr)>,
  ) -> Result<crate::domain::ts_module::expr::Expr, crate::error::print_error::PrintError> {
    type E = crate::domain::ts_module::expr::Expr;
    type P = crate::domain::ts_module::object_property::ObjectProperty;
    entries
      .into_iter()
      .enumerate()
      .map(|(position, (key, value))| {
        if key == "__proto__" {
          Ok(P::Computed {
            key: E::string(key),
            value,
          })
        } else {
          P::named(key, value, position)
        }
      })
      .collect::<Result<_, _>>()
      .map(E::Object)
  }
}

#[cfg(test)]
mod tests {
  type DataType = crate::domain::data_model::data_type::DataType;
  type Scalar = crate::domain::data_model::scalar::Scalar;
  type Refusal = crate::error::data_model_error::DataModelError;

  fn type_name(text: &str) -> crate::domain::ts_module::type_name::TypeName {
    crate::domain::ts_module::type_name::TypeName::new(
      crate::domain::js_literal::js_ident::JsIdent::new(text).expect("an identifier"),
    )
    .expect("a type name")
  }

  fn record(
    name: &str,
    fields: std::vec::Vec<(&str, DataType)>,
  ) -> crate::domain::data_model::data_decl::DataDecl {
    crate::domain::data_model::data_decl::DataDecl::new(
      type_name(name),
      crate::domain::data_model::data_shape::DataShape::Record(
        fields
          .into_iter()
          .map(|(field, ty)| {
            crate::domain::data_model::data_field::DataField::new(
              crate::domain::ts_module::member_name::MemberName::new(field).expect("a member"),
              ty,
            )
          })
          .collect(),
      ),
    )
  }

  fn printed(stmts: std::vec::Vec<crate::domain::ts_module::stmt::Stmt>) -> std::string::String {
    let module = crate::domain::ts_module::module::TsModule::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      stmts,
    );
    std::string::String::from(crate::domain::compile_native::compile_native(&module).ts())
  }

  #[test]
  fn a_type_that_holds_itself_has_one_decoder_that_calls_itself_by_name()
  -> std::result::Result<(), Refusal> {
    // Test: `Tree { label: u8, children: Tree[] }` prints `typewright$fail`, `typewright$elements` (a list is decoded),
    // then the decoders of `Tree`, of `Tree[]` and of `u8`, once each in name order; `Tree[]`'s decoder calls `Tree`'s
    // by name, and the `u8` check is the integer range 0 to 255.
    // Justification: one decoder per type, called by name, is what makes a nested or repeated type checked by one
    // function and a recursive one end; the width check is what TypeScript's `number` cannot say.
    let tree = || DataType::Named(type_name("Tree"));
    let mut decoders = super::Decoders::new(std::vec![record(
      "Tree",
      std::vec![
        ("label", DataType::Scalar(Scalar::U8)),
        ("children", DataType::list(tree())),
      ],
    )]);
    let root = decoders.need(&tree())?;
    std::assert_eq!(root.as_str(), "typewright$decode$Tree");
    std::assert_eq!(
      printed(decoders.statements()),
      "(function () {\n  const typewright$fail = (at: string) => {\n    throw new TypeError(at);\n  };\n  const typewright$elements = (value: readonly unknown[]): readonly unknown[] => value;\n  const typewright$decode$Tree = (value: unknown): Tree => typeof value === 'object' && value !== null && !Array.isArray(value) ? { label: typewright$decode$u8(Object.prototype.hasOwnProperty.call(value, 'label') && 'label' in value ? value.label : undefined, 'Tree.label'), children: typewright$decode$list$Tree(Object.prototype.hasOwnProperty.call(value, 'children') && 'children' in value ? value.children : undefined, 'Tree.children') } : typewright$fail('Tree');\n  const typewright$decode$list$Tree = (value: unknown, at: string): Tree[] => Array.isArray(value) ? typewright$elements(value).map((item: unknown): Tree => typewright$decode$Tree(item)) : typewright$fail(at);\n  const typewright$decode$u8 = (value: unknown, at: string): number => typeof value === 'number' && Number.isInteger(value) && value >= 0 && value <= 255 ? value : typewright$fail(at);\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn maps_are_decoded_and_a_name_collision_is_refused() {
    // Test: a map field is accepted. A declaration named `u8` beside a `u8` scalar is
    // `DecoderClash` naming `typewright$decode$u8`; nothing needed prints nothing.
    // Justification: map values must have decoders and
    // two types under one decoder name would check one of them as the other.
    let mut maps = super::Decoders::new(std::vec![record(
      "Bag",
      std::vec![("tags", DataType::map(DataType::Scalar(Scalar::Str)))]
    )]);
    std::assert!(maps.need(&DataType::Named(type_name("Bag"))).is_ok());
    let mut clash = super::Decoders::new(std::vec![record(
      "u8",
      std::vec![("width", DataType::Scalar(Scalar::U8))],
    )]);
    std::assert_eq!(
      clash.need(&DataType::Named(type_name("u8"))),
      std::result::Result::Err(Refusal::DecoderClash {
        name: std::string::String::from("typewright$decode$u8")
      })
    );
    std::assert!(
      super::Decoders::new(std::vec::Vec::new())
        .statements()
        .is_empty()
    );
  }
  #[test]
  fn conflicting_declarations_and_retried_failures_cannot_yield_an_unchecked_name() {
    let name = DataType::Named(type_name("Same"));
    let mut conflict = super::Decoders::new(vec![
      record("Same", vec![]),
      record("Same", vec![("value", DataType::Scalar(Scalar::Bool))]),
    ]);
    assert!(matches!(
      conflict.need(&name),
      Err(crate::error::data_model_error::DataModelError::DecoderClash { .. })
    ));
    let mut missing = super::Decoders::new(vec![]);
    assert!(missing.need(&name).is_err());
    assert!(missing.need(&name).is_err());
    assert!(missing.statements().is_empty());
  }
}
