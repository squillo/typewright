//! `emit_typed`: a corpus pair labelled as built through the typed layer.
//!
//! A program built through `typewright::rust` (`Script`, `Block`, `Ex`) is written as `corpus::emit` writes a pair,
//! and a `<name>.<kind>.layer` marker beside it holds `typed` on one line. The label is the input the strict type
//! check selects by: `scripts/ts-check.sh` (`verify.sh` step 13) applies the zero-diagnostic verdict to exactly the
//! labelled stems. No type verdict is run here, in the tests that write the corpus. A model-layer or
//! randomized fixture is written by `corpus::emit` and carries no label; `emit` refuses a module the typed layer built
//! or one holding a constant the typed layer declared, and `emit_typed` refuses a module the typed layer did not
//! build, so each program gets exactly the label of the layer that built it.
//!
//! Declared once by the suite's `main.rs`, beside `corpus` and `corpus_environment`.
//!
//! Revision History
//! - 2026-11-29T21:43:48Z @AI(typewright-v1 the typed-layer label, on the owner's ruling "Typed-layer stems (Recommended)"): NEW.
//! - 2026-11-30T18:29:45Z @AI(typewright-v1 the typed-layer provenance flag, on the owner's ruling "Provenance flag (Recommended)"): `emit_typed` refuses a module the typed layer did not build.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-12T17:10:49Z @AI(typewright-v1 0.2.0 Phase A, on the owner's ruling "Close all four as 0.2.0 (Recommended)"): the doc names the strict type check (`scripts/ts-check.sh`, `verify.sh` step 13) as what selects by the label, which UCE's R6 recipe was to be; no code changed.

/// Write `module`, a program built through the typed layer, as `corpus::emit` writes a pair, and label it with a
/// `<name>.<kind>.layer` marker holding `typed` on one line; return the two script paths. A module the typed layer did
/// not build (`TsModule::from_typed_layer`) is refused, and nothing is written.
pub fn emit_typed(
  name: &str,
  module: &typewright::domain::ts_module::module::TsModule,
) -> std::io::Result<(std::path::PathBuf, std::path::PathBuf)> {
  if !module.from_typed_layer() {
    return std::result::Result::Err(std::io::Error::new(
      std::io::ErrorKind::InvalidInput,
      "the typed layer did not build the module: write it with `corpus::emit`, which gives it no label",
    ));
  }
  let (typescript, javascript) = crate::corpus::write_pair(name, module)?;
  std::fs::write(typescript.with_extension("layer"), "typed\n")?;
  std::result::Result::Ok((typescript, javascript))
}
