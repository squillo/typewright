//! A foreign function requires the argument type that its declaration prints.
//!
//! Revision History
//! - 2026-11-28T21:08:42Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): NEW. Compile-fail pin for the declared argument.


fn main() {
  // Test: pass a number to a foreign function declared to take a string.
  // Justification: a host contract must constrain the Rust call site.
  type Contract = typewright::rust::foreign_global::ForeignGlobal<
    typewright::rust::fn1::Fn1<typewright::rust::ts_string::TsString, typewright::rust::ts_void::TsVoid>,
  >;
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |block| {
      let global = Contract::function("Widget", &[typewright::domain::environment::target_environment::Environment::Page])?;
      block.foreign_call(&global, &block.number(1.0))?;
      Ok(())
    },
  );
}
