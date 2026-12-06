//! `key_names`: the key of each DOM name the generated maps declare, named by one table of the ledger.
//!
//! The table must name exactly the declared names: one it lacks is missing, and one the maps no longer declare is
//! stale, which would read as a key while generating none. A name the ledger gives a hand key (`click` is `Click`)
//! is that hand key, which must be the same DOM name, and every hand key must be reached so: the hand keys are
//! reused, not shadowed by a second `Click`, whose shared name would make rustc print both with long paths in the
//! pinned diagnostics. Any other name is the ledger's name with the `suffix` (`Tag` for tags), at `module`; when that
//! is already `taken` (a lib type, a hand marker or a prelude name), it gains the suffix `Key` (`FormDataKey`,
//! `CopyKey`). A name taken even so, or one two keys would share, is refused.
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Each name of `declared` mapped to its key, given the ledger's `table`, the `hand` keys (Rust name to DOM name and
/// path), the `taken` names, the `suffix` and the `module` the generated keys are in.
pub fn key_names(
  table: &std::collections::BTreeMap<std::string::String, std::string::String>,
  declared: &std::collections::BTreeSet<std::string::String>,
  hand: &std::collections::BTreeMap<
    std::string::String,
    (std::string::String, std::string::String),
  >,
  taken: &std::collections::BTreeSet<std::string::String>,
  suffix: &str,
  module: &str,
) -> std::result::Result<
  std::collections::BTreeMap<std::string::String, crate::key_name::KeyName>,
  crate::dom_gen_error::DomGenError,
> {
  let refused = |reason: std::string::String| crate::dom_gen_error::DomGenError::Keys { reason };
  if let std::option::Option::Some(stale) = table.keys().find(|dom| !declared.contains(*dom)) {
    return std::result::Result::Err(refused(std::format!(
      "`{stale}` is in dom-gen/keys.toml, but no generated map of `{module}` declares it"
    )));
  }
  let mut names = std::collections::BTreeMap::new();
  let mut seen: std::collections::BTreeMap<std::string::String, std::string::String> =
    std::collections::BTreeMap::new();
  for dom in declared {
    let base = table.get(dom).ok_or_else(|| {
      refused(std::format!(
        "`{dom}` has no Rust name in dom-gen/keys.toml"
      ))
    })?;
    let name = match hand.get(base) {
      std::option::Option::Some((hand_dom, path)) if hand_dom == dom => crate::key_name::KeyName {
        rust: base.clone(),
        path: path.clone(),
        hand: true,
      },
      std::option::Option::Some((hand_dom, _)) => {
        return std::result::Result::Err(refused(std::format!(
          "`{dom}` is `{base}`, but the hand key `{base}` is `{hand_dom}`"
        )));
      }
      std::option::Option::None => {
        let named = std::format!("{base}{suffix}");
        let rust = if taken.contains(&named) {
          named + "Key"
        } else {
          named
        };
        if taken.contains(&rust) {
          return std::result::Result::Err(refused(std::format!(
            "`{dom}` would be `{rust}`, which is already a name"
          )));
        }
        crate::key_name::KeyName {
          path: std::format!("{module}::{rust}"),
          rust,
          hand: false,
        }
      }
    };
    if let std::option::Option::Some(other) = seen.insert(name.rust.clone(), dom.clone()) {
      return std::result::Result::Err(refused(std::format!(
        "`{other}` and `{dom}` would both be `{}`",
        name.rust
      )));
    }
    names.insert(dom.clone(), name);
  }
  if let std::option::Option::Some(unused) = hand.keys().find(|rust| !seen.contains_key(*rust)) {
    return std::result::Result::Err(refused(std::format!(
      "the hand key `{unused}` is not the ledger's name for its event"
    )));
  }
  std::result::Result::Ok(names)
}

#[cfg(test)]
mod tests {
  fn strings(names: &[&str]) -> std::collections::BTreeSet<std::string::String> {
    names
      .iter()
      .map(|name| std::string::String::from(*name))
      .collect()
  }

  fn table(
    entries: &[(&str, &str)],
  ) -> std::collections::BTreeMap<std::string::String, std::string::String> {
    entries
      .iter()
      .map(|(dom, rust)| {
        (
          std::string::String::from(*dom),
          std::string::String::from(*rust),
        )
      })
      .collect()
  }

  fn hand()
  -> std::collections::BTreeMap<std::string::String, (std::string::String, std::string::String)> {
    std::iter::once((
      std::string::String::from("Click"),
      (
        std::string::String::from("click"),
        std::string::String::from("crate::rust::click::Click"),
      ),
    ))
    .collect()
  }

  #[test]
  fn a_key_is_the_ledgers_name_a_hand_key_is_reused_and_a_taken_name_gains_key() {
    // Test: with `FormData` and `Copy` taken, `click` is the hand `Click` at its own path, `keydown` is `KeyDown` and
    // `formdata` and `copy` are `FormDataKey` and `CopyKey`, all at `m`; with the suffix `Tag`, `var` is `VarTag`.
    // Justification: a second `Click`, a `FormData` key beside the `FormData` marker, or a `Copy` beside the prelude
    // trait would each make rustc print a pinned type with its long path.
    let taken = strings(&["FormData", "Copy"]);
    let names = match super::key_names(
      &table(&[
        ("click", "Click"),
        ("copy", "Copy"),
        ("formdata", "FormData"),
        ("keydown", "KeyDown"),
      ]),
      &strings(&["click", "copy", "formdata", "keydown"]),
      &hand(),
      &taken,
      "",
      "m",
    ) {
      std::result::Result::Ok(names) => names,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let found: std::vec::Vec<(&str, &str, &str, bool)> = names
      .iter()
      .map(|(dom, key)| (dom.as_str(), key.rust.as_str(), key.path.as_str(), key.hand))
      .collect();
    std::assert_eq!(
      found,
      std::vec![
        ("click", "Click", "crate::rust::click::Click", true),
        ("copy", "CopyKey", "m::CopyKey", false),
        ("formdata", "FormDataKey", "m::FormDataKey", false),
        ("keydown", "KeyDown", "m::KeyDown", false),
      ]
    );
    let tags = super::key_names(
      &table(&[("var", "Var")]),
      &strings(&["var"]),
      &std::collections::BTreeMap::new(),
      &strings(&["Var"]),
      "Tag",
      "t",
    );
    std::assert_eq!(
      tags.map(|names| names["var"].path.clone()),
      std::result::Result::Ok(std::string::String::from("t::VarTag"))
    );
  }

  #[test]
  fn a_missing_stale_or_doubled_name_and_a_hand_key_of_another_event_are_refused() {
    // Test: each of these is `Keys`, naming what is wrong: a declared name with no entry; an entry no map declares;
    // `dblclick` named `Click`, which the hand `Click` is not; the hand `Click` never reached; `FormData` and
    // `FormDataKey` both taken; and two DOM names whose keys would share one name.
    // Justification: each would generate a key that names the wrong event, no key, or two keys of one name.
    let refused = |result: std::result::Result<
      std::collections::BTreeMap<std::string::String, crate::key_name::KeyName>,
      crate::dom_gen_error::DomGenError,
    >,
                   reason: &str| {
      std::assert_eq!(
        result,
        std::result::Result::Err(crate::dom_gen_error::DomGenError::Keys {
          reason: std::string::String::from(reason),
        })
      );
    };
    let none = std::collections::BTreeMap::new();
    let nothing = std::collections::BTreeSet::new();
    refused(
      super::key_names(&table(&[]), &strings(&["load"]), &none, &nothing, "", "m"),
      "`load` has no Rust name in dom-gen/keys.toml",
    );
    refused(
      super::key_names(
        &table(&[("gone", "Gone")]),
        &nothing,
        &none,
        &nothing,
        "",
        "m",
      ),
      "`gone` is in dom-gen/keys.toml, but no generated map of `m` declares it",
    );
    refused(
      super::key_names(
        &table(&[("click", "Click"), ("dblclick", "Click")]),
        &strings(&["click", "dblclick"]),
        &hand(),
        &nothing,
        "",
        "m",
      ),
      "`dblclick` is `Click`, but the hand key `Click` is `click`",
    );
    refused(
      super::key_names(
        &table(&[("load", "Load")]),
        &strings(&["load"]),
        &hand(),
        &nothing,
        "",
        "m",
      ),
      "the hand key `Click` is not the ledger's name for its event",
    );
    refused(
      super::key_names(
        &table(&[("formdata", "FormData")]),
        &strings(&["formdata"]),
        &none,
        &strings(&["FormData", "FormDataKey"]),
        "",
        "m",
      ),
      "`formdata` would be `FormDataKey`, which is already a name",
    );
    refused(
      super::key_names(
        &table(&[("copy", "Copy"), ("copykey", "CopyKey")]),
        &strings(&["copy", "copykey"]),
        &none,
        &strings(&["Copy"]),
        "",
        "m",
      ),
      "`copy` and `copykey` would both be `CopyKey`",
    );
  }
}
