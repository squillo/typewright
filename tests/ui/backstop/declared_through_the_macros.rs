//! The backstop suite's one pass case: a source, a contract and an entry declared with the sealed macros build and run.
//! Its presence makes trybuild BUILD every case of the suite (it only checks a suite with no pass case), and a
//! post-monomorphization assert fails only a build.
//!
//! Revision History
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): NEW.
//! - 2026-12-24T18:01:13Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

struct Source;

typewright::script_url! {
  impl ScriptUrl for Source {
    const URL = "https://scripts.example/v1/sdk.js";
    const INTEGRITY = "sha384-xMqDcgxKoz1fxkY03Uz9sBbCgslnQiJhtwpo+tziappGOBe8eZYNkZAqMu07/+Lu";
  }
}

struct Hook;

typewright::hook_contract! {
  impl HookContract for Hook {
    const GLOBAL = "__TEST_HOOK__";
  }
}

struct OnReady;

typewright::hook_entry! {
  impl HookEntry for OnReady {
    type Contract = Hook;
    type Signature = typewright::rust::fn0::Fn0<typewright::rust::ts_void::TsVoid>;
    const NAME = "onReady";
  }
}

fn main() {
  let program = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::DoubleQuote,
    |b| {
      let ready = b.void_arrow(|_| Ok(()))?;
      b.load_script::<Source>(&ready)?;
      b.export_hooks::<Hook, _>(|hooks| {
        hooks.set::<OnReady>(&ready);
        Ok(())
      })
    },
  )
  .unwrap();
  let js = program.js().to_owned();
  assert!(js.contains("\"https://scripts.example/v1/sdk.js\""), "{js}");
  assert!(js.contains("\"__TEST_HOOK__\""), "{js}");
  assert!(js.contains("\"onReady\""), "{js}");
}
