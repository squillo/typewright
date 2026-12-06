//! `type_names`: every type name a file declares, by the Rust name the naming rule gives it.
//!
//! A type name is an interface's or a type alias's (plan §3 counts 1,795 in lib.dom). Two lib names under one Rust
//! name are a collision, which the naming rule must not have.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Each Rust type name (`fold_type_name`) with the lib names that fold to it.
pub fn type_names(
  declarations: &crate::declarations::Declarations,
) -> std::collections::BTreeMap<std::string::String, std::collections::BTreeSet<std::string::String>>
{
  let mut names: std::collections::BTreeMap<
    std::string::String,
    std::collections::BTreeSet<std::string::String>,
  > = std::collections::BTreeMap::new();
  for name in declarations
    .interfaces
    .keys()
    .chain(declarations.type_aliases.keys())
  {
    names
      .entry(crate::fold_type_name::fold_type_name(name))
      .or_default()
      .insert(name.clone());
  }
  names
}

#[cfg(test)]
mod tests {
  #[test]
  fn interfaces_and_aliases_are_indexed_by_their_folded_name() {
    // Test: `HTMLElement` (interface) is under `HtmlElement`, `BlobPart` (alias) under `BlobPart`; `URL` and `Url`
    // collide under `Url`; a `declare var` and a function are not type names.
    // Justification: a hand marker is matched to its lib type through this index, and a collision must be visible
    // to be refused.
    match crate::parse_declarations::parse_declarations(
      "interface HTMLElement {}\ntype BlobPart = string;\ninterface URL {}\ninterface Url {}\ndeclare var v: number;\ndeclare function f(): void;\n",
    ) {
      std::result::Result::Ok(declarations) => {
        let names = super::type_names(&declarations);
        let set = |names: &[&str]| {
          names
            .iter()
            .map(|name| std::string::String::from(*name))
            .collect::<std::collections::BTreeSet<_>>()
        };
        std::assert_eq!(names.len(), 3);
        std::assert_eq!(names["HtmlElement"], set(&["HTMLElement"]));
        std::assert_eq!(names["BlobPart"], set(&["BlobPart"]));
        std::assert_eq!(names["Url"], set(&["URL", "Url"]));
      }
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }
}
