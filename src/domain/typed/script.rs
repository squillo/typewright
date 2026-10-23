//! `Script`: the entry point of the typed layer, building a whole module from typed statements.
//!
//! `Script::iife` runs a build closure over the root block and returns the body-model `TsModule`,
//! which `compile_native` prints in both projections. The closure is higher-ranked over the script's
//! brand, so nothing it builds can be carried out of it or into another script: a handle from one
//! script is a compile error in another.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): NEW. `iife`.
//! - 2026-10-23T13:35:21Z @AI(PRD-875-EXT TW-1): the package and every path in this file renamed squillo_tsgen -> typewright (name only; no behaviour change).

/// Builds typed scripts.
#[derive(Debug, Clone, Copy)]
pub struct Script;

impl Script {
  /// The house IIFE around the statements `build` writes.
  ///
  /// ```
  /// let module = typewright::domain::typed::script::Script::iife(
  ///   typewright::domain::artifact::script_kind::ScriptKind::Classic,
  ///   typewright::domain::ts_module::print_style::PrintStyle::HouseClassic,
  ///   |block| {
  ///     let selector = block.string("[data-role=\"media\"]");
  ///     let media = block.constant("MEDIA", &selector)?;
  ///     let document = block.document();
  ///     let found = document.query_selector(&media)?;
  ///     block.constant("found", &found)?;
  ///     std::result::Result::Ok(())
  ///   },
  /// )?;
  /// let artifact = typewright::domain::compile_native::compile_native(&module);
  /// std::assert_eq!(
  ///   artifact.js(),
  ///   "(function () {\n  const MEDIA = '[data-role=\"media\"]';\n  const found = document.querySelector(MEDIA);\n})();\n"
  /// );
  /// # std::result::Result::Ok::<(), typewright::error::build_error::BuildError>(())
  /// ```
  pub fn iife<F>(
    kind: crate::domain::artifact::script_kind::ScriptKind,
    style: crate::domain::ts_module::print_style::PrintStyle,
    build: F,
  ) -> std::result::Result<
    crate::domain::ts_module::module::TsModule,
    crate::error::build_error::BuildError,
  >
  where
    F: for<'s> FnOnce(
      &mut crate::domain::typed::block::Block<'s, '_, crate::domain::typed::ts_void::TsVoid>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    let mut scope = crate::domain::typed::scope::Scope::new()?;
    let mut root = crate::domain::typed::block::Block::root(&mut scope);
    build(&mut root)?;
    std::result::Result::Ok(crate::domain::ts_module::module::TsModule::iife(
      kind,
      style,
      root.into_stmts(),
    ))
  }
}
