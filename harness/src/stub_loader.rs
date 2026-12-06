//! `StubLoader`: the module loader a session installs, serving only the stub modules it declared.
//!
//! A specifier is matched EXACTLY as the importing script wrote it: there is no resolution against the
//! referrer, no extension search and no file system, so a specifier is served or it is not. Every request
//! is recorded in the order the engine made it (`requested`), served or refused. A specifier no stub was
//! declared for is REFUSED: the refusal is recorded (`Refusal::UnknownSpecifier`, never a pass) and the
//! import fails with a `TypeError`, as a browser's does for a specifier it cannot resolve.
//!
//! The loader is installed on EVERY context, even a session with no stubs. Boa's default loader reads
//! the file system relative to the working directory, so without this an import of any kind could read
//! a host file and make a run depend on where it ran. A test pins it through a static import.
//!
//! LIMIT, stated: Boa 0.22 hands the loader a `ModuleRequest` that can carry import attributes
//! (`import x from './a.json' with { type: 'json' }`). The generator cannot express them, so the loader
//! serves by specifier alone and ignores them; a hand-written module that used them would be served the
//! stub declared for its specifier whatever its attributes.
//!
//! Revision History
//! - 2026-10-23T19:20:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-23T20:20:00Z @AI(typewright-v1 P1): Boa 0.22: the hook takes a `ModuleRequest` (the specifier
//!   is read from it). The file-system claim above now names the test that pins it.
//! - 2026-10-23T20:35:00Z @AI(typewright-v1 P1): two unit tests: `register` refuses a second declaration of
//!   a specifier (no session test can reach that, `check_stubs` runs first), and a new loader is empty.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Serves declared stub modules by exact specifier and records every request and refusal.
#[derive(Default)]
pub struct StubLoader {
  /// The declared modules, by specifier (looked up, never iterated).
  modules: std::cell::RefCell<std::collections::BTreeMap<std::string::String, boa_engine::Module>>,
  /// Every specifier the engine asked for, in order.
  requested: std::cell::RefCell<std::vec::Vec<std::string::String>>,
  /// Every request that matched no declared stub, in order.
  refusals: std::cell::RefCell<std::vec::Vec<typewright::domain::vectors::refusal::Refusal>>,
}

impl StubLoader {
  /// An empty loader: every request is refused until a stub is registered.
  pub fn new() -> std::rc::Rc<StubLoader> {
    std::rc::Rc::new(StubLoader::default())
  }

  /// Declares `module` for `specifier`. Returns `false`, changing nothing, when one is already declared.
  pub fn register(&self, specifier: &str, module: boa_engine::Module) -> bool {
    let mut modules = self.modules.borrow_mut();
    if modules.contains_key(specifier) {
      return false;
    }
    modules.insert(std::string::String::from(specifier), module);
    true
  }

  /// Every specifier requested so far, in request order, served or refused.
  pub fn requested(&self) -> std::vec::Vec<std::string::String> {
    self.requested.borrow().clone()
  }

  /// Every refusal so far, in the order it happened.
  pub fn refusals(&self) -> std::vec::Vec<typewright::domain::vectors::refusal::Refusal> {
    self.refusals.borrow().clone()
  }
}

impl boa_engine::module::ModuleLoader for StubLoader {
  async fn load_imported_module(
    self: std::rc::Rc<Self>,
    _referrer: boa_engine::module::Referrer,
    request: boa_engine::module::ModuleRequest,
    _context: &std::cell::RefCell<&mut boa_engine::Context>,
  ) -> boa_engine::JsResult<boa_engine::Module> {
    let text = request.specifier().to_std_string_escaped();
    self.requested.borrow_mut().push(text.clone());
    let found = self.modules.borrow().get(&text).cloned();
    match found {
      std::option::Option::Some(module) => std::result::Result::Ok(module),
      std::option::Option::None => {
        let message = std::format!("failed to resolve module specifier '{text}'");
        self.refusals.borrow_mut().push(
          typewright::domain::vectors::refusal::Refusal::UnknownSpecifier { specifier: text },
        );
        std::result::Result::Err(
          boa_engine::JsNativeError::typ()
            .with_message(message)
            .into(),
        )
      }
    }
  }
}

#[cfg(test)]
mod tests {
  /// A context and the generated text of the specimen's `./values.js` stub, parsed as a module.
  fn module_in(
    context: &mut boa_engine::Context,
  ) -> std::result::Result<boa_engine::Module, std::boxed::Box<dyn std::error::Error>> {
    let artifact = typewright::domain::compile_native::compile_native(
      &typewright::examples::es_module_pair::values()?,
    );
    std::result::Result::Ok(crate::parse_module::parse_module(
      context,
      "test stub",
      artifact.js(),
    )?)
  }

  #[test]
  fn a_specifier_is_declared_once_and_a_second_declaration_changes_nothing()
  -> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
    // Test: registering a specifier twice returns true then false, and a different specifier registers.
    // Justification: `check_stubs` rejects a duplicate before a session reaches the loader, so only this
    // test holds the loader to the same rule itself: a second declaration must never replace the first,
    // or the module served would depend on declaration order.
    let mut context = boa_engine::Context::default();
    let loader = super::StubLoader::new();
    std::assert!(loader.register("./a.js", module_in(&mut context)?));
    std::assert!(!loader.register("./a.js", module_in(&mut context)?));
    std::assert!(loader.register("./b.js", module_in(&mut context)?));
    std::result::Result::Ok(())
  }

  #[test]
  fn a_new_loader_has_seen_nothing() {
    // Test: before any request, nothing is recorded as requested or refused.
    // Justification: a session's outcome reports exactly what the engine asked for; stale state from a
    // construction default would appear in every outcome.
    let loader = super::StubLoader::new();
    std::assert!(loader.requested().is_empty());
    std::assert!(loader.refusals().is_empty());
  }
}
