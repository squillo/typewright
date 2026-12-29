//! The arrows whose body ends in a value try: `Block::arrow1_given`, `arrow2_given`, `async_arrow1_given` and
//! `async_arrow_given`, siblings of `arrow1`, `arrow2`, `async_arrow1` and `async_arrow` (the owner's rulings "Try as a
//! body's tail (Recommended)", "Sibling builders (Recommended)" and "TryGiven (Recommended)").
//!
//! Each takes a body that returns the `TryGiven` of its own block, which only `Block::try_give` or
//! `AsyncBlock::try_give` makes, so the body's last statement is `try { …; return a; } catch { …; return b; }` and every
//! path returns its value. The arrow prints with a block body and its return annotation, as a value arrow with
//! statements does: `(params): U => { …; try { …; return a; } catch { …; return b; } }`. No existing builder's signature
//! changes.
//!
//! Revision History
//! - 2026-12-29T00:15:39Z @AI(typewright-v1 0.2.0 value try, on the owner's rulings "Try as a body's tail (Recommended)", "Sibling builders (Recommended)" and "TryGiven (Recommended)"): created.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `arrow1` for a body that ends in its value try: the body returns the `TryGiven` of its own block, from
  /// `Block::try_give`.
  pub fn arrow1_given<A, U, F>(
    &mut self,
    param: &(impl crate::rust::binding_name::BindingName + ?Sized),
    body: F,
  ) -> crate::rust::arrow::Arrow<'s, crate::rust::fn1::Fn1<A, U>>
  where
    A: crate::rust::ty::Ty,
    U: crate::rust::value_ty::ValueTy,
    F: for<'x> FnOnce(
      &mut crate::rust::block::Block<'s, 'x, U, At>,
      &crate::rust::var::Var<'s, A>,
    ) -> std::result::Result<
      crate::rust::try_given::TryGiven<'s, 'x, U>,
      crate::error::build_error::BuildError,
    >,
  {
    let (lambda, free) = self.framed(|me| {
      let (binding, arg) = me.parameter::<A>(param)?;
      let mut inner = me.child::<U>();
      let _given = body(&mut inner, &arg)?;
      given_lambda::<U, _, U, _>(inner, std::vec![binding], false)
    })?;
    std::result::Result::Ok(lambda.reading(free).into_ex())
  }

  /// `arrow2` for a body that ends in its value try: the body returns the `TryGiven` of its own block, from
  /// `Block::try_give`.
  pub fn arrow2_given<A, B, U, F>(
    &mut self,
    params: [&(impl crate::rust::binding_name::BindingName + ?Sized); 2],
    body: F,
  ) -> crate::rust::arrow::Arrow<'s, crate::rust::fn2::Fn2<A, B, U>>
  where
    A: crate::rust::ty::Ty,
    B: crate::rust::ty::Ty,
    U: crate::rust::value_ty::ValueTy,
    F: for<'x> FnOnce(
      &mut crate::rust::block::Block<'s, 'x, U, At>,
      &crate::rust::var::Var<'s, A>,
      &crate::rust::var::Var<'s, B>,
    ) -> std::result::Result<
      crate::rust::try_given::TryGiven<'s, 'x, U>,
      crate::error::build_error::BuildError,
    >,
  {
    let (lambda, free) = self.framed(|me| {
      let (first, a) = me.parameter::<A>(params[0])?;
      let (second, b) = me.parameter::<B>(params[1])?;
      let mut inner = me.child::<U>();
      let _given = body(&mut inner, &a, &b)?;
      given_lambda::<U, _, U, _>(inner, std::vec![first, second], false)
    })?;
    std::result::Result::Ok(lambda.reading(free).into_ex())
  }

  /// `async_arrow1` for a body that ends in its value try: the body returns the `TryGiven` of its own body, from
  /// `AsyncBlock::try_give`.
  pub fn async_arrow1_given<A, U, F>(
    &mut self,
    param: &(impl crate::rust::binding_name::BindingName + ?Sized),
    body: F,
  ) -> crate::rust::arrow::Arrow<
    's,
    crate::rust::fn1::Fn1<A, crate::rust::promise::Promise<U::Value>>,
  >
  where
    A: crate::rust::ty::Ty,
    U: crate::rust::awaited::Awaited,
    F: for<'x> FnOnce(
      &mut crate::rust::async_block::AsyncBlock<'s, 'x, U, At>,
      &crate::rust::var::Var<'s, A>,
    ) -> std::result::Result<
      crate::rust::try_given::TryGiven<'s, 'x, U>,
      crate::error::build_error::BuildError,
    >,
  {
    let (lambda, free) = self.framed(|me| {
      let (binding, arg) = me.parameter::<A>(param)?;
      let mut inner = crate::rust::async_block::AsyncBlock {
        block: me.child::<U>(),
      };
      let _given = body(&mut inner, &arg)?;
      given_lambda::<U, _, crate::rust::promise::Promise<U::Value>, _>(
        inner.block,
        std::vec![binding],
        true,
      )
    })?;
    std::result::Result::Ok(lambda.reading(free).into_ex())
  }

  /// `async_arrow` for a body that ends in its value try: the body returns the `TryGiven` of its own body, from
  /// `AsyncBlock::try_give`.
  pub fn async_arrow_given<U, F>(
    &mut self,
    body: F,
  ) -> crate::rust::arrow::Arrow<'s, crate::rust::fn0::Fn0<crate::rust::promise::Promise<U::Value>>>
  where
    U: crate::rust::awaited::Awaited,
    F: for<'x> FnOnce(
      &mut crate::rust::async_block::AsyncBlock<'s, 'x, U, At>,
    ) -> std::result::Result<
      crate::rust::try_given::TryGiven<'s, 'x, U>,
      crate::error::build_error::BuildError,
    >,
  {
    let (lambda, free) = self.framed(|me| {
      let mut inner = crate::rust::async_block::AsyncBlock {
        block: me.child::<U>(),
      };
      let _given = body(&mut inner)?;
      given_lambda::<U, _, crate::rust::promise::Promise<U::Value>, _>(
        inner.block,
        std::vec![],
        true,
      )
    })?;
    std::result::Result::Ok(lambda.reading(free).into_ex())
  }
}

/// The arrow of `params` whose block body is `body`'s statements, the last of them the try `try_give` built,
/// annotated as returning a `Return`, and `async` when `asynchronous`.
fn given_lambda<'s, U, At, Return, L>(
  mut body: crate::rust::block::Block<'s, '_, U, At>,
  params: std::vec::Vec<crate::domain::ts_module::binding::Binding>,
  asynchronous: bool,
) -> crate::rust::gap_arrow::GapArrow<'s, L>
where
  U: crate::rust::ty::Ty,
  At: crate::rust::place::Place,
  Return: crate::rust::ty::Ty,
  L: crate::rust::ty::Ty,
{
  let returns = body.annotation(<Return as crate::rust::ty::Ty>::spelling()?)?;
  std::result::Result::Ok(crate::rust::lambda::Lambda::block(
    params,
    std::option::Option::Some(returns),
    body.into_stmts(),
    asynchronous,
  ))
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_two_parameter_and_a_parameterless_given_arrow_read_what_their_bodies_read() {
    // Test: an `arrow2_given` and an `async_arrow_given`, each built in an `if` and giving the `if`'s `fallback` from
    // its catch, are each refused with `OutOfScope` when declared at the root after the `if` closed. (`try_give`'s and
    // `AsyncBlock::try_give`'s tests show it for `arrow1_given` and `async_arrow1_given`.)
    // Justification: an arm's value is read when the arrow runs, so the arrow reads it; an arrow that outlived what it
    // reads would print a reference to a name that is not in scope.
    let pair = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let mut kept = std::option::Option::None;
        let yes = b.boolean(true);
        b.if_(&yes, |then| {
          let none = then.string("none");
          let fallback = then.constant("fallback", &none)?;
          kept = std::option::Option::Some(then.arrow2_given::<
            crate::rust::ts_string::TsString,
            crate::rust::ts_string::TsString,
            crate::rust::ts_string::TsString,
            _,
          >(["first", "second"], |body, first, _| {
            body.try_give(
              |_| std::result::Result::Ok((**first).clone()),
              |_| std::result::Result::Ok((*fallback).clone()),
            )
          })?);
          std::result::Result::Ok(())
        })?;
        match kept {
          std::option::Option::Some(pick) => b.constant("pick", &pick).map(|_| ()),
          std::option::Option::None => std::result::Result::Ok(()),
        }
      },
    )
    .err();
    let parameterless = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let mut kept = std::option::Option::None;
        let yes = b.boolean(true);
        b.if_(&yes, |then| {
          let none = then.string("none");
          let fallback = then.constant("fallback", &none)?;
          kept = std::option::Option::Some(
            then.async_arrow_given::<crate::rust::ts_string::TsString, _>(|body| {
              body.try_give(
                |a| std::result::Result::Ok(a.body().string("ready")),
                |_| std::result::Result::Ok((*fallback).clone()),
              )
            })?,
          );
          std::result::Result::Ok(())
        })?;
        match kept {
          std::option::Option::Some(ready) => b.constant("ready", &ready).map(|_| ()),
          std::option::Option::None => std::result::Result::Ok(()),
        }
      },
    )
    .err();
    let out_of_scope =
      std::option::Option::Some(crate::error::build_error::BuildError::OutOfScope {
        ident: std::string::String::from("fallback"),
      });
    std::assert_eq!(pair, out_of_scope);
    std::assert_eq!(parameterless, out_of_scope);
  }
}
