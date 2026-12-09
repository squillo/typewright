//! `TsRsClosure`: every type ts-rs exports that a root type reaches, read through ts-rs's own API.
//!
//! ts-rs tells a type's dependencies through `TS::visit_dependencies`, each by its `TypeVisitor`; a type it exports
//! has an output path (`TS::output_path`), and a type it does not (a `String`, a `Vec`) has none and declares
//! nothing. The closure visits the root and then each exported dependency once, as `TS::export_all` does, and keeps,
//! for each, its name (`TS::ident`), its declaration text (`TS::decl`) and its output path, all under the author's
//! `ts_rs::Config`, the one its bindings were exported with.
//!
//! Revision History
//! - 2026-12-09T03:27:05Z @AI(typewright-v1 ts-rs integration, on the owner's ruling "Build option A (Recommended)"): NEW.

/// The exported types a root reaches, in the order ts-rs visits them.
pub(crate) struct TsRsClosure<'c> {
  /// The configuration the bindings were exported with.
  config: &'c ts_rs::Config,
  /// The types visited so far.
  seen: std::collections::HashSet<std::any::TypeId>,
  /// Each exported type's name, declaration text and output path.
  found: std::vec::Vec<(std::string::String, std::string::String, std::path::PathBuf)>,
}

impl<'c> TsRsClosure<'c> {
  /// The exported types `R` reaches, `R` first when ts-rs exports it.
  pub(crate) fn of<R: ts_rs::TS + 'static>(
    config: &'c ts_rs::Config,
  ) -> std::vec::Vec<(std::string::String, std::string::String, std::path::PathBuf)> {
    let mut closure = TsRsClosure {
      config,
      seen: std::collections::HashSet::new(),
      found: std::vec::Vec::new(),
    };
    ts_rs::TypeVisitor::visit::<R>(&mut closure);
    closure.found
  }
}

impl ts_rs::TypeVisitor for TsRsClosure<'_> {
  fn visit<T: ts_rs::TS + 'static + ?Sized>(&mut self) {
    if let std::option::Option::Some(path) = T::output_path()
      && self.seen.insert(std::any::TypeId::of::<T>())
    {
      self
        .found
        .push((T::ident(self.config), T::decl(self.config), path));
      T::visit_dependencies(self);
    }
  }
}
