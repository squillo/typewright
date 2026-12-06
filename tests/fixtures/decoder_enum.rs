//! One external enum with a structured success and a string failure.
//!
//! Revision History
//! - 2026-12-03T21:41:02Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Exercise externally tagged payloads through the printer and Boa.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Produce the local type, its decoder functions and the name receiving an unknown value.
pub fn interval_result() -> Result<
  (
    Vec<typewright::domain::ts_module::stmt::Stmt>,
    typewright::domain::js_literal::js_ident::JsIdent,
  ),
  Box<dyn std::error::Error>,
> {
  type T = typewright::domain::data_model::data_type::DataType;
  type V = typewright::domain::data_model::data_variant::DataVariant;
  type S = typewright::domain::data_model::scalar::Scalar;
  type M = typewright::domain::ts_module::member_name::MemberName;
  let name = typewright::domain::ts_module::type_name::TypeName::new(
    typewright::domain::js_literal::js_ident::JsIdent::new("IntervalResult")?,
  )?;
  let fields = ["start", "end"]
    .into_iter()
    .map(|field| {
      Ok(typewright::domain::data_model::data_field::DataField::new(
        M::new(field)?,
        T::Scalar(S::U8),
      ))
    })
    .collect::<Result<Vec<_>, typewright::error::ident_error::IdentError>>()?;
  let decl = typewright::domain::data_model::data_decl::DataDecl::new(
    name.clone(),
    typewright::domain::data_model::data_shape::DataShape::Enum(vec![
      V::Struct(M::new("Ok")?, fields),
      V::Newtype(M::new("Err")?, T::Scalar(S::Str)),
    ]),
  );
  let typewright::domain::ts_module::module_item::ModuleItem::ExportTypeAlias(alias) =
    decl.module_item()?
  else {
    return Err("expected an enum alias".into());
  };
  let mut ds = typewright::domain::data_model::decoders::Decoders::new(vec![decl]);
  let root = ds.need(&T::Named(name))?;
  let mut code = vec![typewright::domain::ts_module::stmt::Stmt::LocalAlias(alias)];
  code.extend(ds.statements());
  Ok((code, root))
}
