//! `Block::export_hooks`: the script's typed functions written into a harness's hook object, when one is there.
//!
//! Revision History
//! - 2026-12-05T14:59:41Z @AI(typewright-v1 18-hook-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): the global is no longer checked at run time: `hook_contract!` checks it at `cargo check`, and `export_hooks` asserts the same `const fn` check after monomorphization, the backstop of a contract that bypassed the seal (`BuildError::HookName` is gone).

impl<'s, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, '_, R, At>
{
  /// `const t = Reflect.get(globalThis, "GLOBAL");` then `if (t !== null && typeof t === "object") {
  /// Reflect.set(t, "name", value); … }`, one write per `set`, in order. With no hook object, or a value that is
  /// not an object, nothing is written and nothing throws.
  ///
  /// The global was checked when `hook_contract!` declared the contract; a contract that bypassed the seal with a
  /// refused global fails the build here.
  ///
  /// # Errors
  ///
  /// `OutOfScope` when a value reads a closed declaration; what `write` refuses.
  pub fn export_hooks<C, F>(
    &mut self,
    write: F,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>
  where
    C: crate::rust::hook_contract::HookContract,
    F: FnOnce(
      &mut crate::rust::hook_writes::HookWrites<'s, C>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    type Expr = crate::domain::ts_module::expr::Expr;
    const { std::assert!(crate::rust::valid_hook_name::valid_hook_name(C::GLOBAL)) };
    let global = C::GLOBAL;
    let mut writes = crate::rust::hook_writes::HookWrites::<'s, C>::new();
    write(&mut writes)?;
    let (writes, refs) = writes.into_parts();
    self.scope.check(&refs)?;
    let this = self.global_this();
    let read = self.reflect_get(&this, &self.string(global))?;
    let mut suffix = 0u64;
    let (held, id) = loop {
      let candidate = crate::domain::js_literal::js_ident::JsIdent::held_temporary(suffix);
      match self.scope.declare_resolved(candidate.into()) {
        std::result::Result::Err(crate::error::build_error::BuildError::Redeclared { .. }) => {
          suffix += 1
        }
        result => break result?,
      }
    };
    self.push(
      crate::domain::ts_module::stmt::Stmt::Const {
        binding: crate::domain::ts_module::binding::Binding::inferred(
          held.clone(),
          std::option::Option::Some(crate::domain::ts_module::types::TsType::Unknown),
        ),
        init: read.expr().clone(),
      },
      read.refs(),
    )?;
    let hook = crate::rust::var::Var::<crate::rust::unknown::Unknown>::declared(held, id);
    let reflect = self.scope.reflect_ref();
    let test = Expr::binary(
      crate::domain::ts_module::binary_op::BinaryOp::And,
      Expr::binary(
        crate::domain::ts_module::binary_op::BinaryOp::StrictNotEquals,
        hook.expr().clone(),
        Expr::null(),
      ),
      Expr::binary(
        crate::domain::ts_module::binary_op::BinaryOp::StrictEquals,
        Expr::type_of(hook.expr().clone()),
        Expr::string("object"),
      ),
    );
    let consequent = writes
      .into_iter()
      .map(|(name, value)| {
        crate::domain::ts_module::stmt::Stmt::Expression(Expr::method_call(
          Expr::ident(reflect.name().clone()),
          crate::domain::ts_module::member_name::MemberName::fixed(
            crate::domain::ts_module::host_member::SET,
          ),
          std::vec![hook.expr().clone(), Expr::string(name), value],
        ))
      })
      .collect();
    let all = [hook.refs(), std::slice::from_ref(&reflect), &refs].concat();
    self.push(
      crate::domain::ts_module::stmt::Stmt::If {
        test,
        consequent,
        alternate: std::option::Option::None,
      },
      &all,
    )
  }
}
