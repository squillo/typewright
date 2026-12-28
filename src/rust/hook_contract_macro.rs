//! `hook_contract!`: the only implementation of the sealed `HookContract`, checked when the consumer's crate is
//! checked.
//!
//! Revision History
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): NEW.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// Declares a hook contract: the consumer's own type implements `HookContract` with the global a harness may set to
/// an object. The macro also implements the trait's seal, and adds a `const` item that checks the global, so a
/// global that is not a plain identifier, or is `__proto__`, `constructor` or `prototype`, fails `cargo check`, at
/// this macro's line. The global is any constant `&'static str` expression: a literal, or a path to a constant.
///
/// ```
/// /// The hook object a test harness may set.
/// pub struct TestHook;
///
/// typewright::hook_contract! {
///   impl HookContract for TestHook {
///     const GLOBAL = "__TEST_HOOK__";
///   }
/// }
/// let program = typewright::rust::script::Script::iife(
///   typewright::rust::script_kind::ScriptKind::Classic,
///   typewright::rust::print_style::PrintStyle::DoubleQuote,
///   |block| block.export_hooks::<TestHook, _>(|_| std::result::Result::Ok(())),
/// )?;
/// let js = program.js().to_owned();
/// std::assert!(js.contains("\"__TEST_HOOK__\""));
/// # std::result::Result::<(), typewright::error::build_error::BuildError>::Ok(())
/// ```
///
/// A global that reaches the prototype does not compile:
///
/// ```compile_fail,E0080
/// struct ProtoHook;
///
/// typewright::hook_contract! {
///   impl HookContract for ProtoHook {
///     const GLOBAL = "__proto__";
///   }
/// }
/// ```
#[macro_export]
macro_rules! hook_contract {
  (
    impl HookContract for $contract:ty {
      const GLOBAL = $global:expr;
    }
  ) => {
    // Unlisted in diagnostics: an unsealed impl's error names the macro, not the types that used it.
    #[diagnostic::do_not_recommend]
    impl $crate::__private::hook_contract_seal::HookContractSeal for $contract {}

    impl $crate::rust::hook_contract::HookContract for $contract {
      const GLOBAL: &'static str = $global;
    }

    const _: () = ::std::assert!(
      $crate::__private::valid_hook_name::valid_hook_name(
        <$contract as $crate::rust::hook_contract::HookContract>::GLOBAL
      ),
      "hook_contract!: the global is not an ASCII identifier, or is a reserved word, `undefined`, `NaN`, \
       `Infinity`, a `typewright$` name, `__proto__`, `constructor` or `prototype`"
    );
  };
}
