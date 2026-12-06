//! `lib_names`: each Rust type name the naming rule gives a lib type, with that lib type.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The Rust-name-to-lib-name map of `declarations`; a fold shared by two lib names is a `Collision`.
pub fn lib_names(
  declarations: &crate::declarations::Declarations,
) -> std::result::Result<
  std::collections::BTreeMap<std::string::String, std::string::String>,
  crate::dom_gen_error::DomGenError,
> {
  crate::type_names::type_names(declarations)
    .into_iter()
    .map(|(rust, names)| {
      match <[std::string::String; 1]>::try_from(names.into_iter().collect::<std::vec::Vec<_>>()) {
        std::result::Result::Ok([lib]) => std::result::Result::Ok((rust, lib)),
        std::result::Result::Err(names) => {
          std::result::Result::Err(crate::dom_gen_error::DomGenError::Collision {
            rust,
            lib: names.join(", "),
          })
        }
      }
    })
    .collect()
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_fold_names_one_lib_type_or_the_names_collide() {
    // Test: `HTMLElement` and `BlobPart` map from their folds; `URL` with `Url` is a `Collision` naming both.
    // Justification: a marker is matched to its lib type through this map; a fold naming two would match one of
    // them arbitrarily.
    let parse = |source: &str| match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(declarations) => declarations,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let names = super::lib_names(&parse(
      "interface HTMLElement {}\ntype BlobPart = string;\n",
    ));
    let expected: std::collections::BTreeMap<std::string::String, std::string::String> =
      [("BlobPart", "BlobPart"), ("HtmlElement", "HTMLElement")]
        .into_iter()
        .map(|(rust, lib)| {
          (
            std::string::String::from(rust),
            std::string::String::from(lib),
          )
        })
        .collect();
    std::assert_eq!(names, std::result::Result::Ok(expected));
    std::assert_eq!(
      super::lib_names(&parse("interface URL {}\ninterface Url {}\n")),
      std::result::Result::Err(crate::dom_gen_error::DomGenError::Collision {
        rust: std::string::String::from("Url"),
        lib: std::string::String::from("URL, Url")
      })
    );
  }
}
