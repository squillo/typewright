//! `check_stubs`: refuse a session whose declared stub modules are malformed, before anything runs.
//!
//! A stub is loaded as an ES module, so its kind must be `Module` (a classic stub is a vector error, said
//! plainly, never loaded under the wrong grammar). A specifier is declared at most once: two stubs for
//! one specifier would make the served module depend on declaration order, which no browser's resolution
//! does. Both are `Malformed`, naming the specifier.
//!
//! Revision History
//! - 2026-10-23T19:35:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `Ok` when every stub is a module and no specifier is declared twice.
pub fn check_stubs(
  stubs: &[typewright::domain::vectors::stub_module::StubModule],
) -> std::result::Result<(), crate::harness_error::HarnessError> {
  let module = typewright::domain::artifact::script_kind::ScriptKind::Module;
  for (index, stub) in stubs.iter().enumerate() {
    if stub.source.kind() != module {
      return std::result::Result::Err(crate::harness_error::HarnessError::Malformed {
        reason: std::format!("the stub for `{}` must be an ES module", stub.specifier),
      });
    }
    if stubs[..index]
      .iter()
      .any(|earlier| earlier.specifier == stub.specifier)
    {
      return std::result::Result::Err(crate::harness_error::HarnessError::Malformed {
        reason: std::format!(
          "the specifier `{}` is declared by two stubs",
          stub.specifier
        ),
      });
    }
  }
  std::result::Result::Ok(())
}
