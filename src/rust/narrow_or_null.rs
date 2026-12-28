//! `Ex<Unknown>::narrow_or_null`: a value checked against a consumer's contract without a throw, bound to `null` when
//! it does not meet it.
//!
//! Revision History
//! - 2026-12-12T23:18:25Z @AI(typewright-v1 0.2.0 Phase B, on the owner's rulings "Contracts only (Recommended)" and "Non-throwing narrow (Recommended)"): NEW. The non-throwing door: the same run-time check as `narrow` (`contract_mismatch`), and `null` in place of the throw, so no `try` is needed around it and nothing a call through it throws is swallowed.
//! - 2026-12-14T15:03:51Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): the example declares its contract and export with `module_contract!` and `module_export!`, the only implementations of the now sealed traits; the printed program it pins is unchanged.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): `narrow_or_null` annotates from `Namespace`'s spelling through `Block::annotation`, so a contract the macros declare is never refused as `Unannotatable`; only a bypassed seal's backstop refuses; the errors say so.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

impl<'s> crate::rust::ex::Ex<'s, crate::rust::unknown::Unknown> {
  /// `const t = self;`, then `const name = typeof t !== "object" || t === null || typeof Reflect.get(t, "name") !==
  /// "function" || … ? null : (t as { … });` over every export `C` lists: the namespace typed by `C`, or `null` when
  /// the value does not meet `C`. It never throws. The result is `Nullable`, so no export is read until null is ruled
  /// out (`Block::guard_not_null`).
  ///
  /// ```
  /// struct Page;
  ///
  /// typewright::module_contract! {
  ///   impl ModuleContract for Page {
  ///     exports = [Ready];
  ///   }
  /// }
  ///
  /// struct Ready;
  ///
  /// typewright::module_export! {
  ///   impl ModuleExport for Ready {
  ///     type Contract = Page;
  ///     type Signature = typewright::rust::fn0::Fn0<typewright::rust::ts_void::TsVoid>;
  ///     const NAME = "ready";
  ///   }
  /// }
  ///
  /// let program = typewright::rust::script::Script::iife(
  ///   typewright::rust::script_kind::ScriptKind::Classic,
  ///   typewright::rust::print_style::PrintStyle::SingleQuote,
  ///   |b| {
  ///     let global = b.global_this();
  ///     let key = b.string("page");
  ///     let looked = b.reflect_get(&global, &key)?;
  ///     let page = looked.narrow_or_null::<Page>(b, "page")?;
  ///     let page = b.guard_not_null(&page)?;
  ///     b.run(&page.export::<Ready>()?.call0())
  ///   },
  /// )?;
  /// std::assert_eq!(
  ///   program.ts(),
  ///   "(function () {\n  const typewright$held0 = Reflect.get(globalThis, 'page');\n  const page = typeof \
  ///    typewright$held0 !== 'object' || typewright$held0 === null || typeof Reflect.get(typewright$held0, 'ready') \
  ///    !== 'function' ? null : (typewright$held0 as { ready: () => void });\n  if (page === null) {\n    return;\n  \
  ///    }\n  page.ready();\n})();\n"
  /// );
  /// # std::result::Result::Ok::<(), typewright::error::build_error::BuildError>(())
  /// ```
  ///
  /// Reading an export before null is ruled out does not compile:
  ///
  /// ```compile_fail,E0599
  /// fn call<'s>(
  ///   b: &mut typewright::rust::block::Block<
  ///     's,
  ///     '_,
  ///     typewright::rust::ts_void::TsVoid,
  ///     typewright::rust::in_page::InPage,
  ///   >,
  ///   looked: &typewright::rust::ex::Ex<'s, typewright::rust::unknown::Unknown>,
  /// ) -> std::result::Result<(), typewright::error::build_error::BuildError> {
  ///   let hook = looked.narrow_or_null::<typewright::examples::media_hook::MediaHook>(b, "hook")?;
  ///   let done = hook.export::<typewright::examples::media_hook::Done>()?;
  ///   std::result::Result::Ok(())
  /// }
  /// ```
  ///
  /// # Errors
  ///
  /// `Redeclared` while the script holds `Reflect`, when `name` is taken, or when a class an export's type queries is;
  /// `OutOfScope` when `self` reads a closed declaration; and the refusal of a contract whose export's seal was
  /// bypassed through `__private` (`Namespace`'s spelling, the backstop of that bypass). Every export the macros
  /// declare is spelled (the owner's ruling "Spell all (Recommended)").
  pub fn narrow_or_null<C: crate::rust::module_contract::ModuleContract>(
    &self,
    b: &mut crate::rust::block::Block<
      's,
      '_,
      impl crate::rust::ty::Ty,
      impl crate::rust::place::Place,
    >,
    name: &(impl crate::rust::binding_name::BindingName + ?Sized),
  ) -> std::result::Result<
    crate::rust::var::Var<
      's,
      crate::rust::nullable::Nullable<crate::rust::namespace::Namespace<C>>,
    >,
    crate::error::build_error::BuildError,
  > {
    type Expr = crate::domain::ts_module::expr::Expr;
    let ty =
      b.annotation(<crate::rust::namespace::Namespace<C> as crate::rust::ty::Ty>::spelling()?)?;
    b.scope.check(self.refs())?;
    let (value, mismatch, refs) = self.contract_mismatch::<C>(b)?;
    let namespace = Expr::as_type(value.expr().clone(), ty);
    let chosen = Expr::conditional(mismatch, Expr::null(), namespace);
    b.constant(name, &crate::rust::ex::Ex::from_parts(chosen, refs))
  }
}
