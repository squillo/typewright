//! `hook_entry!`: the only implementation of the sealed `HookEntry`, checked when the consumer's crate is checked.
//!
//! Revision History
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): NEW.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// Declares one entry of a hook contract: the consumer's own type implements `HookEntry` with the contract it
/// belongs to, its function marker (`Fn0` to `Fn3`) and the property it is written under. The macro also implements
/// the trait's seal, and adds a `const` item that checks the name, so a name that is not a plain identifier, or is
/// `__proto__`, `constructor` or `prototype`, fails `cargo check`, at this macro's line. The name is any constant
/// `&'static str` expression: a literal, or a path to a constant.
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
///
/// /// `onReady()`.
/// pub struct OnReady;
///
/// typewright::hook_entry! {
///   impl HookEntry for OnReady {
///     type Contract = TestHook;
///     type Signature = typewright::rust::fn0::Fn0<typewright::rust::ts_void::TsVoid>;
///     const NAME = "onReady";
///   }
/// }
/// let program = typewright::rust::script::Script::iife(
///   typewright::rust::script_kind::ScriptKind::Classic,
///   typewright::rust::print_style::PrintStyle::DoubleQuote,
///   |block| {
///     let ready = block.void_arrow(|_| std::result::Result::Ok(()))?;
///     block.export_hooks::<TestHook, _>(|hooks| {
///       hooks.set::<OnReady>(&ready);
///       std::result::Result::Ok(())
///     })
///   },
/// )?;
/// let js = program.js().to_owned();
/// std::assert!(js.contains("\"onReady\""));
/// # std::result::Result::<(), typewright::error::build_error::BuildError>::Ok(())
/// ```
///
/// A name that is a reserved word does not compile:
///
/// ```compile_fail,E0080
/// struct TestHook;
///
/// typewright::hook_contract! {
///   impl HookContract for TestHook {
///     const GLOBAL = "__TEST_HOOK__";
///   }
/// }
///
/// struct OnClass;
///
/// typewright::hook_entry! {
///   impl HookEntry for OnClass {
///     type Contract = TestHook;
///     type Signature = typewright::rust::fn0::Fn0<typewright::rust::ts_void::TsVoid>;
///     const NAME = "class";
///   }
/// }
/// ```
#[macro_export]
macro_rules! hook_entry {
  (
    impl HookEntry for $entry:ty {
      type Contract = $contract:ty;
      type Signature = $signature:ty;
      const NAME = $name:expr;
    }
  ) => {
    // Unlisted in diagnostics: an unsealed impl's error names the macro, not the types that used it.
    #[diagnostic::do_not_recommend]
    impl $crate::__private::hook_entry_seal::HookEntrySeal for $entry {}

    impl $crate::rust::hook_entry::HookEntry for $entry {
      type Contract = $contract;
      type Signature = $signature;
      const NAME: &'static str = $name;
    }

    const _: () = ::std::assert!(
      $crate::__private::valid_hook_name::valid_hook_name(
        <$entry as $crate::rust::hook_entry::HookEntry>::NAME
      ),
      "hook_entry!: the name is not an ASCII identifier, or is a reserved word, `undefined`, `NaN`, `Infinity`, \
       a `typewright$` name, `__proto__`, `constructor` or `prototype`"
    );
  };
}
