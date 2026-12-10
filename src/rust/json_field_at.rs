//! A typed read of the field of a `JsonValue` named by a run-time key, itself a `JsonValue`: the field when the value
//! is an object that holds the key as its OWN property, else `null`, as `Block::json_field` reads a constant key. An
//! inherited name (`__proto__`, `constructor`, `toString`) never comes through, it never throws, and a missing key
//! is `null`, never `undefined`, so the read is still JSON data; a guard (`Block::guard_boolean`) narrows it next.
//!
//! Revision History
//! - 2026-12-10T13:17:49Z @AI(typewright-v1 G11-G14 for the STC popup, on the owner's word "CODE EVERYTHING WE CAN!"): NEW (G15).
//! - 2026-12-10T13:45:13Z @AI(typewright-v1 G11-G14 for the STC popup, on the owner's word "CODE EVERYTHING WE CAN!"): the read's doc says a missing key gives `null`, never `undefined` (the owner's acceptance of the null read).

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `(typeof value === 'object' && value !== null && Object.prototype.hasOwnProperty.call(value, key) ?
  /// Reflect.get(value, key) : null) as unknown`. A missing key gives `null`, never `undefined`, as do a `value` that
  /// is not an object and an inherited name, so the result is still JSON data. `value` and `key` are declared names,
  /// because the read names `value` four times and `key` twice: a key computed in place could give the guard one name
  /// and the read another.
  /// `Object` and `Reflect` are the root scope's, which no script declares.
  ///
  /// # Errors
  ///
  /// An out-of-scope `value` or `key`.
  pub fn json_field_at(
    &mut self,
    value: &crate::rust::var::Var<'s, crate::rust::json_value::JsonValue>,
    key: &crate::rust::var::Var<'s, crate::rust::ts_string::TsString>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::json_value::JsonValue>,
    crate::error::build_error::BuildError,
  > {
    self.scope.check(value.refs())?;
    self.scope.check(key.refs())?;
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
      std::vec![read(), key.expr().clone()],
    );
    let test = Expr::binary(Op::And, Expr::binary(Op::And, is_object, not_null), has_own);
    let field = Expr::method_call(
      Expr::ident(reflect.name().clone()),
      fixed(crate::domain::ts_module::host_member::GET),
      std::vec![read(), key.expr().clone()],
    );
    let refs = [value.refs(), key.refs(), &[object, reflect]].concat();
    std::result::Result::Ok(crate::rust::ex::Ex::from_parts(
      Expr::as_type(
        Expr::conditional(test, field, Expr::null()),
        crate::domain::ts_module::types::TsType::Unknown,
      ),
      refs,
    ))
  }
}
