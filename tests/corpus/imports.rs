//! `imports_of`: the directory beside the corpus that holds the files one program imports.
//!
//! A program that imports a module (a module its consumer's contract describes, or ts-rs's bindings) type-checks only
//! beside a declaration of that module, at the path it imports it from. The corpus directory holds corpus files only
//! (the oracle refuses any other entry), so those files live beside it, under
//! `CARGO_TARGET_TMPDIR/typewright-corpus-imports/<name>.<kind>/`, at the paths the program imports them from
//! (`wasm/shim.d.ts`, `bindings/SharedItem.ts`). The strict TypeScript check (`scripts/ts-check.sh`) copies a stem's
//! directory next to that program alone, so no program sees what another imports. `imports_of` empties a pair's
//! directory before its test writes into it, and `scripts/verify.sh` removes them all with the corpus.
//!
//! Declared once by the suite's `main.rs`, beside `corpus` and `corpus_typed`.
//!
//! Revision History
//! - 2026-12-12T17:00:50Z @AI(typewright-v1 0.2.0 Phase A, on the owner's ruling "Close all four as 0.2.0 (Recommended)"): NEW. The
//!   declarations a corpus program imports, written where the strict TypeScript check finds them.

/// The directory holding every pair's imports, beside the corpus directory.
pub fn directory() -> std::path::PathBuf {
  std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("typewright-corpus-imports")
}

/// The directory, created empty, of the files the program at `typescript` imports: `typescript` is the `.ts` path a
/// corpus writer returned (`<name>.<kind>.ts`), and the directory is `<name>.<kind>/` under `directory()`. A file the
/// program imports as `./wasm/shim.js` is written there as `wasm/shim.d.ts`.
pub fn imports_of(typescript: &std::path::Path) -> std::io::Result<std::path::PathBuf> {
  let stem = typescript
    .file_name()
    .and_then(|name| name.to_str())
    .and_then(|name| name.strip_suffix(".ts"))
    .ok_or_else(|| {
      std::io::Error::new(
        std::io::ErrorKind::InvalidInput,
        "a corpus program's path ends with `<name>.<kind>.ts`",
      )
    })?;
  let imports = directory().join(stem);
  match std::fs::remove_dir_all(&imports) {
    std::result::Result::Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
      return std::result::Result::Err(error);
    }
    _ => {}
  }
  std::fs::create_dir_all(&imports)?;
  std::result::Result::Ok(imports)
}
