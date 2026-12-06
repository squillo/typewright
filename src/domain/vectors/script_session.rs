//! `ScriptSession`: everything an executor loads and does for one run, as data.
//!
//! In order: the host starts as `host`; the `preludes` load (in order); the script under test,
//! `artifact`, loads; its imports resolve only to `stub_modules`; the `kickoffs` run (in order); then
//! each of `reads` is read. Nothing here is script text an executor evaluates to drive the run: the
//! only scripts are the preludes, the stubs and the script under test (typewright-v1 plan W0-A).
//!
//! The script under test is a `ScriptSource`: `Generated` once its owning section prints it, and
//! counted `Legacy` until then (the extension's glue until W1B-EXT, a HEAD seam until its W2 cut),
//! so the one harness runs both without a public door into `ScriptArtifact`.
//!
//! Revision History
//! - 2026-10-15T01:50:00Z @AI(typewright-v1 W0-A): NEW. Six fields; LAST-POSITION thereafter (ch15 §172).
//! - 2026-10-15T05:00:00Z @AI(typewright-v1 W0-A review fix): `artifact` is a `ScriptSource` (was
//!   `ScriptArtifact`, whose constructor is now crate-private), so a legacy subject is counted debt.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One run's inputs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptSession {
  /// Scripts loaded before the script under test, in order (each generated, or counted legacy debt).
  pub preludes: std::vec::Vec<crate::domain::vectors::script_source::ScriptSource>,
  /// The script under test: generated, or counted legacy debt until its owning section prints it.
  pub artifact: crate::domain::vectors::script_source::ScriptSource,
  /// The only modules an import may resolve to.
  pub stub_modules: std::vec::Vec<crate::domain::vectors::stub_module::StubModule>,
  /// What runs after loading, in order; empty means load only.
  pub kickoffs: std::vec::Vec<crate::domain::vectors::kickoff::Kickoff>,
  /// What to read back when the run ends, in order.
  pub reads: std::vec::Vec<crate::domain::vectors::global_path::GlobalPath>,
  /// The host state the run starts from.
  pub host: crate::domain::vectors::host::host_fixture::HostFixture,
}
