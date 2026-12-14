//! `Lambda<'s, T>`: an arrow of type `T` that a `Gap` built, the only value a forward function's body can be.
//!
//! A forward function (`Block::forward`) prints as a hoisted `function name(params): R { body }`, which needs the
//! arrow's own parameters, return annotation and statements. A name that holds an arrow has none of them, and no other
//! value is a function body. So only the arrow builders of a `Gap` make a `Lambda`, and the closure `forward` takes
//! must return one: a body that is no arrow, or no body at all, is a compile error, not a refusal when the script is
//! built. A `Lambda` is also the arrow's value (it dereferences to `Ex<'s, T>`), so a gap can hold it in a `const` and
//! any arrow can call it.
//!
//! It keeps the parts of both spellings, built from one set: the arrow, `(params): R => value` or
//! `(params): R => { body }`, and the declaration's body, where an expression body is `return value;`.
//!
//! Revision History
//! - 2026-12-14T07:24:47Z @AI(typewright-v1 0.2.0 Phase C E, on the owner's ruling "Yes, all of Phase C (Recommended)"): NEW. The body of a forward function, carrying `ForwardBody` (no arrow, no body) as a compile error.

/// An arrow of type `T`, with the parameters, return annotation and body a function declaration of it prints.
pub struct Lambda<'s, T: crate::rust::ty::Ty> {
  arrow: crate::rust::ex::Ex<'s, T>,
  params: std::vec::Vec<crate::domain::ts_module::binding::Binding>,
  returns: std::option::Option<crate::domain::ts_module::types::TsType>,
  body: std::vec::Vec<crate::domain::ts_module::stmt::Stmt>,
  is_async: bool,
}

impl<'s, T: crate::rust::ty::Ty> Lambda<'s, T> {
  /// `(params): returns => { body }`, `async` when `is_async`; it reads nothing until `reading`.
  pub(crate) fn block(
    params: std::vec::Vec<crate::domain::ts_module::binding::Binding>,
    returns: std::option::Option<crate::domain::ts_module::types::TsType>,
    body: std::vec::Vec<crate::domain::ts_module::stmt::Stmt>,
    is_async: bool,
  ) -> Lambda<'s, T> {
    let arrow = if is_async {
      crate::domain::ts_module::expr::Expr::async_arrow(
        params.clone(),
        returns.clone(),
        body.clone(),
      )
    } else {
      crate::domain::ts_module::expr::Expr::arrow(params.clone(), returns.clone(), body.clone())
    };
    Lambda {
      arrow: crate::rust::ex::Ex::from_parts(arrow, std::vec::Vec::new()),
      params,
      returns,
      body,
      is_async,
    }
  }

  /// `(params): returns => value` when `before` is empty, else `(params): returns => { before; return value; }`,
  /// `async` when `is_async`; as a declaration, its body is `before` and `return value;`. It reads nothing until
  /// `reading`.
  pub(crate) fn value(
    params: std::vec::Vec<crate::domain::ts_module::binding::Binding>,
    returns: std::option::Option<crate::domain::ts_module::types::TsType>,
    before: std::vec::Vec<crate::domain::ts_module::stmt::Stmt>,
    value: crate::domain::ts_module::expr::Expr,
    is_async: bool,
  ) -> Lambda<'s, T> {
    let expression = before.is_empty();
    let mut body = before;
    body.push(crate::domain::ts_module::stmt::Stmt::Return(
      std::option::Option::Some(value.clone()),
    ));
    if !expression {
      return Lambda::block(params, returns, body, is_async);
    }
    let arrow = if is_async {
      crate::domain::ts_module::expr::Expr::async_value_arrow(
        params.clone(),
        returns.clone(),
        value,
      )
    } else {
      crate::domain::ts_module::expr::Expr::value_arrow(params.clone(), returns.clone(), value)
    };
    Lambda {
      arrow: crate::rust::ex::Ex::from_parts(arrow, std::vec::Vec::new()),
      params,
      returns,
      body,
      is_async,
    }
  }

  /// This arrow, reading `free`: the outer declarations its closed frame read.
  pub(crate) fn reading(
    self,
    free: std::vec::Vec<crate::rust::decl_ref::DeclRef>,
  ) -> Lambda<'s, T> {
    Lambda {
      arrow: crate::rust::ex::Ex::from_parts(self.arrow.expr().clone(), free),
      ..self
    }
  }

  /// The arrow's value alone, as a block's arrow builders give it.
  pub(crate) fn into_ex(self) -> crate::rust::ex::Ex<'s, T> {
    self.arrow
  }

  /// `function name(params): returns { body }`, `async function` when the arrow is async.
  pub(crate) fn declaration(
    self,
    name: crate::domain::js_literal::js_ident::JsIdent,
  ) -> crate::domain::ts_module::function_decl::FunctionDecl {
    let declared = crate::domain::ts_module::function_decl::FunctionDecl::new(
      name,
      self.params,
      self.returns,
      self.body,
    );
    if self.is_async {
      declared.asynchronous()
    } else {
      declared
    }
  }
}

impl<'s, T: crate::rust::ty::Ty> std::ops::Deref for Lambda<'s, T> {
  type Target = crate::rust::ex::Ex<'s, T>;

  fn deref(&self) -> &crate::rust::ex::Ex<'s, T> {
    &self.arrow
  }
}
