//! `Block`: the statements of one function body, built under the typing and scope rules.
//!
//! A block is the only place a statement can be written. Every statement it accepts has been
//! checked: each declaration it reads is in a scope that is still open (`OutOfScope` otherwise), a
//! new name is not already visible (`Redeclared` otherwise), and every operand has the type its
//! position wants (a Rust compile error otherwise). The type `R` is the enclosing function's return
//! type; the early-return guards exist only in a `void` block, so `return;` can never contradict a
//! signature.
//!
//! Narrowing is a statement, not a cast: `guard_instance_of` and `guard_not_null` push the
//! `if (...) { return; }` TypeScript itself narrows on, and hand back a NEW handle of the narrowed
//! type. That handle is valid only in the block that proved it, so it cannot outlive the proof.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): NEW. Constants, expression statements, `if`,
//!   zero-parameter `void` arrows, typed event listeners, member assignment and the two guards.
//! - 2026-10-23T00:40:00Z @AI(PRD-875-EXT TW-4): the narrowing forms the shipped `ended` and `play`
//!   listeners need: `if_instance_of` (narrow inside an `if`), `if_unknown_function` (narrow an
//!   `unknown` to `Function`), `null_or` (`x === null || <rhs using x narrowed>`) and
//!   `guard_instance_of_or` (an early-return guard with an extra bail condition on the narrowed
//!   value); plus `global_this` and `reflect_get` for `Reflect.get(globalThis, key)`.
//! - 2026-11-06T01:05:04Z @AI(PRD-875-EXT D0): the `addEventListener` member name is the `host_member::ADD_EVENT_LISTENER` const, not a string literal.
//! - 2026-11-18T21:50:53Z @AI(PRD-875-EXT TW-11, typed index, on Scott's ruling "Typed index + Trusted Types"): `array` (an array literal of one or more `T`) and `guard_defined` (`if (subject === undefined) { return; }`); two tests.
//! - 2026-11-19T00:03:26Z @AI(PRD-875-EXT TW-11, record read, on Scott's rulings "Own-property guard" and "Annotated const"): `record` (`const name: Record<string, T> = { ... };`, the one annotated `const`; a `__proto__` key and a key written twice refused) and `record_get` (`Object.prototype.hasOwnProperty.call(r, k) ? r[k] : undefined`, `T | undefined`, r and k declared names); three tests.
//! - 2026-11-19T02:26:37Z @AI(PRD-875-EXT TW-11, write contract, on Scott's rulings "All three" and "Annotated const" (the map card)): `map` (`const name: Map<string, T> = new Map();`); two tests.
//! - 2026-11-19T02:34:36Z @AI(PRD-875-EXT TW-11, write contract, on Scott's rulings "All three" and "Write only; reads guarded"): `if_slot` (`if (Number.isInteger(i) && i >= 0 && i < a.length) { body }`, the body holding a `Slot`) and `set_slot` (`a[i] = v;`); one test (the slot's escape is a compile-fail case, `slot_escapes_the_check`).
//! - 2026-11-19T03:11:47Z @AI(PRD-875-EXT TW-11, write contract, on Scott's rulings "All three", "Typed key, no guard", "Object type" and "Read and write"): `keyed_record` (`const name: { a: T; b: T } = { a: …, b: … };`, returning a `KeyedRecord`) and `set_key` (`record[key] = value;`, no run-time check).

/// The statements of one function body.
pub struct Block<'s, 'b, R: crate::domain::typed::ty::Ty> {
  scope: &'b mut crate::domain::typed::scope::Scope<'s>,
  stmts: std::vec::Vec<crate::domain::ts_module::stmt::Stmt>,
  ret: std::marker::PhantomData<fn(R) -> R>,
}

impl<'s, 'b, R: crate::domain::typed::ty::Ty> Block<'s, 'b, R> {
  /// The root block of a script.
  pub(crate) fn root(scope: &'b mut crate::domain::typed::scope::Scope<'s>) -> Block<'s, 'b, R> {
    Block {
      scope,
      stmts: std::vec::Vec::new(),
      ret: std::marker::PhantomData,
    }
  }

  /// The statements built so far, in order.
  pub(crate) fn into_stmts(self) -> std::vec::Vec<crate::domain::ts_module::stmt::Stmt> {
    self.stmts
  }

  /// The ambient `document`.
  pub fn document(
    &self,
  ) -> crate::domain::typed::var::Var<'s, crate::domain::typed::document::Document> {
    self.scope.document()
  }

  /// The ambient `globalThis`.
  pub fn global_this(
    &self,
  ) -> crate::domain::typed::var::Var<'s, crate::domain::typed::global_this::GlobalThis> {
    self.scope.global_this()
  }

  /// `Reflect.get(target, key)`: reads a property of `target` by name. Its type is `unknown` (the DOM
  /// library says `any`; `unknown` is stricter and prints the same), so using the result needs a
  /// narrowing, exactly as TypeScript demands.
  pub fn reflect_get(
    &self,
    target: &crate::domain::typed::var::Var<'s, crate::domain::typed::global_this::GlobalThis>,
    key: &crate::domain::typed::ex::Ex<'s, crate::domain::typed::ts_string::TsString>,
  ) -> std::result::Result<
    crate::domain::typed::ex::Ex<'s, crate::domain::typed::unknown::Unknown>,
    crate::error::build_error::BuildError,
  > {
    let reflect = self.scope.reflect_ref();
    let call = crate::domain::ts_module::expr::Expr::method_call(
      crate::domain::ts_module::expr::Expr::ident(reflect.name().clone()),
      crate::domain::ts_module::member_name::MemberName::new("get")?,
      std::vec![target.expr().clone(), key.expr().clone()],
    );
    let mut refs = std::vec![reflect];
    refs.extend(target.refs().iter().cloned());
    refs.extend(key.refs().iter().cloned());
    std::result::Result::Ok(crate::domain::typed::ex::Ex::from_parts(call, refs))
  }

  /// `if (subject instanceof C) { body }`: `body` gets `subject` as a `C`, in its own scope only.
  pub fn if_instance_of<P, C, F>(
    &mut self,
    subject: &crate::domain::typed::var::Var<'s, crate::domain::typed::nullable::Nullable<P>>,
    then: F,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>
  where
    P: crate::domain::typed::non_null::NonNull,
    C: crate::domain::typed::instance_class::InstanceClass
      + crate::domain::typed::extends::Extends<P>,
    F: FnOnce(
      &mut Block<'s, '_, R>,
      &crate::domain::typed::var::Var<'s, C>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self.scope.check(subject.refs())?;
    let test = crate::domain::ts_module::expr::Expr::binary(
      crate::domain::ts_module::binary_op::BinaryOp::InstanceOf,
      subject.expr().clone(),
      <C as crate::domain::typed::instance_class::InstanceClass>::class_read(),
    );
    let name = subject.name().clone();
    let (consequent, free) = self.framed(|me| {
      let alias = me.scope.alias();
      let narrowed: crate::domain::typed::var::Var<'s, C> =
        crate::domain::typed::var::Var::declared(name, alias);
      let mut inner = me.child::<R>();
      then(&mut inner, &narrowed)?;
      std::result::Result::Ok(inner.stmts)
    })?;
    let mut refs = subject.refs().to_vec();
    refs.extend(free);
    self.push(
      crate::domain::ts_module::stmt::Stmt::If {
        test,
        consequent,
        alternate: std::option::Option::None,
      },
      &refs,
    )
  }

  /// `if (subject instanceof Function) { body }`: `body` gets `subject` as a `Function`, in its own
  /// scope only.
  pub fn if_unknown_function<F>(
    &mut self,
    subject: &crate::domain::typed::var::Var<'s, crate::domain::typed::unknown::Unknown>,
    then: F,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>
  where
    F: FnOnce(
      &mut Block<'s, '_, R>,
      &crate::domain::typed::var::Var<'s, crate::domain::typed::any_function::AnyFunction>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self.scope.check(subject.refs())?;
    let function = self.scope.function_ref();
    let test = crate::domain::ts_module::expr::Expr::binary(
      crate::domain::ts_module::binary_op::BinaryOp::InstanceOf,
      subject.expr().clone(),
      crate::domain::ts_module::expr::Expr::ident(function.name().clone()),
    );
    let name = subject.name().clone();
    let (consequent, free) = self.framed(|me| {
      let alias = me.scope.alias();
      let narrowed: crate::domain::typed::var::Var<
        's,
        crate::domain::typed::any_function::AnyFunction,
      > = crate::domain::typed::var::Var::declared(name, alias);
      let mut inner = me.child::<R>();
      then(&mut inner, &narrowed)?;
      std::result::Result::Ok(inner.stmts)
    })?;
    let mut refs = subject.refs().to_vec();
    refs.push(function);
    refs.extend(free);
    self.push(
      crate::domain::ts_module::stmt::Stmt::If {
        test,
        consequent,
        alternate: std::option::Option::None,
      },
      &refs,
    )
  }

  /// `subject === null || <rhs>`, where `rhs` sees `subject` as a `P` (TypeScript narrows the right
  /// side of `||` after the null test). The narrowing lives for `rhs` only: it is made in a frame that
  /// closes before this returns, so the narrowed handle cannot be used afterwards.
  pub fn null_or<P, F>(
    &mut self,
    subject: &crate::domain::typed::var::Var<'s, crate::domain::typed::nullable::Nullable<P>>,
    rhs: F,
  ) -> std::result::Result<
    crate::domain::typed::ex::Ex<'s, crate::domain::typed::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  >
  where
    P: crate::domain::typed::non_null::NonNull,
    F: FnOnce(
      &crate::domain::typed::var::Var<'s, P>,
    ) -> std::result::Result<
      crate::domain::typed::ex::Ex<'s, crate::domain::typed::ts_boolean::TsBoolean>,
      crate::error::build_error::BuildError,
    >,
  {
    self.scope.check(subject.refs())?;
    let name = subject.name().clone();
    let left = subject.is_null();
    let ((right_expr, right_refs), _free) = self.framed(|me| {
      let alias = me.scope.alias();
      let narrowed: crate::domain::typed::var::Var<'s, P> =
        crate::domain::typed::var::Var::declared(name, alias);
      let right = rhs(&narrowed)?;
      me.scope.check(right.refs())?;
      let outer: std::vec::Vec<crate::domain::typed::decl_ref::DeclRef> = right
        .refs()
        .iter()
        .filter(|used| used.id() != alias)
        .cloned()
        .collect();
      std::result::Result::Ok((right.expr().clone(), outer))
    })?;
    let expr = crate::domain::ts_module::expr::Expr::binary(
      crate::domain::ts_module::binary_op::BinaryOp::Or,
      left.expr().clone(),
      right_expr,
    );
    std::result::Result::Ok(crate::domain::typed::ex::Ex::from_parts(
      expr,
      [left.refs(), &right_refs[..]].concat(),
    ))
  }

  /// A string literal (any text; the one encoder makes it safe to print).
  pub fn string(
    &self,
    value: &str,
  ) -> crate::domain::typed::ex::Ex<'s, crate::domain::typed::ts_string::TsString> {
    crate::domain::typed::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::string(value),
      std::vec::Vec::new(),
    )
  }

  /// A number literal.
  pub fn number(
    &self,
    value: f64,
  ) -> crate::domain::typed::ex::Ex<'s, crate::domain::typed::ts_number::TsNumber> {
    crate::domain::typed::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::number(value),
      std::vec::Vec::new(),
    )
  }

  /// `true` or `false`.
  pub fn boolean(
    &self,
    value: bool,
  ) -> crate::domain::typed::ex::Ex<'s, crate::domain::typed::ts_boolean::TsBoolean> {
    crate::domain::typed::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::boolean(value),
      std::vec::Vec::new(),
    )
  }

  /// `[first, rest...]`: an array of `T`. At least one element, so TypeScript infers `T[]` for the unannotated
  /// `const` that holds it.
  pub fn array<T: crate::domain::typed::ty::Ty>(
    &self,
    first: &crate::domain::typed::ex::Ex<'s, T>,
    rest: &[&crate::domain::typed::ex::Ex<'s, T>],
  ) -> crate::domain::typed::ex::Ex<'s, crate::domain::typed::ts_array::TsArray<T>> {
    let items = std::iter::once(first).chain(rest.iter().copied());
    let mut exprs = std::vec::Vec::new();
    let mut refs = std::vec::Vec::new();
    for item in items {
      exprs.push(item.expr().clone());
      refs.extend(item.refs().iter().cloned());
    }
    crate::domain::typed::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::array(exprs),
      refs,
    )
  }

  /// `const name: Record<string, T> = { key: value, ... };`: declares a record of `T` holding `entries` in order, and
  /// returns its handle. This is the one `const` the typed layer annotates (Scott's ruling "Annotated const"):
  /// TypeScript infers a closed object type for the literal, which a run-time string key cannot read, so the
  /// annotation, derived from the marker, says what the record is. A `__proto__` key is refused (it would set the
  /// prototype, `Print`), and so is a key written twice (`DuplicateKey`).
  pub fn record<T: crate::domain::typed::ty::Ty>(
    &mut self,
    name: &str,
    entries: &[(&str, &crate::domain::typed::ex::Ex<'s, T>)],
  ) -> std::result::Result<
    crate::domain::typed::var::Var<'s, crate::domain::typed::ts_record::TsRecord<T>>,
    crate::error::build_error::BuildError,
  > {
    let annotation =
      <crate::domain::typed::ts_record::TsRecord<T> as crate::domain::typed::ty::Ty>::ts_type()
        .ok_or_else(|| crate::error::build_error::BuildError::Unannotatable {
          ident: std::string::String::from(name),
        })?;
    let mut fields = std::vec::Vec::with_capacity(entries.len());
    let mut refs = std::vec::Vec::new();
    for (index, (key, value)) in entries.iter().enumerate() {
      if entries[..index].iter().any(|(earlier, _)| earlier == key) {
        return std::result::Result::Err(crate::error::build_error::BuildError::DuplicateKey {
          key: std::string::String::from(*key),
        });
      }
      fields.push((*key, value.expr().clone()));
      refs.extend(value.refs().iter().cloned());
    }
    let init = crate::domain::ts_module::expr::Expr::object(fields)?;
    self.scope.check(&refs)?;
    let (ident, id) = self.scope.declare(name)?;
    let binding = crate::domain::ts_module::binding::Binding::typed(ident.clone(), annotation);
    self.push(
      crate::domain::ts_module::stmt::Stmt::Const { binding, init },
      &refs,
    )?;
    std::result::Result::Ok(crate::domain::typed::var::Var::declared(ident, id))
  }

  /// `const name: Map<string, T> = new Map();`: declares an empty map of `T` and returns its handle. Annotated, like a
  /// record (Scott's ruling "Annotated const"): `new Map()` alone is `Map<any, any>`. A map is where a key from
  /// outside goes (`TsMap`): `set` is safe for every key, `__proto__` included.
  pub fn map<T: crate::domain::typed::ty::Ty>(
    &mut self,
    name: &str,
  ) -> std::result::Result<
    crate::domain::typed::var::Var<'s, crate::domain::typed::ts_map::TsMap<T>>,
    crate::error::build_error::BuildError,
  > {
    let annotation =
      <crate::domain::typed::ts_map::TsMap<T> as crate::domain::typed::ty::Ty>::ts_type()
        .ok_or_else(|| crate::error::build_error::BuildError::Unannotatable {
          ident: std::string::String::from(name),
        })?;
    let constructor = self.scope.map_ref();
    let init = crate::domain::ts_module::expr::Expr::construct(
      crate::domain::ts_module::expr::Expr::ident(constructor.name().clone()),
      std::vec::Vec::new(),
    );
    let (ident, id) = self.scope.declare(name)?;
    let binding = crate::domain::ts_module::binding::Binding::typed(ident.clone(), annotation);
    self.push(
      crate::domain::ts_module::stmt::Stmt::Const { binding, init },
      &[constructor],
    )?;
    std::result::Result::Ok(crate::domain::typed::var::Var::declared(ident, id))
  }

  /// `if (Number.isInteger(index) && index >= 0 && index < array.length) { body }`: `body` gets the slot
  /// `array[index]`, proved in bounds, in its own scope only (Scott's rulings "All three" and "Write only; reads
  /// guarded"). The array and the index are declared names, because the check reads each of them again.
  pub fn if_slot<T, F>(
    &mut self,
    array: &crate::domain::typed::var::Var<'s, crate::domain::typed::ts_array::TsArray<T>>,
    index: &crate::domain::typed::var::Var<'s, crate::domain::typed::ts_number::TsNumber>,
    body: F,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>
  where
    T: crate::domain::typed::ty::Ty,
    F: FnOnce(
      &mut Block<'s, '_, R>,
      &crate::domain::typed::slot::Slot<'s, T>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    let number = self.scope.number_ref();
    let integer = crate::domain::ts_module::expr::Expr::method_call(
      crate::domain::ts_module::expr::Expr::ident(number.name().clone()),
      crate::domain::ts_module::member_name::MemberName::new("isInteger")?,
      std::vec![index.expr().clone()],
    );
    let non_negative = crate::domain::ts_module::expr::Expr::binary(
      crate::domain::ts_module::binary_op::BinaryOp::GreaterThanOrEqual,
      index.expr().clone(),
      crate::domain::ts_module::expr::Expr::number(0.0),
    );
    let below_length = crate::domain::ts_module::expr::Expr::binary(
      crate::domain::ts_module::binary_op::BinaryOp::LessThan,
      index.expr().clone(),
      crate::domain::ts_module::expr::Expr::member(
        array.expr().clone(),
        crate::domain::ts_module::member_name::MemberName::new("length")?,
      ),
    );
    let test = crate::domain::ts_module::expr::Expr::binary(
      crate::domain::ts_module::binary_op::BinaryOp::And,
      crate::domain::ts_module::expr::Expr::binary(
        crate::domain::ts_module::binary_op::BinaryOp::And,
        integer,
        non_negative,
      ),
      below_length,
    );
    let mut read = array.refs().to_vec();
    read.extend(index.refs().iter().cloned());
    let target = crate::domain::ts_module::reference::Reference::index(
      array.expr().clone(),
      crate::domain::ts_module::index_key::IndexKey::computed(index.expr().clone()),
    );
    let slot = crate::domain::typed::slot::Slot::proved(target, read.clone());
    let (consequent, free) = self.framed(|me| {
      let mut inner = me.child::<R>();
      body(&mut inner, &slot)?;
      std::result::Result::Ok(inner.stmts)
    })?;
    let mut refs = std::vec![number];
    refs.extend(read);
    refs.extend(free);
    self.push(
      crate::domain::ts_module::stmt::Stmt::If {
        test,
        consequent,
        alternate: std::option::Option::None,
      },
      &refs,
    )
  }

  /// `array[index] = value;`, through a slot `if_slot` proved. The slot exists only inside that check's body.
  pub fn set_slot<T: crate::domain::typed::ty::Ty>(
    &mut self,
    slot: &crate::domain::typed::slot::Slot<'s, T>,
    value: &crate::domain::typed::ex::Ex<'s, T>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    self.push(
      crate::domain::ts_module::stmt::Stmt::Expression(
        crate::domain::ts_module::expr::Expr::assign(slot.target().clone(), value.expr().clone()),
      ),
      &[slot.refs(), value.refs()].concat(),
    )
  }

  /// `const name: { key: T; … } = { key: value, … };`: declares a keyed record, an object whose keys are exactly
  /// `entries`' keys, and returns its handle (Scott's rulings "All three", "Typed key, no guard", "Object type" and
  /// "Read and write"). A key is a member name; a `__proto__` key is `BuildError::Print`, a key written twice
  /// `DuplicateKey`, a `T` with no spelling `Unannotatable`. Its keys come from the handle only, so a write
  /// (`set_key`) or a read (`RecordKey::get`) needs no run-time check.
  pub fn keyed_record<T: crate::domain::typed::ty::Ty>(
    &mut self,
    name: &str,
    entries: &[(&str, &crate::domain::typed::ex::Ex<'s, T>)],
  ) -> std::result::Result<
    crate::domain::typed::keyed_record::KeyedRecord<'s, T>,
    crate::error::build_error::BuildError,
  > {
    let value_type = <T as crate::domain::typed::ty::Ty>::ts_type().ok_or_else(|| {
      crate::error::build_error::BuildError::Unannotatable {
        ident: std::string::String::from(name),
      }
    })?;
    let mut members = std::vec::Vec::with_capacity(entries.len());
    let mut fields = std::vec::Vec::with_capacity(entries.len());
    let mut keys = std::vec::Vec::with_capacity(entries.len());
    let mut refs = std::vec::Vec::new();
    for (index, (key, value)) in entries.iter().enumerate() {
      if entries[..index].iter().any(|(earlier, _)| earlier == key) {
        return std::result::Result::Err(crate::error::build_error::BuildError::DuplicateKey {
          key: std::string::String::from(*key),
        });
      }
      members.push(crate::domain::ts_module::type_member::TypeMember::required(
        crate::domain::ts_module::member_name::MemberName::new(key)?,
        value_type.clone(),
      ));
      fields.push((*key, value.expr().clone()));
      keys.push(std::string::String::from(*key));
      refs.extend(value.refs().iter().cloned());
    }
    let init = crate::domain::ts_module::expr::Expr::object(fields)?;
    self.scope.check(&refs)?;
    let (ident, id) = self.scope.declare(name)?;
    let binding = crate::domain::ts_module::binding::Binding::typed(
      ident.clone(),
      crate::domain::ts_module::types::TsType::object(members),
    );
    self.push(
      crate::domain::ts_module::stmt::Stmt::Const { binding, init },
      &refs,
    )?;
    std::result::Result::Ok(crate::domain::typed::keyed_record::KeyedRecord::declared(
      ident, id, keys,
    ))
  }

  /// `record[key] = value;`: a write to a keyed record at one of its own keys. The key is typed by the record's
  /// key set, so the write needs no run-time check (Scott's ruling "Typed key, no guard").
  pub fn set_key<T: crate::domain::typed::ty::Ty>(
    &mut self,
    key: &crate::domain::typed::record_key::RecordKey<'s, T>,
    value: &crate::domain::typed::ex::Ex<'s, T>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    self.push(
      crate::domain::ts_module::stmt::Stmt::Expression(
        crate::domain::ts_module::expr::Expr::assign(key.target(), value.expr().clone()),
      ),
      &[key.refs(), value.refs()].concat(),
    )
  }

  /// `Object.prototype.hasOwnProperty.call(record, key) ? record[key] : undefined`: the record's own value at `key`,
  /// or `undefined` (Scott's ruling "Own-property guard"). A key the record does not hold as its OWN property,
  /// `toString` or `__proto__` among them, reads `undefined`, never what the prototype holds. The record and the key
  /// are declared names, so reading each twice has no effect.
  pub fn record_get<T: crate::domain::typed::non_null::NonNull>(
    &self,
    record: &crate::domain::typed::var::Var<'s, crate::domain::typed::ts_record::TsRecord<T>>,
    key: &crate::domain::typed::var::Var<'s, crate::domain::typed::ts_string::TsString>,
  ) -> std::result::Result<
    crate::domain::typed::ex::Ex<'s, crate::domain::typed::or_undefined::OrUndefined<T>>,
    crate::error::build_error::BuildError,
  > {
    let object = self.scope.object_ref();
    let has_own = crate::domain::ts_module::expr::Expr::method_call(
      crate::domain::ts_module::expr::Expr::member(
        crate::domain::ts_module::expr::Expr::member(
          crate::domain::ts_module::expr::Expr::ident(object.name().clone()),
          crate::domain::ts_module::member_name::MemberName::new("prototype")?,
        ),
        crate::domain::ts_module::member_name::MemberName::new("hasOwnProperty")?,
      ),
      crate::domain::ts_module::member_name::MemberName::new("call")?,
      std::vec![record.expr().clone(), key.expr().clone()],
    );
    let read = crate::domain::ts_module::expr::Expr::index(
      record.expr().clone(),
      crate::domain::ts_module::index_key::IndexKey::computed(key.expr().clone()),
    );
    let mut refs = std::vec![object];
    refs.extend(record.refs().iter().cloned());
    refs.extend(key.refs().iter().cloned());
    std::result::Result::Ok(crate::domain::typed::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::conditional(
        has_own,
        read,
        crate::domain::ts_module::expr::Expr::undefined(),
      ),
      refs,
    ))
  }

  /// `const name = init;`: declares `name` (refused when already visible) and returns its handle.
  /// A constant is never annotated: TypeScript infers it, which is the shipped convention.
  pub fn constant<T: crate::domain::typed::ty::Ty>(
    &mut self,
    name: &str,
    init: &crate::domain::typed::ex::Ex<'s, T>,
  ) -> std::result::Result<
    crate::domain::typed::var::Var<'s, T>,
    crate::error::build_error::BuildError,
  > {
    self.scope.check(init.refs())?;
    let (ident, id) = self.scope.declare(name)?;
    let binding = crate::domain::ts_module::binding::Binding::untyped(ident.clone());
    self.push(
      crate::domain::ts_module::stmt::Stmt::Const {
        binding,
        init: init.expr().clone(),
      },
      init.refs(),
    )?;
    std::result::Result::Ok(crate::domain::typed::var::Var::declared(ident, id))
  }

  /// `expression;` as a statement.
  pub fn run<T: crate::domain::typed::ty::Ty>(
    &mut self,
    expression: &crate::domain::typed::ex::Ex<'s, T>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    self.push(
      crate::domain::ts_module::stmt::Stmt::Expression(expression.expr().clone()),
      expression.refs(),
    )
  }

  /// `if (test) { body }`: `body` builds the consequent in a new scope.
  pub fn if_<F>(
    &mut self,
    test: &crate::domain::typed::ex::Ex<'s, crate::domain::typed::ts_boolean::TsBoolean>,
    body: F,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>
  where
    F: FnOnce(
      &mut Block<'s, '_, R>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self.scope.check(test.refs())?;
    let (consequent, free) = self.nested::<R, F>(body)?;
    let mut refs = test.refs().to_vec();
    refs.extend(free);
    self.push(
      crate::domain::ts_module::stmt::Stmt::If {
        test: test.expr().clone(),
        consequent,
        alternate: std::option::Option::None,
      },
      &refs,
    )
  }

  /// `(): void => { body }`: a function of no parameters that returns nothing.
  pub fn void_arrow<F>(
    &mut self,
    body: F,
  ) -> std::result::Result<
    crate::domain::typed::ex::Ex<
      's,
      crate::domain::typed::fn0::Fn0<crate::domain::typed::ts_void::TsVoid>,
    >,
    crate::error::build_error::BuildError,
  >
  where
    F: FnOnce(
      &mut Block<'s, '_, crate::domain::typed::ts_void::TsVoid>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    let (stmts, free) = self.nested::<crate::domain::typed::ts_void::TsVoid, F>(body)?;
    let arrow = crate::domain::ts_module::expr::Expr::arrow(
      std::vec::Vec::new(),
      <crate::domain::typed::ts_void::TsVoid as crate::domain::typed::ty::Ty>::ts_type(),
      stmts,
    );
    std::result::Result::Ok(crate::domain::typed::ex::Ex::from_parts(arrow, free))
  }

  /// `target.addEventListener('name', (param: Event): void => { handler }, capture);`.
  ///
  /// The event name and the parameter's type come from `key`, so the handler's parameter is the
  /// event the name delivers and nothing else. The parameter is annotated from its type; a type the
  /// model cannot spell yet is refused as `Unannotatable`.
  pub fn add_event_listener<E, F>(
    &mut self,
    target: &crate::domain::typed::var::Var<'s, crate::domain::typed::document::Document>,
    _key: E,
    param: &str,
    capture: bool,
    handler: F,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>
  where
    E: crate::domain::typed::event_key::EventKey,
    F: FnOnce(
      &mut Block<'s, '_, crate::domain::typed::ts_void::TsVoid>,
      &crate::domain::typed::var::Var<'s, E::Event>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self.scope.check(target.refs())?;
    let ((ident, annotation, body), free) =
      self.framed(|me| me.listener_body::<E, F>(param, handler))?;
    let listener = crate::domain::ts_module::expr::Expr::arrow(
      std::vec![crate::domain::ts_module::binding::Binding::typed(
        ident, annotation
      )],
      <crate::domain::typed::ts_void::TsVoid as crate::domain::typed::ty::Ty>::ts_type(),
      body,
    );
    let call = crate::domain::ts_module::expr::Expr::method_call(
      target.expr().clone(),
      crate::domain::ts_module::member_name::MemberName::new(
        crate::domain::ts_module::host_member::ADD_EVENT_LISTENER,
      )?,
      std::vec![
        crate::domain::ts_module::expr::Expr::string(
          <E as crate::domain::typed::event_key::EventKey>::NAME
        ),
        listener,
        crate::domain::ts_module::expr::Expr::boolean(capture),
      ],
    );
    let mut refs = target.refs().to_vec();
    refs.extend(free);
    self.push(
      crate::domain::ts_module::stmt::Stmt::Expression(call),
      &refs,
    )
  }

  /// `object.property = value;`; only the interface setters call this.
  pub(crate) fn assign_member<T: crate::domain::typed::ty::Ty, V: crate::domain::typed::ty::Ty>(
    &mut self,
    object: &crate::domain::typed::ex::Ex<'s, T>,
    property: &str,
    value: &crate::domain::typed::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    let member = crate::domain::ts_module::member_name::MemberName::new(property)?;
    let place =
      crate::domain::ts_module::reference::Reference::member(object.expr().clone(), member);
    let refs = [object.refs(), value.refs()].concat();
    self.push(
      crate::domain::ts_module::stmt::Stmt::Expression(
        crate::domain::ts_module::expr::Expr::assign(place, value.expr().clone()),
      ),
      &refs,
    )
  }

  /// Appends `stmt` after checking that every declaration it reads is in an open scope.
  fn push(
    &mut self,
    stmt: crate::domain::ts_module::stmt::Stmt,
    refs: &[crate::domain::typed::decl_ref::DeclRef],
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    self.scope.check(refs)?;
    self.scope.record_used(refs);
    self.stmts.push(stmt);
    std::result::Result::Ok(())
  }

  /// A new, empty block over the same scope, for a nested body.
  fn child<Q: crate::domain::typed::ty::Ty>(&mut self) -> Block<'s, '_, Q> {
    Block {
      scope: &mut *self.scope,
      stmts: std::vec::Vec::new(),
      ret: std::marker::PhantomData,
    }
  }

  /// Runs `build` inside a new frame, closing the frame even when `build` refuses, and returns
  /// what it built with the outer declarations the closed frame read.
  fn framed<T, F>(
    &mut self,
    build: F,
  ) -> std::result::Result<
    (T, std::vec::Vec<crate::domain::typed::decl_ref::DeclRef>),
    crate::error::build_error::BuildError,
  >
  where
    F: FnOnce(
      &mut Block<'s, 'b, R>,
    ) -> std::result::Result<T, crate::error::build_error::BuildError>,
  {
    self.scope.push_frame();
    let built = build(self);
    let free = self.scope.pop_frame();
    let value = built?;
    std::result::Result::Ok((value, free))
  }

  /// Builds a nested body of return type `Q` in a new frame.
  fn nested<Q, F>(
    &mut self,
    body: F,
  ) -> std::result::Result<
    (
      std::vec::Vec<crate::domain::ts_module::stmt::Stmt>,
      std::vec::Vec<crate::domain::typed::decl_ref::DeclRef>,
    ),
    crate::error::build_error::BuildError,
  >
  where
    Q: crate::domain::typed::ty::Ty,
    F: FnOnce(
      &mut Block<'s, '_, Q>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self.framed(|me| {
      let mut inner = me.child::<Q>();
      body(&mut inner)?;
      std::result::Result::Ok(inner.stmts)
    })
  }

  /// Declares the listener's parameter in the open frame and runs the handler over a `void` block.
  fn listener_body<E, F>(
    &mut self,
    param: &str,
    handler: F,
  ) -> std::result::Result<
    (
      crate::domain::js_literal::js_ident::JsIdent,
      crate::domain::ts_module::types::TsType,
      std::vec::Vec<crate::domain::ts_module::stmt::Stmt>,
    ),
    crate::error::build_error::BuildError,
  >
  where
    E: crate::domain::typed::event_key::EventKey,
    F: FnOnce(
      &mut Block<'s, '_, crate::domain::typed::ts_void::TsVoid>,
      &crate::domain::typed::var::Var<'s, E::Event>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    let (ident, id) = self.scope.declare(param)?;
    let annotation = <E::Event as crate::domain::typed::ty::Ty>::ts_type().ok_or_else(|| {
      crate::error::build_error::BuildError::Unannotatable {
        ident: std::string::String::from(ident.as_str()),
      }
    })?;
    let event: crate::domain::typed::var::Var<'s, E::Event> =
      crate::domain::typed::var::Var::declared(ident.clone(), id);
    let mut inner = self.child::<crate::domain::typed::ts_void::TsVoid>();
    handler(&mut inner, &event)?;
    std::result::Result::Ok((ident, annotation, inner.stmts))
  }
}

impl<'s, 'b> Block<'s, 'b, crate::domain::typed::ts_void::TsVoid> {
  /// `return;`.
  pub fn bail(&mut self) -> std::result::Result<(), crate::error::build_error::BuildError> {
    self.push(
      crate::domain::ts_module::stmt::Stmt::Return(std::option::Option::None),
      &[],
    )
  }

  /// `if (!(subject instanceof C)) { return; }`, then `subject` as a `C`.
  ///
  /// `C` must be a subtype of the type `subject` may hold, so the test can only narrow. The handle
  /// returned reads the same name and is valid in this block only.
  pub fn guard_instance_of<P, C>(
    &mut self,
    subject: &crate::domain::typed::var::Var<'s, crate::domain::typed::nullable::Nullable<P>>,
  ) -> std::result::Result<
    crate::domain::typed::var::Var<'s, C>,
    crate::error::build_error::BuildError,
  >
  where
    P: crate::domain::typed::non_null::NonNull,
    C: crate::domain::typed::instance_class::InstanceClass
      + crate::domain::typed::extends::Extends<P>,
  {
    let test = crate::domain::ts_module::expr::Expr::logical_not(
      crate::domain::ts_module::expr::Expr::binary(
        crate::domain::ts_module::binary_op::BinaryOp::InstanceOf,
        subject.expr().clone(),
        <C as crate::domain::typed::instance_class::InstanceClass>::class_read(),
      ),
    );
    self.push_early_return(test, subject.refs())?;
    std::result::Result::Ok(self.narrowed(subject))
  }

  /// `if (!(subject instanceof C) || <bail_when>) { return; }`, then `subject` as a `C`: an early-return
  /// guard with an extra bail condition that sees `subject` already narrowed (TypeScript narrows the
  /// right side of `||` after the `instanceof` test, and the rest of the block after the guard).
  pub fn guard_instance_of_or<P, C, F>(
    &mut self,
    subject: &crate::domain::typed::var::Var<'s, crate::domain::typed::nullable::Nullable<P>>,
    bail_when: F,
  ) -> std::result::Result<
    crate::domain::typed::var::Var<'s, C>,
    crate::error::build_error::BuildError,
  >
  where
    P: crate::domain::typed::non_null::NonNull,
    C: crate::domain::typed::instance_class::InstanceClass
      + crate::domain::typed::extends::Extends<P>,
    F: FnOnce(
      &crate::domain::typed::var::Var<'s, C>,
    ) -> std::result::Result<
      crate::domain::typed::ex::Ex<'s, crate::domain::typed::ts_boolean::TsBoolean>,
      crate::error::build_error::BuildError,
    >,
  {
    self.scope.check(subject.refs())?;
    let narrowed: crate::domain::typed::var::Var<'s, C> = self.narrowed(subject);
    let extra = bail_when(&narrowed)?;
    let not_instance = crate::domain::ts_module::expr::Expr::logical_not(
      crate::domain::ts_module::expr::Expr::binary(
        crate::domain::ts_module::binary_op::BinaryOp::InstanceOf,
        subject.expr().clone(),
        <C as crate::domain::typed::instance_class::InstanceClass>::class_read(),
      ),
    );
    let test = crate::domain::ts_module::expr::Expr::binary(
      crate::domain::ts_module::binary_op::BinaryOp::Or,
      not_instance,
      extra.expr().clone(),
    );
    let refs = [subject.refs(), extra.refs()].concat();
    self.push_early_return(test, &refs)?;
    std::result::Result::Ok(narrowed)
  }

  /// `if (subject === null) { return; }`, then `subject` as a `P`.
  pub fn guard_not_null<P: crate::domain::typed::non_null::NonNull>(
    &mut self,
    subject: &crate::domain::typed::var::Var<'s, crate::domain::typed::nullable::Nullable<P>>,
  ) -> std::result::Result<
    crate::domain::typed::var::Var<'s, P>,
    crate::error::build_error::BuildError,
  > {
    let test = subject.is_null();
    self.push_early_return(test.expr().clone(), test.refs())?;
    std::result::Result::Ok(self.narrowed(subject))
  }

  /// `if (subject === undefined) { return; }`, then `subject` as a `P`.
  pub fn guard_defined<P: crate::domain::typed::non_null::NonNull>(
    &mut self,
    subject: &crate::domain::typed::var::Var<
      's,
      crate::domain::typed::or_undefined::OrUndefined<P>,
    >,
  ) -> std::result::Result<
    crate::domain::typed::var::Var<'s, P>,
    crate::error::build_error::BuildError,
  > {
    let test = subject.is_undefined();
    self.push_early_return(test.expr().clone(), test.refs())?;
    std::result::Result::Ok(self.narrowed(subject))
  }

  /// `if (test) { return; }`.
  fn push_early_return(
    &mut self,
    test: crate::domain::ts_module::expr::Expr,
    refs: &[crate::domain::typed::decl_ref::DeclRef],
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    self.push(
      crate::domain::ts_module::stmt::Stmt::If {
        test,
        consequent: std::vec![crate::domain::ts_module::stmt::Stmt::Return(
          std::option::Option::None
        )],
        alternate: std::option::Option::None,
      },
      refs,
    )
  }

  /// A handle that reads `subject`'s name as an `U`, valid in this block only: the narrowing alias
  /// is declared in this block's frame, so the handle is `OutOfScope` once the block closes.
  fn narrowed<S, U>(
    &mut self,
    subject: &crate::domain::typed::var::Var<'s, S>,
  ) -> crate::domain::typed::var::Var<'s, U>
  where
    S: crate::domain::typed::ty::Ty,
    U: crate::domain::typed::ty::Ty,
  {
    let alias = self.scope.alias();
    crate::domain::typed::var::Var::declared(subject.name().clone(), alias)
  }
}

#[cfg(test)]
mod tests {
  /// An event key whose event type the model cannot spell yet (`EventTarget` has no `DomInterface`).
  /// Only this crate can write one: the key trait is sealed.
  struct Unspelled;

  impl crate::domain::typed::seal::Seal for Unspelled {}

  impl crate::domain::typed::event_key::EventKey for Unspelled {
    type Event = crate::domain::typed::event_target::EventTarget;

    const NAME: &'static str = "unspelled";
  }

  #[test]
  fn a_listener_parameter_the_model_cannot_spell_is_refused() {
    // Test: registering a listener whose event type has no spelling fails as `Unannotatable`
    // naming the parameter.
    // Justification: an annotation is always derived, never guessed or dropped; a type the model
    // cannot spell must force a model addition instead of printing an unannotated parameter.
    let built = crate::domain::typed::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::HouseClassic,
      |b| {
        let document = b.document();
        b.add_event_listener(&document, Unspelled, "event", true, |_h, _event| {
          std::result::Result::Ok(())
        })
      },
    );
    std::assert_eq!(
      built,
      std::result::Result::Err(crate::error::build_error::BuildError::Unannotatable {
        ident: std::string::String::from("event"),
      })
    );
  }

  #[test]
  fn a_failed_body_still_closes_its_frame() {
    // Test: after an `if` body refuses, the refusal is the script's result and the name the body
    // declared is not left behind to poison a later declaration in the same scope.
    // Justification: `framed` pops the frame before it propagates the error.
    let built = crate::domain::typed::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::HouseClassic,
      |b| {
        let yes = b.boolean(true);
        let first = b.if_(&yes, |h| {
          let one = h.number(1.0);
          h.constant("x", &one)?;
          h.constant("x", &one)?;
          std::result::Result::Ok(())
        });
        std::assert!(first.is_err());
        let one = b.number(1.0);
        b.constant("x", &one)?;
        std::result::Result::Ok(())
      },
    );
    std::assert!(built.is_ok(), "{built:?}");
  }

  #[test]
  fn an_empty_void_arrow_prints_the_swallow_handler()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `void_arrow` with an empty body prints `(): void => {}` in TypeScript and `() => {}` in
    // JavaScript.
    // Justification: it is the handled-rejection handler every seam uses; the return annotation is
    // derived from `TsVoid`.
    let module = crate::domain::typed::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::HouseClassic,
      |b| {
        let swallow = b.void_arrow(|_| std::result::Result::Ok(()))?;
        b.constant("swallow", &swallow)?;
        std::result::Result::Ok(())
      },
    )?;
    let artifact = crate::domain::compile_native::compile_native(&module);
    std::assert_eq!(
      artifact.ts(),
      "(function () {\n  const swallow = (): void => {};\n})();\n"
    );
    std::assert_eq!(
      artifact.js(),
      "(function () {\n  const swallow = () => {};\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn an_array_read_by_a_run_time_index_is_guarded_before_use()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: an array of two strings, read at a declared index, guarded with `guard_defined`, and the narrowed
    // element declared again, prints the pinned script, the same bytes in both projections (no annotation).
    // Justification: the read gives `T | undefined`, and the guard is the one way to a `T`. The pin shows the
    // read is `items[index]`, evaluated once into a name, and the guard returns before any use.
    let module = crate::domain::typed::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::HouseClassic,
      |b| {
        let a = b.string("a");
        let second = b.string("b");
        let list = b.array(&a, &[&second]);
        let items = b.constant("items", &list)?;
        let one = b.number(1.0);
        let index = b.constant("index", &one)?;
        let read = items.index(&index);
        let item = b.constant("item", &read)?;
        let present = b.guard_defined(&item)?;
        b.constant("copy", &present)?;
        std::result::Result::Ok(())
      },
    )?;
    let artifact = crate::domain::compile_native::compile_native(&module);
    let pinned = "(function () {\n  const items = ['a', 'b'];\n  const index = 1;\n  const item = items[index];\n  if (item === undefined) {\n    return;\n  }\n  const copy = item;\n})();\n";
    std::assert_eq!(artifact.ts(), pinned);
    std::assert_eq!(artifact.js(), pinned);
    std::result::Result::Ok(())
  }

  #[test]
  fn a_record_read_by_a_run_time_key_reads_only_its_own_properties()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a record of two numbers, read at a declared string key through `record_get`, guarded with
    // `guard_defined`, and the value declared again, prints the pinned script: the record's `const` is annotated
    // `Record<string, number>` in the TypeScript projection only, and the read is the own-property guard.
    // Justification: Scott's rulings "Own-property guard" and "Annotated const". Without the annotation TypeScript
    // types the literal `{ a: number; b: number }`, which `scores[key]` cannot read with a `string`; without the guard
    // the key `toString` would read the prototype's function as a `number`.
    let module = crate::domain::typed::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::HouseClassic,
      |b| {
        let one = b.number(1.0);
        let two = b.number(2.0);
        let scores = b.record("scores", &[("a", &one), ("b", &two)])?;
        let a = b.string("a");
        let key = b.constant("key", &a)?;
        let read = b.record_get(&scores, &key)?;
        let score = b.constant("score", &read)?;
        let present = b.guard_defined(&score)?;
        b.constant("copy", &present)?;
        std::result::Result::Ok(())
      },
    )?;
    let artifact = crate::domain::compile_native::compile_native(&module);
    let body = "  const key = 'a';\n  const score = Object.prototype.hasOwnProperty.call(scores, key) ? scores[key] : undefined;\n  if (score === undefined) {\n    return;\n  }\n  const copy = score;\n})();\n";
    std::assert_eq!(
      artifact.ts(),
      std::format!(
        "(function () {{\n  const scores: Record< string, number> = {{ a: 1, b: 2 }};\n{body}"
      )
    );
    std::assert_eq!(
      artifact.js(),
      std::format!("(function () {{\n  const scores = {{ a: 1, b: 2 }};\n{body}")
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_record_refuses_a_proto_key_a_key_written_twice_a_taken_name_and_an_unspelled_value() {
    // Test: `record` refuses a `__proto__` key with the print refusal naming its entry, a key written twice naming
    // the key, a name already declared, and a value whose type has no spelling (a function) as `Unannotatable`.
    // Justification: a `__proto__` entry sets the prototype instead of holding a value; a repeated key is TS1117 and
    // loses the first value; the annotation is the record's whole type, so a record that cannot be spelled cannot
    // be declared.
    let built = crate::domain::typed::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::HouseClassic,
      |b| {
        let one = b.number(1.0);
        std::assert_eq!(
          b.record("scores", &[("a", &one), ("__proto__", &one)])
            .err(),
          std::option::Option::Some(crate::error::build_error::BuildError::Print(
            crate::error::print_error::PrintError::ProtoKey { entry: 1 }
          ))
        );
        std::assert_eq!(
          b.record("scores", &[("a", &one), ("b", &one), ("a", &one)])
            .err(),
          std::option::Option::Some(crate::error::build_error::BuildError::DuplicateKey {
            key: std::string::String::from("a"),
          })
        );
        std::assert_eq!(
          b.record("document", &[("a", &one)]).err(),
          std::option::Option::Some(crate::error::build_error::BuildError::Redeclared {
            ident: std::string::String::from("document"),
          })
        );
        let arrow = b.void_arrow(|_| std::result::Result::Ok(()))?;
        std::assert_eq!(
          b.record("handlers", &[("a", &arrow)]).err(),
          std::option::Option::Some(crate::error::build_error::BuildError::Unannotatable {
            ident: std::string::String::from("handlers"),
          })
        );
        b.record("scores", &[("a", &one), ("b", &one)])?;
        std::result::Result::Ok(())
      },
    );
    std::assert!(built.is_ok(), "{built:?}");
  }

  #[test]
  fn a_record_holds_its_entries_in_order_and_its_read_tests_the_record_and_the_key() {
    // Test: `record("r", [("x", 1), ("y", 2), ("z", 3)])` declares the model's object `{ x: 1, y: 2, z: 3 }`, and
    // `record_get(r, k)` is the conditional whose test passes `r` then `k` to `call`, whose read is `r[k]`, and whose
    // other arm is `undefined`.
    // Justification: an entry out of order or dropped is a different record; a guard that tested `k` then `r`, read
    // another key, or fell back to anything but `undefined` would read a value the record does not own.
    let built = crate::domain::typed::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::HouseClassic,
      |b| {
        let x = b.number(1.0);
        let y = b.number(2.0);
        let z = b.number(3.0);
        let r = b.record("r", &[("x", &x), ("y", &y), ("z", &z)])?;
        let x_key = b.string("x");
        let k = b.constant("k", &x_key)?;
        let name = |text: &str| -> std::result::Result<
          crate::domain::ts_module::expr::Expr,
          crate::error::build_error::BuildError,
        > {
          std::result::Result::Ok(crate::domain::ts_module::expr::Expr::ident(
            crate::domain::js_literal::js_ident::JsIdent::new(text)?,
          ))
        };
        let member = |text: &str| crate::domain::ts_module::member_name::MemberName::new(text);
        std::assert_eq!(
          r.expr(),
          &name("r")?,
          "a record handle reads its declared name"
        );
        std::assert_eq!(
          b.record_get(&r, &k)?.expr(),
          &crate::domain::ts_module::expr::Expr::conditional(
            crate::domain::ts_module::expr::Expr::method_call(
              crate::domain::ts_module::expr::Expr::member(
                crate::domain::ts_module::expr::Expr::member(name("Object")?, member("prototype")?),
                member("hasOwnProperty")?,
              ),
              member("call")?,
              std::vec![name("r")?, name("k")?],
            ),
            crate::domain::ts_module::expr::Expr::index(
              name("r")?,
              crate::domain::ts_module::index_key::IndexKey::computed(name("k")?),
            ),
            crate::domain::ts_module::expr::Expr::undefined(),
          )
        );
        std::result::Result::Ok(())
      },
    );
    std::assert!(built.is_ok(), "{built:?}");
  }

  #[test]
  fn a_map_takes_any_key_and_its_read_is_guarded_before_use()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a map of numbers declared with `map`, set at a declared key and at the key `__proto__`, asked `has`, read
    // with `get`, guarded with `guard_defined`, and the value declared again, prints the pinned script: the `const` is
    // annotated `Map<string, number>` in the TypeScript projection only.
    // Justification: Scott's write contract ("All three"): an open-ended key goes in a map, where `__proto__` is an
    // ordinary key, so `set` takes it without a refusal; `get` of an absent key is `undefined`, so the read is
    // `T | undefined` and is guarded. Without the annotation `new Map()` would be `Map<any, any>`.
    let module = crate::domain::typed::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::HouseClassic,
      |b| {
        let scores = b.map::<crate::domain::typed::ts_number::TsNumber>("scores")?;
        let a = b.string("a");
        let key = b.constant("key", &a)?;
        let one = b.number(1.0);
        b.run(&scores.set(&key, &one)?)?;
        let proto = b.string("__proto__");
        b.run(&scores.set(&proto, &one)?)?;
        let held = scores.has(&key)?;
        b.constant("held", &held)?;
        let read = scores.get(&key)?;
        let score = b.constant("score", &read)?;
        let present = b.guard_defined(&score)?;
        b.constant("copy", &present)?;
        std::result::Result::Ok(())
      },
    )?;
    let artifact = crate::domain::compile_native::compile_native(&module);
    let body = "  const key = 'a';\n  scores.set(key, 1);\n  scores.set('__proto__', 1);\n  const held = scores.has(key);\n  const score = scores.get(key);\n  if (score === undefined) {\n    return;\n  }\n  const copy = score;\n})();\n";
    std::assert_eq!(
      artifact.ts(),
      std::format!("(function () {{\n  const scores: Map< string, number> = new Map();\n{body}")
    );
    std::assert_eq!(
      artifact.js(),
      std::format!("(function () {{\n  const scores = new Map();\n{body}")
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_map_refuses_a_taken_name_and_an_unspelled_value() {
    // Test: `map` refuses the name `Map` (an ambient global) and a name already declared as `Redeclared`, and a map of
    // a value whose type has no spelling (a function) as `Unannotatable`.
    // Justification: a binding named `Map` would shadow the constructor every map is built with; the annotation is
    // the map's whole type, so a map that cannot be spelled cannot be declared.
    let built = crate::domain::typed::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::HouseClassic,
      |b| {
        std::assert_eq!(
          b.map::<crate::domain::typed::ts_number::TsNumber>("Map")
            .err(),
          std::option::Option::Some(crate::error::build_error::BuildError::Redeclared {
            ident: std::string::String::from("Map"),
          })
        );
        std::assert_eq!(
          b.map::<crate::domain::typed::fn0::Fn0<crate::domain::typed::ts_void::TsVoid>>(
            "handlers"
          )
          .err(),
          std::option::Option::Some(crate::error::build_error::BuildError::Unannotatable {
            ident: std::string::String::from("handlers"),
          })
        );
        b.map::<crate::domain::typed::ts_string::TsString>("names")?;
        std::assert_eq!(
          b.map::<crate::domain::typed::ts_string::TsString>("names")
            .err(),
          std::option::Option::Some(crate::error::build_error::BuildError::Redeclared {
            ident: std::string::String::from("names"),
          })
        );
        std::result::Result::Ok(())
      },
    );
    std::assert!(built.is_ok(), "{built:?}");
  }

  #[test]
  fn an_array_is_written_only_through_a_checked_slot_and_grows_by_push()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: an array of two strings, written at a declared index through `if_slot` and `set_slot`, then grown with
    // `push`, prints the pinned script, the same bytes in both projections.
    // Justification: Scott's rulings "All three" and "Write only; reads guarded". The write sits inside the check
    // that the index is an integer from 0 to below the length, so it cannot leave a hole or add a property; growth is
    // `push` only.
    let module = crate::domain::typed::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::HouseClassic,
      |b| {
        let a = b.string("a");
        let second = b.string("b");
        let list = b.array(&a, &[&second]);
        let items = b.constant("items", &list)?;
        let one = b.number(1.0);
        let index = b.constant("index", &one)?;
        b.if_slot(&items, &index, |inner, slot| {
          let c = inner.string("c");
          inner.set_slot(slot, &c)
        })?;
        let d = b.string("d");
        b.run(&items.push(&d)?)?;
        std::result::Result::Ok(())
      },
    )?;
    let artifact = crate::domain::compile_native::compile_native(&module);
    // The `<` comparison is in its own parentheses, as the printer writes every one (`BinaryOp::LessThan`).
    let pinned = "(function () {\n  const items = ['a', 'b'];\n  const index = 1;\n  if (Number.isInteger(index) && index >= 0 && (index < items.length)) {\n    items[index] = 'c';\n  }\n  items.push('d');\n})();\n";
    std::assert_eq!(artifact.ts(), pinned);
    std::assert_eq!(artifact.js(), pinned);
    std::result::Result::Ok(())
  }

  #[test]
  fn a_keyed_record_is_written_and_read_by_a_typed_key_with_no_guard()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a keyed record of two numbers, written at a key chosen at run time between its two keys and read at one
    // of them, prints the pinned script: the `const` is annotated with the object type of its keys in the TypeScript
    // projection only, the write has no check around it, and the read has no guard after it.
    // Justification: Scott's rulings "Typed key, no guard", "Object type" and "Read and write". The key can only be
    // one of the record's own keys, which TypeScript sees as the literal union `'a' | 'b'`, and every key holds a
    // value from the start, so the write and the read are both safe by their types.
    let module = crate::domain::typed::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::HouseClassic,
      |b| {
        let one = b.number(1.0);
        let two = b.number(2.0);
        let scores = b.keyed_record("scores", &[("a", &one), ("b", &two)])?;
        let yes = b.boolean(true);
        let flag = b.constant("flag", &yes)?;
        let chosen = scores.choose(&flag, "a", "b")?;
        let three = b.number(3.0);
        b.set_key(&chosen, &three)?;
        let first = scores.key("a")?;
        b.constant("copy", &first.get())?;
        std::result::Result::Ok(())
      },
    )?;
    let artifact = crate::domain::compile_native::compile_native(&module);
    let body = " = { a: 1, b: 2 };\n  const flag = true;\n  scores[flag ? 'a' : 'b'] = 3;\n  const copy = scores['a'];\n})();\n";
    std::assert_eq!(
      artifact.ts(),
      std::format!("(function () {{\n  const scores: {{ a: number; b: number }}{body}")
    );
    std::assert_eq!(
      artifact.js(),
      std::format!("(function () {{\n  const scores{body}")
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_keyed_record_refuses_a_key_it_was_not_declared_with_and_what_a_record_refuses() {
    // Test: `keyed_record` refuses a `__proto__` key with the print refusal naming its entry, a key written twice, a
    // key that is not a member name with the identifier area's refusal, a name already declared, and a value whose
    // type has no spelling (a function); a declared keyed record refuses a key, or a choice, that names a key it was
    // not declared with, as `UnknownKey`.
    // Justification: the record's writes and reads need no run-time check only because every key it hands out is
    // one of its own; a key it was not declared with would index a property that may not exist. The other refusals
    // are a record's, and the object type spells each key as a member name.
    let built = crate::domain::typed::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::HouseClassic,
      |b| {
        let one = b.number(1.0);
        std::assert_eq!(
          b.keyed_record("scores", &[("a", &one), ("__proto__", &one)])
            .err(),
          std::option::Option::Some(crate::error::build_error::BuildError::Print(
            crate::error::print_error::PrintError::ProtoKey { entry: 1 }
          ))
        );
        std::assert_eq!(
          b.keyed_record("scores", &[("a", &one), ("b", &one), ("a", &one)])
            .err(),
          std::option::Option::Some(crate::error::build_error::BuildError::DuplicateKey {
            key: std::string::String::from("a"),
          })
        );
        std::assert_eq!(
          b.keyed_record("scores", &[("a", &one), ("a-b", &one)])
            .err(),
          crate::domain::ts_module::member_name::MemberName::new("a-b")
            .err()
            .map(crate::error::build_error::BuildError::from)
        );
        std::assert_eq!(
          b.keyed_record("document", &[("a", &one)]).err(),
          std::option::Option::Some(crate::error::build_error::BuildError::Redeclared {
            ident: std::string::String::from("document"),
          })
        );
        let arrow = b.void_arrow(|_| std::result::Result::Ok(()))?;
        std::assert_eq!(
          b.keyed_record("handlers", &[("a", &arrow)]).err(),
          std::option::Option::Some(crate::error::build_error::BuildError::Unannotatable {
            ident: std::string::String::from("handlers"),
          })
        );
        let scores = b.keyed_record("scores", &[("a", &one), ("b", &one)])?;
        let unknown =
          std::option::Option::Some(crate::error::build_error::BuildError::UnknownKey {
            key: std::string::String::from("c"),
          });
        std::assert_eq!(scores.key("c").err(), unknown);
        let yes = b.boolean(true);
        std::assert_eq!(scores.choose(&yes, "c", "a").err(), unknown);
        std::assert_eq!(scores.choose(&yes, "a", "c").err(), unknown);
        std::assert!(scores.key("b").is_ok());
        std::result::Result::Ok(())
      },
    );
    std::assert!(built.is_ok(), "{built:?}");
  }

  #[test]
  fn an_array_holds_its_first_element_then_the_rest_in_order() {
    // Test: `array(x, [y, z])` is the model's array `[x, y, z]`.
    // Justification: the order of the elements is the order of the array; a builder that put the first element
    // last, or dropped one, would build a different array than the one written.
    let built = crate::domain::typed::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::HouseClassic,
      |b| {
        let x = b.number(1.0);
        let y = b.number(2.0);
        let z = b.number(3.0);
        std::assert_eq!(
          b.array(&x, &[&y, &z]).expr(),
          &crate::domain::ts_module::expr::Expr::array(std::vec![
            crate::domain::ts_module::expr::Expr::number(1.0),
            crate::domain::ts_module::expr::Expr::number(2.0),
            crate::domain::ts_module::expr::Expr::number(3.0),
          ])
        );
        std::result::Result::Ok(())
      },
    );
    std::assert!(built.is_ok(), "{built:?}");
  }
}
