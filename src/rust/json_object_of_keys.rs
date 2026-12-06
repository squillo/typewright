//! `Block::json_object_of_keys`: a JSON object that maps each key of a list to one value.
//!
//! Revision History
//! - 2026-12-05T03:12:52Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"; and G8 "Guard NaN and blank (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `const typewright$heldN = value;` then `keys.reduce((entries, key) => ({ ...entries, [key]: typewright$heldN }), {})`: an object with an own
  /// data property per key, each holding the one value, evaluated once. A spread and a computed key both define
  /// properties, so a `__proto__` key is a property like any other.
  ///
  /// # Errors
  ///
  /// `OutOfScope` when the keys or the value read a declaration whose block has closed.
  pub fn json_object_of_keys<T: crate::rust::json_text::JsonText>(
    &mut self,
    keys: &crate::rust::ex::Ex<
      's,
      crate::rust::ts_array::TsArray<crate::rust::ts_string::TsString>,
    >,
    value: &crate::rust::ex::Ex<'s, T>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::json_value::JsonValue>,
    crate::error::build_error::BuildError,
  > {
    self.scope.check(keys.refs())?;
    self.scope.check(value.refs())?;
    let mut suffix = 0u64;
    let (name, id) = loop {
      let name = crate::domain::js_literal::js_ident::JsIdent::held_temporary(suffix);
      match self.scope.declare_resolved(name.into()) {
        std::result::Result::Err(crate::error::build_error::BuildError::Redeclared { .. }) => {
          suffix += 1
        }
        result => break result?,
      }
    };
    self.push(
      crate::domain::ts_module::stmt::Stmt::Const {
        binding: crate::domain::ts_module::binding::Binding::inferred(name.clone(), T::ts_type()),
        init: value.expr().clone(),
      },
      value.refs(),
    )?;
    let held = crate::rust::var::Var::<T>::declared(name, id);
    let entries = crate::domain::js_literal::js_ident::JsIdent::fixed("entries");
    let key = crate::domain::js_literal::js_ident::JsIdent::fixed("key");
    let step = crate::domain::ts_module::expr::Expr::value_arrow(
      std::vec![
        crate::domain::ts_module::binding::Binding::untyped(entries.clone()),
        crate::domain::ts_module::binding::Binding::untyped(key.clone()),
      ],
      std::option::Option::None,
      crate::domain::ts_module::expr::Expr::Object(std::vec![
        crate::domain::ts_module::object_property::ObjectProperty::Spread(
          crate::domain::ts_module::expr::Expr::ident(entries),
        ),
        crate::domain::ts_module::object_property::ObjectProperty::Computed {
          key: crate::domain::ts_module::expr::Expr::ident(key),
          value: held.expr().clone(),
        },
      ]),
    );
    keys.call_method::<crate::rust::json_value::JsonValue>(
      "reduce",
      std::vec![
        step,
        crate::domain::ts_module::expr::Expr::Object(std::vec::Vec::new())
      ],
      held.refs(),
    )
  }
}
