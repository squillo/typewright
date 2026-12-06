//! The corpus a test target hands to the independent verifiers.
//!
//! A fixture that builds a `TsModule` calls `emit`, which compiles it and writes its TypeScript and
//! JavaScript projections side by side under `CARGO_TARGET_TMPDIR/typewright-corpus/` as
//! `<name>.<kind>.ts`, `<name>.<kind>.audit.ts` and `<name>.<kind>.js` (`<kind>` is `classic` or `module`), plus
//! `<name>.<kind>.digest`: the structural digest of the MODEL (`digest`), one line per projection, that the
//! oracle compares with its own digest of oxc's parse of the printed text. The `.ts` and `.js` files are
//! the generator's own bytes, unmodified: a verifier reads them and trusts nothing else about the
//! generator, so one fixture builder feeds every verifier (the oracle today, a type checker next) and
//! no fixture is written twice.
//!
//! Declared once, by the one test suite (`tests/suite/main.rs`), and named from each module as `crate::corpus`;
//! cargo does not build this directory as a test target of its own.
//!
//! typewright-v1 TW-5. GENERIC ONLY (the design book ch15 §478): nothing here names a product or surface.
//!
//! Revision History
//! - 2026-10-23T08:20:00Z @AI(typewright-v1 TW-5): NEW.
//! - 2026-10-23T13:35:21Z @AI(typewright-v1 TW-1): the package and every path in this file renamed the predecessor generator -> typewright (name only; no behaviour change).
//! - 2026-10-23T21:50:00Z @AI(typewright-v1 P2): `emit` takes the MODEL (it compiles the artifact itself) and
//!   also writes the `.digest` file; `digest` is the model-side structural digest. The five call sites
//!   pass the module they already built; the bytes written to `.ts` and `.js` are unchanged.
//! - 2026-11-16T02:00:00Z @AI(typewright-v1 A2 step E): `emit` writes a `.shipped` marker beside every pair, holding `PUBLISH_GLOBAL`: the one spelling, passed to the oracle as data.
//! - 2026-11-20T15:55:39Z @AI(typewright-v1 TW-10 E6): `emit` removes an earlier `.environment` marker of the same name, so a pair written with no environment never keeps a label (`environment.rs` writes the label).
//! - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): declared once by `tests/suite/main.rs` (the doc says so); no code changes.
//! - 2026-11-29T19:24:24Z @AI(typewright-v1 TW-4 audit projection, per the PRD's §3.6 "The audit projection" and §3.2 "derived, never supplied"): emit the audit sibling under the same stem.
//! - 2026-11-29T21:41:07Z @AI(typewright-v1 the typed-layer label, on the owner's ruling "Typed-layer stems (Recommended)"): `emit` refuses a module that holds a constant the typed layer declared (its audit projection differs from its TypeScript), so a typed-layer fixture cannot be written without the label; the pair itself is written by `write_pair`, which `emit` and `corpus_typed::emit_typed` share and which also removes a `.layer` label an earlier run left.
//! - 2026-11-30T18:29:45Z @AI(typewright-v1 the typed-layer provenance flag, on the owner's ruling "Provenance flag (Recommended)"): `emit` refuses a module the typed layer built, before the audit check, which still refuses its statements copied into a model module.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

pub mod digest;

/// The directory the corpus is written to, under the target directory cargo gives integration tests.
pub fn directory() -> std::path::PathBuf {
  std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("typewright-corpus")
}

/// The kind label a corpus file name carries.
fn label(kind: typewright::domain::artifact::script_kind::ScriptKind) -> &'static str {
  match kind {
    typewright::domain::artifact::script_kind::ScriptKind::Classic => "classic",
    typewright::domain::artifact::script_kind::ScriptKind::Module => "module",
  }
}

/// Compile `module` and write it as `<name>.<kind>.ts` and `<name>.<kind>.js`, plus the model's digest
/// as `<name>.<kind>.digest` (`ts <digest>` and `js <digest>`, one per line), replacing any earlier files
/// of that name, and return the two script paths. `name` is a plain stem: no dot and no path separator,
/// so a pair's file name always splits into exactly name, kind and extension.
///
/// This is the writer of a pair that carries no typed-layer label, so it refuses, and writes nothing for, a module
/// the typed layer built (`TsModule::from_typed_layer`) or wrote into: one whose audit projection differs from its
/// TypeScript. Only `Block::constant` makes a binding whose type is printed in the audit projection alone, so a module
/// holding one holds a constant the typed layer declared, even when its statements were copied into a model module. A
/// typed-layer program is written by `corpus_typed::emit_typed`.
pub fn emit(
  name: &str,
  module: &typewright::domain::ts_module::module::TsModule,
) -> std::io::Result<(std::path::PathBuf, std::path::PathBuf)> {
  let artifact = typewright::domain::compile_native::compile_native(module);
  if module.from_typed_layer() {
    return std::result::Result::Err(std::io::Error::new(
      std::io::ErrorKind::InvalidInput,
      "the typed layer built the module: write it with `corpus_typed::emit_typed`, which labels it",
    ));
  }
  if artifact.audit_ts() != artifact.ts() {
    return std::result::Result::Err(std::io::Error::new(
      std::io::ErrorKind::InvalidInput,
      "the module holds a constant the typed layer declared: write a typed-layer program with \
       `corpus_typed::emit_typed`, which labels it",
    ));
  }
  write_pair(name, module)
}

/// Compile `module` and write its pair, its audit sibling, its digest and its `.shipped` marker as `emit`
/// describes, removing any label an earlier run left under the same name, and return the two script paths. It
/// checks nothing about the layer: `emit` and `corpus_typed::emit_typed` are its two callers, and each decides
/// that before it calls.
pub fn write_pair(
  name: &str,
  module: &typewright::domain::ts_module::module::TsModule,
) -> std::io::Result<(std::path::PathBuf, std::path::PathBuf)> {
  if name.is_empty() || name.contains(['.', '/', '\\']) {
    return std::result::Result::Err(std::io::Error::new(
      std::io::ErrorKind::InvalidInput,
      "a corpus name is a plain stem: no dot, no path separator",
    ));
  }
  let artifact = typewright::domain::compile_native::compile_native(module);
  let directory = directory();
  std::fs::create_dir_all(&directory)?;
  let stem = [name, ".", label(artifact.kind())].concat();
  let typescript = directory.join([stem.as_str(), ".ts"].concat());
  let javascript = directory.join([stem.as_str(), ".js"].concat());
  let digests = directory.join([stem.as_str(), ".digest"].concat());
  std::fs::write(&typescript, artifact.ts())?;
  std::fs::write(&javascript, artifact.js())?;
  std::fs::write(typescript.with_extension("audit.ts"), artifact.audit_ts())?;
  std::fs::write(
    &digests,
    std::format!(
      "ts {}\njs {}\n",
      digest::digest(module, true),
      digest::digest(module, false)
    ),
  )?;
  // Every program this corpus holds is one that could ship, so each is marked as shipped with the names only
  // the test host provides. The oracle refuses the pair if either projection names one.
  std::fs::write(
    directory.join([stem.as_str(), ".shipped"].concat()),
    [
      typewright::domain::vectors::host::publish_global::PUBLISH_GLOBAL,
      "\n",
    ]
    .concat(),
  )?;
  // A pair names its environment only when `environment::emit_for_environment` writes it, and its layer only when
  // `corpus_typed::emit_typed` writes it, each after this; so a label an earlier run left under the same name is
  // removed.
  for label in ["environment", "layer"] {
    match std::fs::remove_file(typescript.with_extension(label)) {
      std::result::Result::Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
        return std::result::Result::Err(error);
      }
      _ => {}
    }
  }
  std::result::Result::Ok((typescript, javascript))
}
