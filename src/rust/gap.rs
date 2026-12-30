//! `Gap<'s, 'b, At>`: where a forward function's body is built, between its declaration and its definition.
//!
//! `Block::forward` hands one to its closure, with the function's handle. Until the closure returns the body, the
//! function has a name and no body, and a call of it would run before the declarations its body reads exist. So a gap
//! has no builder of a statement that runs code: no call, no listener, no `let`, no `if`. It offers only what calls
//! nothing when it is evaluated:
//! - the arrow builders, each giving a `Lambda`, a value the closure can return as the body;
//! - the function body builders, `void_function` to `void_function5`, each giving a `FunctionBody` whose statements
//!   may read the function's own `arguments`; it is no arrow, so the closure can only return it, as the body;
//! - `constant` of a `Lambda`, `const f = arrow;`;
//! - `forward` of another function, for functions that call each other: the inner one is defined first, and its
//!   closure gets a gap of its own.
//!
//! What a gap writes prints at its forward's level, before the function's declaration; any arrow's own body is a
//! plain block, where everything is offered, since it runs only when the arrow is called.
//!
//! Revision History
//! - 2026-12-14T07:24:47Z @AI(typewright-v1 0.2.0 Phase C E, on the owner's ruling "Yes, all of Phase C (Recommended)"): NEW. The gap of a forward function, carrying `ForwardRunsEarly` (code run before the body exists) as a compile error.
//! - 2026-12-22T04:12:11Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Where T | null wanted (Recommended)"): `constant` asks `T: Declarable` (`constant<T: Declarable>`), as `Block::constant` does now; an arrow's type always is. `tests/ui/typed/forward_gap_holds_only_arrows.stderr` is re-pinned: the signature line its note quotes is this one.
//! - 2026-12-29T04:19:53Z @AI(typewright-v1 0.2.0 own arguments, on the owner's rulings "Typed, function bodies only (Recommended)" and "Void, 0-5 params (Recommended)"): `void_function` to `void_function5`, appended last, and their private helper `own_arguments`, last.
//! - 2026-12-30T02:15:50Z @AI(typewright-v1 0.2.0 Phase D step (b), on the owner's ruling "0 and 3-5 (Recommended)"): `arrow`, `arrow3`, `arrow4` and `arrow5`, the value arrows of no parameters and of three to five, as `Block`'s builders of the same names build them, appended last in the impl.

/// The statements between a forward function's declaration and its body: arrows, `const`s of arrows and other
/// forward functions only.
pub struct Gap<'s, 'b, At: crate::rust::place::Place> {
  block: crate::rust::block::Block<'s, 'b, crate::rust::ts_void::TsVoid, At>,
}

impl<'s, 'b, At: crate::rust::place::Place> Gap<'s, 'b, At> {
  /// A gap writing into `block`, a block at its forward's level; only `Block::forward` calls this.
  pub(crate) fn open(
    block: crate::rust::block::Block<'s, 'b, crate::rust::ts_void::TsVoid, At>,
  ) -> Gap<'s, 'b, At> {
    Gap { block }
  }

  /// The statements the gap wrote, in order.
  pub(crate) fn into_stmts(self) -> std::vec::Vec<crate::domain::ts_module::stmt::Stmt> {
    self.block.into_stmts()
  }

  /// Declares another forward function, `name` of type `T`, whose closure builds its body in a gap of its own, as
  /// `Block::forward` does; it is defined, and its declaration printed, before the function this gap is building.
  ///
  /// # Errors
  ///
  /// The identifier check's refusal for a name that is not an ASCII identifier; `Redeclared` when the name is already
  /// visible; `OutOfScope` when the body reads a declaration whose scope has closed; and what the closure refuses.
  pub fn forward<T, B>(
    &mut self,
    name: &str,
    body: impl FnOnce(
      &mut Gap<'s, '_, At>,
      &crate::rust::var::Var<'s, T>,
    ) -> std::result::Result<B, crate::error::build_error::BuildError>,
  ) -> std::result::Result<B::Defined, crate::error::build_error::BuildError>
  where
    T: crate::rust::forward_signature::ForwardSignature,
    B: crate::rust::forward_definition::ForwardDefinition<'s, T>,
  {
    self.block.forward(name, body)
  }

  /// `const name = arrow;`: holds the arrow `value` under `name`. Evaluating it makes a function and calls nothing.
  ///
  /// # Errors
  ///
  /// As `Block::constant`: the name's refusals, and `OutOfScope` when the arrow reads a declaration whose scope has
  /// closed.
  pub fn constant<T: crate::rust::declarable::Declarable>(
    &mut self,
    name: &(impl crate::rust::binding_name::BindingName + ?Sized),
    value: &crate::rust::lambda::Lambda<'s, T>,
  ) -> std::result::Result<crate::rust::var::Var<'s, T>, crate::error::build_error::BuildError> {
    self.block.constant(name, value)
  }

  /// `(): void => { body }`, as `Block::void_arrow` builds it.
  pub fn void_arrow<F>(
    &mut self,
    body: F,
  ) -> crate::rust::gap_arrow::GapArrow<'s, crate::rust::fn0::Fn0<crate::rust::ts_void::TsVoid>>
  where
    F: FnOnce(
      &mut crate::rust::block::Block<'s, '_, crate::rust::ts_void::TsVoid, At>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self.block.void_lambda(body)
  }

  /// `(a: A): void => { body }`, as `Block::void_arrow1` builds it.
  pub fn void_arrow1<A, F>(
    &mut self,
    param: &(impl crate::rust::binding_name::BindingName + ?Sized),
    body: F,
  ) -> crate::rust::gap_arrow::GapArrow<'s, crate::rust::fn1::Fn1<A, crate::rust::ts_void::TsVoid>>
  where
    A: crate::rust::ty::Ty,
    F: FnOnce(
      &mut crate::rust::block::Block<'s, '_, crate::rust::ts_void::TsVoid, At>,
      &crate::rust::var::Var<'s, A>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self.block.void_lambda1(param, body)
  }

  /// `(a: A, b: B): void => { body }`, as `Block::void_arrow2` builds it.
  pub fn void_arrow2<A, B, F>(
    &mut self,
    params: [&(impl crate::rust::binding_name::BindingName + ?Sized); 2],
    body: F,
  ) -> crate::rust::gap_arrow::GapArrow<'s, crate::rust::fn2::Fn2<A, B, crate::rust::ts_void::TsVoid>>
  where
    A: crate::rust::ty::Ty,
    B: crate::rust::ty::Ty,
    F: FnOnce(
      &mut crate::rust::block::Block<'s, '_, crate::rust::ts_void::TsVoid, At>,
      &crate::rust::var::Var<'s, A>,
      &crate::rust::var::Var<'s, B>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self.block.void_lambda2(params, body)
  }

  /// `(a: A, b: B, c: C): void => { body }`, as `Block::void_arrow3` builds it.
  pub fn void_arrow3<A, B, C, F>(
    &mut self,
    params: [&(impl crate::rust::binding_name::BindingName + ?Sized); 3],
    body: F,
  ) -> crate::rust::gap_arrow::GapArrow<
    's,
    crate::rust::fn3::Fn3<A, B, C, crate::rust::ts_void::TsVoid>,
  >
  where
    A: crate::rust::ty::Ty,
    B: crate::rust::ty::Ty,
    C: crate::rust::ty::Ty,
    F: FnOnce(
      &mut crate::rust::block::Block<'s, '_, crate::rust::ts_void::TsVoid, At>,
      &crate::rust::var::Var<'s, A>,
      &crate::rust::var::Var<'s, B>,
      &crate::rust::var::Var<'s, C>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self.block.void_lambda3(params, body)
  }

  /// `(a: A, b: B, c: C, d: D): void => { body }`, as `Block::void_arrow4` builds it.
  pub fn void_arrow4<A, B, C, D, F>(
    &mut self,
    params: [&(impl crate::rust::binding_name::BindingName + ?Sized); 4],
    body: F,
  ) -> crate::rust::gap_arrow::GapArrow<
    's,
    crate::rust::fn4::Fn4<A, B, C, D, crate::rust::ts_void::TsVoid>,
  >
  where
    A: crate::rust::ty::Ty,
    B: crate::rust::ty::Ty,
    C: crate::rust::ty::Ty,
    D: crate::rust::ty::Ty,
    F: FnOnce(
      &mut crate::rust::block::Block<'s, '_, crate::rust::ts_void::TsVoid, At>,
      &crate::rust::var::Var<'s, A>,
      &crate::rust::var::Var<'s, B>,
      &crate::rust::var::Var<'s, C>,
      &crate::rust::var::Var<'s, D>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self.block.void_lambda4(params, body)
  }

  /// `(a: A, b: B, c: C, d: D, e: E): void => { body }`, as `Block::void_arrow5` builds it.
  pub fn void_arrow5<A, B, C, D, E, F>(
    &mut self,
    params: [&(impl crate::rust::binding_name::BindingName + ?Sized); 5],
    body: F,
  ) -> crate::rust::gap_arrow::GapArrow<
    's,
    crate::rust::fn5::Fn5<A, B, C, D, E, crate::rust::ts_void::TsVoid>,
  >
  where
    A: crate::rust::ty::Ty,
    B: crate::rust::ty::Ty,
    C: crate::rust::ty::Ty,
    D: crate::rust::ty::Ty,
    E: crate::rust::ty::Ty,
    F: FnOnce(
      &mut crate::rust::block::Block<'s, '_, crate::rust::ts_void::TsVoid, At>,
      &crate::rust::var::Var<'s, A>,
      &crate::rust::var::Var<'s, B>,
      &crate::rust::var::Var<'s, C>,
      &crate::rust::var::Var<'s, D>,
      &crate::rust::var::Var<'s, E>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self.block.void_lambda5(params, body)
  }

  /// An arrow of one parameter whose body gives a value of type `U`, as `Block::arrow1` builds it.
  pub fn arrow1<A, U, F>(
    &mut self,
    param: &(impl crate::rust::binding_name::BindingName + ?Sized),
    body: F,
  ) -> crate::rust::gap_arrow::GapArrow<'s, crate::rust::fn1::Fn1<A, U>>
  where
    A: crate::rust::ty::Ty,
    U: crate::rust::value_ty::ValueTy,
    F: FnOnce(
      &mut crate::rust::block::Block<'s, '_, U, At>,
      &crate::rust::var::Var<'s, A>,
    ) -> std::result::Result<
      crate::rust::ex::Ex<'s, U>,
      crate::error::build_error::BuildError,
    >,
  {
    self.block.lambda1(param, body)
  }

  /// An arrow of two parameters whose body gives a value of type `U`, as `Block::arrow2` builds it.
  pub fn arrow2<A, B, U, F>(
    &mut self,
    params: [&(impl crate::rust::binding_name::BindingName + ?Sized); 2],
    body: F,
  ) -> crate::rust::gap_arrow::GapArrow<'s, crate::rust::fn2::Fn2<A, B, U>>
  where
    A: crate::rust::ty::Ty,
    B: crate::rust::ty::Ty,
    U: crate::rust::value_ty::ValueTy,
    F: FnOnce(
      &mut crate::rust::block::Block<'s, '_, U, At>,
      &crate::rust::var::Var<'s, A>,
      &crate::rust::var::Var<'s, B>,
    ) -> std::result::Result<
      crate::rust::ex::Ex<'s, U>,
      crate::error::build_error::BuildError,
    >,
  {
    self.block.lambda2(params, body)
  }

  /// An async arrow of one parameter, as `Block::async_arrow1` builds it.
  pub fn async_arrow1<A, U, F>(
    &mut self,
    param: &(impl crate::rust::binding_name::BindingName + ?Sized),
    body: F,
  ) -> crate::rust::gap_arrow::GapArrow<
    's,
    crate::rust::fn1::Fn1<A, crate::rust::promise::Promise<U::Value>>,
  >
  where
    A: crate::rust::ty::Ty,
    U: crate::rust::awaited::Awaited,
    F: FnOnce(
      &mut crate::rust::async_block::AsyncBlock<'s, '_, U, At>,
      &crate::rust::var::Var<'s, A>,
    ) -> std::result::Result<
      crate::rust::ex::Ex<'s, U>,
      crate::error::build_error::BuildError,
    >,
  {
    self.block.async_lambda1(param, body)
  }

  /// An async arrow of no parameters, as `Block::async_arrow` builds it.
  pub fn async_arrow<U, F>(
    &mut self,
    body: F,
  ) -> crate::rust::gap_arrow::GapArrow<
    's,
    crate::rust::fn0::Fn0<crate::rust::promise::Promise<U::Value>>,
  >
  where
    U: crate::rust::awaited::Awaited,
    F: FnOnce(
      &mut crate::rust::async_block::AsyncBlock<'s, '_, U, At>,
    ) -> std::result::Result<
      crate::rust::ex::Ex<'s, U>,
      crate::error::build_error::BuildError,
    >,
  {
    self.block.async_lambda(body)
  }

  /// An async effect of no parameters, as `Block::async_void_arrow` builds it.
  pub fn async_void_arrow<F>(
    &mut self,
    body: F,
  ) -> crate::rust::gap_arrow::GapArrow<
    's,
    crate::rust::fn0::Fn0<crate::rust::promise::Promise<crate::rust::ts_void::TsVoid>>,
  >
  where
    F: FnOnce(
      &mut crate::rust::async_block::AsyncBlock<'s, '_, crate::rust::ts_void::TsVoid, At>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self.block.async_void_lambda(body)
  }

  /// `function name(): void { body }`'s body, whose statements may read the function's own `arguments`, handed to the
  /// closure as an `IArguments` (the owner's rulings "Typed, function bodies only (Recommended)" and "Void, 0-5 params
  /// (Recommended)"). Only `forward` takes what it gives: a function body never prints as an arrow, where `arguments`
  /// would name an enclosing function's.
  ///
  /// # Errors
  ///
  /// What the closure refuses, and `OutOfScope` when the body reads a declaration whose scope has closed.
  pub fn void_function<F>(
    &mut self,
    body: F,
  ) -> crate::rust::gap_function::GapFunction<'s, crate::rust::fn0::Fn0<crate::rust::ts_void::TsVoid>>
  where
    F: FnOnce(
      &mut crate::rust::block::Block<'s, '_, crate::rust::ts_void::TsVoid, At>,
      &crate::rust::var::Var<'s, crate::rust::es::i_arguments::IArguments>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self
      .block
      .void_lambda(|inner| {
        let arguments = own_arguments(inner);
        body(inner, &arguments)
      })
      .map(crate::rust::function_body::FunctionBody::of)
  }

  /// `function name(a: A): void { body }`'s body, which may read the function's own `arguments`, as `void_function`.
  ///
  /// # Errors
  ///
  /// As `void_function`, and the name check's refusal for the parameter.
  pub fn void_function1<A, F>(
    &mut self,
    param: &(impl crate::rust::binding_name::BindingName + ?Sized),
    body: F,
  ) -> crate::rust::gap_function::GapFunction<
    's,
    crate::rust::fn1::Fn1<A, crate::rust::ts_void::TsVoid>,
  >
  where
    A: crate::rust::ty::Ty,
    F: FnOnce(
      &mut crate::rust::block::Block<'s, '_, crate::rust::ts_void::TsVoid, At>,
      &crate::rust::var::Var<'s, A>,
      &crate::rust::var::Var<'s, crate::rust::es::i_arguments::IArguments>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self
      .block
      .void_lambda1(param, |inner, a| {
        let arguments = own_arguments(inner);
        body(inner, a, &arguments)
      })
      .map(crate::rust::function_body::FunctionBody::of)
  }

  /// `function name(a: A, b: B): void { body }`'s body, which may read the function's own `arguments`, as
  /// `void_function`.
  ///
  /// # Errors
  ///
  /// As `void_function`, and the name check's refusals for the parameters.
  pub fn void_function2<A, B, F>(
    &mut self,
    params: [&(impl crate::rust::binding_name::BindingName + ?Sized); 2],
    body: F,
  ) -> crate::rust::gap_function::GapFunction<
    's,
    crate::rust::fn2::Fn2<A, B, crate::rust::ts_void::TsVoid>,
  >
  where
    A: crate::rust::ty::Ty,
    B: crate::rust::ty::Ty,
    F: FnOnce(
      &mut crate::rust::block::Block<'s, '_, crate::rust::ts_void::TsVoid, At>,
      &crate::rust::var::Var<'s, A>,
      &crate::rust::var::Var<'s, B>,
      &crate::rust::var::Var<'s, crate::rust::es::i_arguments::IArguments>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self
      .block
      .void_lambda2(params, |inner, a, b| {
        let arguments = own_arguments(inner);
        body(inner, a, b, &arguments)
      })
      .map(crate::rust::function_body::FunctionBody::of)
  }

  /// `function name(a: A, b: B, c: C): void { body }`'s body, which may read the function's own `arguments`, as
  /// `void_function`.
  ///
  /// # Errors
  ///
  /// As `void_function`, and the name check's refusals for the parameters.
  pub fn void_function3<A, B, C, F>(
    &mut self,
    params: [&(impl crate::rust::binding_name::BindingName + ?Sized); 3],
    body: F,
  ) -> crate::rust::gap_function::GapFunction<
    's,
    crate::rust::fn3::Fn3<A, B, C, crate::rust::ts_void::TsVoid>,
  >
  where
    A: crate::rust::ty::Ty,
    B: crate::rust::ty::Ty,
    C: crate::rust::ty::Ty,
    F: FnOnce(
      &mut crate::rust::block::Block<'s, '_, crate::rust::ts_void::TsVoid, At>,
      &crate::rust::var::Var<'s, A>,
      &crate::rust::var::Var<'s, B>,
      &crate::rust::var::Var<'s, C>,
      &crate::rust::var::Var<'s, crate::rust::es::i_arguments::IArguments>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self
      .block
      .void_lambda3(params, |inner, a, b, c| {
        let arguments = own_arguments(inner);
        body(inner, a, b, c, &arguments)
      })
      .map(crate::rust::function_body::FunctionBody::of)
  }

  /// `function name(a: A, b: B, c: C, d: D): void { body }`'s body, which may read the function's own `arguments`, as
  /// `void_function`.
  ///
  /// # Errors
  ///
  /// As `void_function`, and the name check's refusals for the parameters.
  pub fn void_function4<A, B, C, D, F>(
    &mut self,
    params: [&(impl crate::rust::binding_name::BindingName + ?Sized); 4],
    body: F,
  ) -> crate::rust::gap_function::GapFunction<
    's,
    crate::rust::fn4::Fn4<A, B, C, D, crate::rust::ts_void::TsVoid>,
  >
  where
    A: crate::rust::ty::Ty,
    B: crate::rust::ty::Ty,
    C: crate::rust::ty::Ty,
    D: crate::rust::ty::Ty,
    F: FnOnce(
      &mut crate::rust::block::Block<'s, '_, crate::rust::ts_void::TsVoid, At>,
      &crate::rust::var::Var<'s, A>,
      &crate::rust::var::Var<'s, B>,
      &crate::rust::var::Var<'s, C>,
      &crate::rust::var::Var<'s, D>,
      &crate::rust::var::Var<'s, crate::rust::es::i_arguments::IArguments>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self
      .block
      .void_lambda4(params, |inner, a, b, c, d| {
        let arguments = own_arguments(inner);
        body(inner, a, b, c, d, &arguments)
      })
      .map(crate::rust::function_body::FunctionBody::of)
  }

  /// `function name(a: A, b: B, c: C, d: D, e: E): void { body }`'s body, which may read the function's own
  /// `arguments`, as `void_function`.
  ///
  /// # Errors
  ///
  /// As `void_function`, and the name check's refusals for the parameters.
  pub fn void_function5<A, B, C, D, E, F>(
    &mut self,
    params: [&(impl crate::rust::binding_name::BindingName + ?Sized); 5],
    body: F,
  ) -> crate::rust::gap_function::GapFunction<
    's,
    crate::rust::fn5::Fn5<A, B, C, D, E, crate::rust::ts_void::TsVoid>,
  >
  where
    A: crate::rust::ty::Ty,
    B: crate::rust::ty::Ty,
    C: crate::rust::ty::Ty,
    D: crate::rust::ty::Ty,
    E: crate::rust::ty::Ty,
    F: FnOnce(
      &mut crate::rust::block::Block<'s, '_, crate::rust::ts_void::TsVoid, At>,
      &crate::rust::var::Var<'s, A>,
      &crate::rust::var::Var<'s, B>,
      &crate::rust::var::Var<'s, C>,
      &crate::rust::var::Var<'s, D>,
      &crate::rust::var::Var<'s, E>,
      &crate::rust::var::Var<'s, crate::rust::es::i_arguments::IArguments>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self
      .block
      .void_lambda5(params, |inner, a, b, c, d, e| {
        let arguments = own_arguments(inner);
        body(inner, a, b, c, d, e, &arguments)
      })
      .map(crate::rust::function_body::FunctionBody::of)
  }

  /// An arrow of no parameters whose body gives a value of type `U`, as `Block::arrow` builds it.
  pub fn arrow<U, F>(
    &mut self,
    body: F,
  ) -> crate::rust::gap_arrow::GapArrow<'s, crate::rust::fn0::Fn0<U>>
  where
    U: crate::rust::value_ty::ValueTy,
    F: FnOnce(
      &mut crate::rust::block::Block<'s, '_, U, At>,
    ) -> std::result::Result<
      crate::rust::ex::Ex<'s, U>,
      crate::error::build_error::BuildError,
    >,
  {
    self.block.lambda(body)
  }

  /// An arrow of three parameters whose body gives a value of type `U`, as `Block::arrow3` builds it.
  pub fn arrow3<A, B, C, U, F>(
    &mut self,
    params: [&(impl crate::rust::binding_name::BindingName + ?Sized); 3],
    body: F,
  ) -> crate::rust::gap_arrow::GapArrow<'s, crate::rust::fn3::Fn3<A, B, C, U>>
  where
    A: crate::rust::ty::Ty,
    B: crate::rust::ty::Ty,
    C: crate::rust::ty::Ty,
    U: crate::rust::value_ty::ValueTy,
    F: FnOnce(
      &mut crate::rust::block::Block<'s, '_, U, At>,
      &crate::rust::var::Var<'s, A>,
      &crate::rust::var::Var<'s, B>,
      &crate::rust::var::Var<'s, C>,
    ) -> std::result::Result<
      crate::rust::ex::Ex<'s, U>,
      crate::error::build_error::BuildError,
    >,
  {
    self.block.lambda3(params, body)
  }

  /// An arrow of four parameters whose body gives a value of type `U`, as `Block::arrow4` builds it.
  pub fn arrow4<A, B, C, D, U, F>(
    &mut self,
    params: [&(impl crate::rust::binding_name::BindingName + ?Sized); 4],
    body: F,
  ) -> crate::rust::gap_arrow::GapArrow<'s, crate::rust::fn4::Fn4<A, B, C, D, U>>
  where
    A: crate::rust::ty::Ty,
    B: crate::rust::ty::Ty,
    C: crate::rust::ty::Ty,
    D: crate::rust::ty::Ty,
    U: crate::rust::value_ty::ValueTy,
    F: FnOnce(
      &mut crate::rust::block::Block<'s, '_, U, At>,
      &crate::rust::var::Var<'s, A>,
      &crate::rust::var::Var<'s, B>,
      &crate::rust::var::Var<'s, C>,
      &crate::rust::var::Var<'s, D>,
    ) -> std::result::Result<
      crate::rust::ex::Ex<'s, U>,
      crate::error::build_error::BuildError,
    >,
  {
    self.block.lambda4(params, body)
  }

  /// An arrow of five parameters whose body gives a value of type `U`, as `Block::arrow5` builds it.
  pub fn arrow5<A, B, C, D, E, U, F>(
    &mut self,
    params: [&(impl crate::rust::binding_name::BindingName + ?Sized); 5],
    body: F,
  ) -> crate::rust::gap_arrow::GapArrow<'s, crate::rust::fn5::Fn5<A, B, C, D, E, U>>
  where
    A: crate::rust::ty::Ty,
    B: crate::rust::ty::Ty,
    C: crate::rust::ty::Ty,
    D: crate::rust::ty::Ty,
    E: crate::rust::ty::Ty,
    U: crate::rust::value_ty::ValueTy,
    F: FnOnce(
      &mut crate::rust::block::Block<'s, '_, U, At>,
      &crate::rust::var::Var<'s, A>,
      &crate::rust::var::Var<'s, B>,
      &crate::rust::var::Var<'s, C>,
      &crate::rust::var::Var<'s, D>,
      &crate::rust::var::Var<'s, E>,
    ) -> std::result::Result<
      crate::rust::ex::Ex<'s, U>,
      crate::error::build_error::BuildError,
    >,
  {
    self.block.lambda5(params, body)
  }
}

/// The handle a `function` body reads its own `arguments` by: an alias in `body`'s innermost frame, the frame of the
/// function's parameters, so a read of it after the body has closed is `OutOfScope`. It is printed `arguments`, a name
/// no declaration can hold.
fn own_arguments<'s, At: crate::rust::place::Place>(
  body: &mut crate::rust::block::Block<'s, '_, crate::rust::ts_void::TsVoid, At>,
) -> crate::rust::var::Var<'s, crate::rust::es::i_arguments::IArguments> {
  crate::rust::var::Var::declared(
    crate::domain::js_literal::js_ident::JsIdent::arguments(),
    body.scope.alias(),
  )
}
