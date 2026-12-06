//! `Ex<Unknown>::narrow`: a dynamically imported module's namespace, checked against a consumer's contract.
//!
//! Revision History
//! - 2026-12-05T09:37:26Z @AI(typewright-v1 16-module-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

impl<'s> crate::rust::ex::Ex<'s, crate::rust::unknown::Unknown> {
  /// `const t = self;`, then `if (typeof t !== "object" || t === null || typeof Reflect.get(t, "name") !==
  /// "function" || …) { throw new TypeError("module contract"); }` over every export `C` lists, then
  /// `const name = (t as { … });`: the namespace, typed by `C`. A mismatch throws, so an enclosing `Block::try_`
  /// recovers.
  ///
  /// # Errors
  ///
  /// `Unannotatable` when an export's parameter or result has no spelling; `Redeclared` while the script holds
  /// `Reflect` or `TypeError`, or when `name` is taken; `OutOfScope` when `self` reads a closed declaration.
  pub fn narrow<C: crate::rust::module_contract::ModuleContract>(
    &self,
    b: &mut crate::rust::block::Block<
      's,
      '_,
      impl crate::rust::ty::Ty,
      impl crate::rust::place::Place,
    >,
    name: &(impl crate::rust::binding_name::BindingName + ?Sized),
  ) -> std::result::Result<
    crate::rust::var::Var<'s, crate::rust::namespace::Namespace<C>>,
    crate::error::build_error::BuildError,
  > {
    type Expr = crate::domain::ts_module::expr::Expr;
    let ty = <crate::rust::namespace::Namespace<C> as crate::rust::ty::Ty>::ts_type().ok_or_else(
      || crate::error::build_error::BuildError::Unannotatable {
        ident: std::string::String::from(std::any::type_name::<C>()),
      },
    )?;
    b.scope.check(self.refs())?;
    let error = b.scope.ambient("TypeError")?;
    let reflect = b.scope.reflect_ref();
    let mut suffix = 0u64;
    let (held, id) = loop {
      let candidate = crate::domain::js_literal::js_ident::JsIdent::held_temporary(suffix);
      match b.scope.declare_resolved(candidate.into()) {
        std::result::Result::Err(crate::error::build_error::BuildError::Redeclared { .. }) => {
          suffix += 1
        }
        result => break result?,
      }
    };
    b.push(
      crate::domain::ts_module::stmt::Stmt::Const {
        binding: crate::domain::ts_module::binding::Binding::inferred(
          held.clone(),
          std::option::Option::Some(crate::domain::ts_module::types::TsType::Unknown),
        ),
        init: self.expr().clone(),
      },
      self.refs(),
    )?;
    let value = crate::rust::var::Var::<crate::rust::unknown::Unknown>::declared(held, id);
    let read = || value.expr().clone();
    let mut test = Expr::binary(
      crate::domain::ts_module::binary_op::BinaryOp::Or,
      Expr::binary(
        crate::domain::ts_module::binary_op::BinaryOp::StrictNotEquals,
        Expr::type_of(read()),
        Expr::string("object"),
      ),
      Expr::binary(
        crate::domain::ts_module::binary_op::BinaryOp::StrictEquals,
        read(),
        Expr::null(),
      ),
    );
    for spec in C::exports() {
      let export = Expr::method_call(
        Expr::ident(reflect.name().clone()),
        crate::domain::ts_module::member_name::MemberName::fixed(
          crate::domain::ts_module::host_member::GET,
        ),
        std::vec![read(), Expr::string(spec.name())],
      );
      test = Expr::binary(
        crate::domain::ts_module::binary_op::BinaryOp::Or,
        test,
        Expr::binary(
          crate::domain::ts_module::binary_op::BinaryOp::StrictNotEquals,
          Expr::type_of(export),
          Expr::string("function"),
        ),
      );
    }
    let refs = [
      value.refs(),
      std::slice::from_ref(&reflect),
      std::slice::from_ref(&error),
    ]
    .concat();
    b.push(
      crate::domain::ts_module::stmt::Stmt::If {
        test,
        consequent: std::vec![crate::domain::ts_module::stmt::Stmt::Throw(
          Expr::construct(
            Expr::ident(error.name().clone()),
            std::vec![Expr::string("module contract")],
          )
        )],
        alternate: std::option::Option::None,
      },
      &refs,
    )?;
    let checked = crate::rust::ex::Ex::from_parts(Expr::as_type(read(), ty), value.refs().to_vec());
    b.constant(name, &checked)
  }
}
