//! `emit_for_environment`: a corpus pair labelled with the environment it runs in (TW-10 E6).
//!
//! The module is compiled through the audited door (`compile_for_environment`), so a refused module writes
//! nothing. A module that passes is written as `corpus::emit` writes it, and a `<name>.<kind>.environment` marker
//! beside the pair holds the environment's name on one line (`service-worker`), the name of the library that
//! environment has (`lib.webworker`, not `lib.dom`). Only a fixture that names its environment labels its pair; a
//! fixture that names none is written by `emit` and carries no label (the owner's rulings "Marker file" and "New
//! audited writer", 2026-11-20). No type verdict is run here. The strict type check (`verify.sh` step 13) does not
//! choose a library by the label: `@types/chrome` names DOM types, so it reads every typed program with `lib.dom`.
//!
//! Declared once by the suite's `main.rs`, beside `corpus` and `corpus_typed`, whose writers its caller passes.
//!
//! Revision History
//! - 2026-11-20T15:55:39Z @AI(typewright-v1 TW-10 E6, on the owner's rulings "Marker file" and "New audited writer"): NEW.
//! - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): declared once by `tests/suite/main.rs` (the doc says so); no code changes.
//! - 2026-11-29T21:43:48Z @AI(typewright-v1 the typed-layer label, on the owner's ruling "Typed-layer stems (Recommended)"): the pair is written by the writer the caller passes, last (`corpus::emit` for a model-layer program, `corpus_typed::emit_typed` for a typed-layer one), so an environment-labelled typed-layer pair carries both labels.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-12T17:10:49Z @AI(typewright-v1 0.2.0 Phase A, on the owner's ruling "Close all four as 0.2.0 (Recommended)"): the doc says the strict type check (`verify.sh` step 13) now runs and reads every typed program with `lib.dom`, not by this label; no code changed.

/// Compile `module` for `environment` through `port`, write the pair with `write` (`corpus::emit`, or
/// `corpus_typed::emit_typed` for a program built through the typed layer, which also labels its layer), and label it
/// with the environment's name; return the two script paths. A module the audit refuses writes nothing.
pub fn emit_for_environment<P: typewright::ports::crossing_port::CrossingPort + ?Sized>(
  name: &str,
  module: &typewright::domain::ts_module::module::TsModule,
  environment: typewright::domain::environment::target_environment::Environment,
  port: &P,
  write: fn(
    &str,
    &typewright::domain::ts_module::module::TsModule,
  ) -> std::io::Result<(std::path::PathBuf, std::path::PathBuf)>,
) -> std::result::Result<
  (std::path::PathBuf, std::path::PathBuf),
  std::boxed::Box<dyn std::error::Error>,
> {
  typewright::domain::compile_for_environment::compile_for_environment(module, environment, port)?;
  let (typescript, javascript) = write(name, module)?;
  std::fs::write(
    typescript.with_extension("environment"),
    [environment.name(), "\n"].concat(),
  )?;
  std::result::Result::Ok((typescript, javascript))
}
