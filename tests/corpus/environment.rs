//! `emit_for_environment`: a corpus pair labelled with the environment it runs in (TW-10 E6).
//!
//! The module is compiled through the audited door (`compile_for_environment`), so a refused module writes
//! nothing. A module that passes is written as `corpus::emit` writes it, and a `<name>.<kind>.environment` marker
//! beside the pair holds the environment's name on one line (`service-worker`), so a type checker can choose the
//! library that environment has (`lib.webworker`, not `lib.dom`). Only a fixture that names its environment labels
//! its pair; a fixture that names none is written by `emit` and carries no label (Scott's rulings "Marker file" and
//! "New audited writer", 2026-11-20). No type verdict is run here or anywhere yet.
//!
//! Declared once by the suite's `main.rs`, beside `corpus`, whose `emit` it calls.
//!
//! Revision History
//! - 2026-11-20T15:55:39Z @AI(PRD-875-EXT TW-10 E6, on Scott's rulings "Marker file" and "New audited writer"): NEW.
//! - 2026-11-27T23:50:33Z @AI(PRD-875-EXT SPD-4, on Scott's ruling "Root tests into one binary"): declared once by `tests/suite/main.rs` (the doc says so); no code changes.

/// Compile `module` for `environment` through `port`, write the pair as `corpus::emit` does, and label it with the
/// environment's name; return the two script paths. A module the audit refuses writes nothing.
pub fn emit_for_environment<P: typewright::ports::crossing_port::CrossingPort + ?Sized>(
  name: &str,
  module: &typewright::domain::ts_module::module::TsModule,
  environment: typewright::domain::environment::target_environment::Environment,
  port: &P,
) -> std::result::Result<
  (std::path::PathBuf, std::path::PathBuf),
  std::boxed::Box<dyn std::error::Error>,
> {
  typewright::domain::compile_for_environment::compile_for_environment(module, environment, port)?;
  let (typescript, javascript) = crate::corpus::emit(name, module)?;
  std::fs::write(
    typescript.with_extension("environment"),
    [environment.name(), "\n"].concat(),
  )?;
  std::result::Result::Ok((typescript, javascript))
}
