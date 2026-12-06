//! A typed read of one field of a `JsonValue`, itself a `JsonValue`: the field when the value is an object that holds
//! it as its own property, else `null`. It never throws and is never `undefined`, so `JSON.stringify` of it is always
//! a string.
//!
//! Revision History
//! - 2026-12-05T02:11:44Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `(typeof value === 'object' && value !== null && Object.prototype.hasOwnProperty.call(value, key) ?
  /// Reflect.get(value, key) : null) as unknown`. The key is a compile-time constant; `value` is a declared name,
  /// because the read names it four times. `Object` and `Reflect` are the root scope's, which no script declares.
  ///
  /// # Errors
  ///
  /// An out-of-scope `value`.
  pub fn json_field(
    &mut self,
    value: &crate::rust::var::Var<'s, crate::rust::json_value::JsonValue>,
    key: &'static str,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::json_value::JsonValue>,
    crate::error::build_error::BuildError,
  > {
    self.scope.check(value.refs())?;
    let object = self.scope.object_ref();
    let reflect = self.scope.reflect_ref();
    type Expr = crate::domain::ts_module::expr::Expr;
    type Op = crate::domain::ts_module::binary_op::BinaryOp;
    let fixed = crate::domain::ts_module::member_name::MemberName::fixed;
    let read = || value.expr().clone();
    let is_object = Expr::binary(
      Op::StrictEquals,
      Expr::type_of(read()),
      Expr::string("object"),
    );
    let not_null = Expr::binary(Op::StrictNotEquals, read(), Expr::null());
    let has_own = Expr::method_call(
      Expr::member(
        Expr::member(Expr::ident(object.name().clone()), fixed("prototype")),
        fixed("hasOwnProperty"),
      ),
      fixed("call"),
      std::vec![read(), Expr::string(key)],
    );
    let test = Expr::binary(Op::And, Expr::binary(Op::And, is_object, not_null), has_own);
    let field = Expr::method_call(
      Expr::ident(reflect.name().clone()),
      fixed(crate::domain::ts_module::host_member::GET),
      std::vec![read(), Expr::string(key)],
    );
    let refs = [value.refs(), &[object, reflect]].concat();
    std::result::Result::Ok(crate::rust::ex::Ex::from_parts(
      Expr::as_type(
        Expr::conditional(test, field, Expr::null()),
        crate::domain::ts_module::types::TsType::Unknown,
      ),
      refs,
    ))
  }
}
