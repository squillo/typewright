//! `TsRsBindings`: where a script imports ts-rs's declarations from, and the configuration they were exported with.
//!
//! ts-rs owns the shared TypeScript declarations; typewright adds the run-time proof (the owner's ruling "Build
//! option A (Recommended)"). A shared decode takes one of these at the call, in any script
//! (`then_decode_shared::<R>(b, &shared)`, the owner's ruling "Everywhere, bytes kept (Recommended)"), and takes `R`
//! and every type `R` reaches from ts-rs's files instead of declaring them again, after the agreement check
//! (`domain::data_model::ts_rs_agreement`) has compared ts-rs's declarations, read under `config`, with `R`'s serde
//! trace: a script built with `Script::module_iife` imports each one at its top level, and any other aliases each one
//! at the top of its body, from the same specifier. The decoder is still built from the serde trace.
//!
//! `config` must be the one the bindings were exported with (for `#[ts(export)]`, ts-rs reads it from the
//! environment, `ts_rs::Config::from_env`): its large-integer type decides how ts-rs spells `u64` and `i64`, and its
//! import extension is appended to each specifier, as ts-rs's own files import each other.
//!
//! Revision History
//! - 2026-12-09T03:27:05Z @AI(typewright-v1 ts-rs integration, on the owner's ruling "Build option A (Recommended)"): NEW.
//! - 2026-12-22T03:42:34Z @AI(typewright-v1 0.2.0 Phase C TsRs, on the owner's ruling "Everywhere, bytes kept (Recommended)"): docs only: the bindings are given to each shared decode, in any script, not held by a module script; no code changed.

/// A checked bindings root and the ts-rs configuration its files were exported with.
pub struct TsRsBindings {
  /// The checked root.
  bindings: crate::domain::data_model::ts_bindings::TsBindings,
  /// The configuration ts-rs exported with.
  config: ts_rs::Config,
}

impl TsRsBindings {
  /// The bindings at `root` (a module specifier, checked as `TsBindings::new` says), exported under `config`.
  ///
  /// ```
  /// let shared = typewright::rust::serde_trace::ts_rs_bindings::TsRsBindings::new(
  ///   "./bindings",
  ///   ts_rs::Config::new().with_large_int("number"),
  /// )?;
  /// std::assert_eq!(shared.root(), "./bindings");
  /// std::assert!(
  ///   typewright::rust::serde_trace::ts_rs_bindings::TsRsBindings::new("../up", ts_rs::Config::new()).is_err()
  /// );
  /// # std::result::Result::Ok::<(), typewright::error::build_error::BuildError>(())
  /// ```
  pub fn new(
    root: &str,
    config: ts_rs::Config,
  ) -> std::result::Result<TsRsBindings, crate::error::build_error::BuildError> {
    std::result::Result::Ok(TsRsBindings {
      bindings: crate::domain::data_model::ts_bindings::TsBindings::new(root)?,
      config,
    })
  }

  /// The root, as given.
  pub fn root(&self) -> &str {
    self.bindings.as_str()
  }

  /// The specifier of each type `R` reaches, by name, once ts-rs's declarations of them agree with `decls`, `R`'s
  /// serde trace; refused at the first disagreement.
  pub(crate) fn imports<R: ts_rs::TS + 'static>(
    &self,
    decls: &[crate::domain::data_model::data_decl::DataDecl],
  ) -> std::result::Result<
    std::collections::BTreeMap<std::string::String, std::string::String>,
    crate::error::build_error::BuildError,
  > {
    let closure = crate::rust::serde_trace::ts_rs_closure::TsRsClosure::of::<R>(&self.config);
    let texts: std::vec::Vec<std::string::String> =
      closure.iter().map(|(_, decl, _)| decl.clone()).collect();
    crate::domain::data_model::ts_rs_agreement::TsRsAgreement::check(decls, &texts)?;
    let mut imports = std::collections::BTreeMap::new();
    for (name, _, path) in closure {
      let specifier = self
        .bindings
        .specifier(&TsRsBindings::joined(&path), self.config.import_extension())?;
      imports.insert(name, specifier);
    }
    std::result::Result::Ok(imports)
  }

  /// `path` with its components joined by `/`: a parent is `..`, a current directory `.`, and a root or prefix an
  /// empty segment, so the specifier check refuses each; a part that is not UTF-8 keeps a replacement character,
  /// which the check refuses too.
  fn joined(path: &std::path::Path) -> std::string::String {
    path
      .components()
      .map(|component| match component {
        std::path::Component::Normal(part) => part.to_string_lossy().into_owned(),
        std::path::Component::ParentDir => std::string::String::from(".."),
        std::path::Component::CurDir => std::string::String::from("."),
        std::path::Component::RootDir | std::path::Component::Prefix(_) => {
          std::string::String::new()
        }
      })
      .collect::<std::vec::Vec<_>>()
      .join("/")
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn an_output_path_is_joined_by_slashes_and_an_escape_stays_visible() {
    // Test: `sub/Item.ts` joins as itself; a parent component is `..`, a current one `.`, and a root an empty
    // segment, each of which the specifier check then refuses.
    // Justification: ts-rs builds output paths with `PathBuf`, whose separator differs by platform; the specifier
    // is `/`-separated, and an escape must reach the check rather than be dropped by the join.
    let joined = |path: &str| super::TsRsBindings::joined(std::path::Path::new(path));
    std::assert_eq!(joined("sub/Item.ts"), "sub/Item.ts");
    std::assert_eq!(joined("../Item.ts"), "../Item.ts");
    std::assert_eq!(joined("./Item.ts"), "./Item.ts");
    std::assert_eq!(joined("/abs/Item.ts"), "/abs/Item.ts");
  }
}
