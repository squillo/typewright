//! `emit_typed`: a corpus pair labelled as built through the typed layer.
//!
//! A program built through `typewright::rust` (`Script`, `Block`, `Ex`) is written as `corpus::emit` writes a pair,
//! and a `<name>.<kind>.layer` marker beside it holds `typed` on one line. The label is the input a type verdict
//! selects by: UCE's R6 recipe applies the zero-diagnostic verdict to exactly the labelled stems, and until that recipe
//! exists the verdict reads NOT-RUN. No type verdict is run here or anywhere in this crate. A model-layer or
//! randomized fixture is written by `corpus::emit` and carries no label; `emit` refuses a module holding a constant
//! the typed layer declared, so such a fixture cannot be written without it.
//!
//! Declared once by the suite's `main.rs`, beside `corpus` and `corpus_environment`.
//!
//! Revision History
//! - 2026-11-29T21:43:48Z @AI(PRD-875-EXT the typed-layer label, on Scott's ruling "Typed-layer stems (Recommended)"): NEW.

/// Write `module`, a program built through the typed layer, as `corpus::emit` writes a pair, and label it with a
/// `<name>.<kind>.layer` marker holding `typed` on one line; return the two script paths.
pub fn emit_typed(
  name: &str,
  module: &typewright::domain::ts_module::module::TsModule,
) -> std::io::Result<(std::path::PathBuf, std::path::PathBuf)> {
  let (typescript, javascript) = crate::corpus::write_pair(name, module)?;
  std::fs::write(typescript.with_extension("layer"), "typed\n")?;
  std::result::Result::Ok((typescript, javascript))
}
