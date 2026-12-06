//! `read_dom_interface_fn`: one fn of `impl DomInterface` into the tables.
//!
//! `text`, `is_node`, `has_class`, `in_worker` and `is_element` are read; any other fn is refused, so a fact added to
//! `DomInterface` cannot go unchecked: the check must learn it first.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-11-25T23:24:18Z @AI(typewright-v1 TW-7 step (e), on the owner's rulings "Admit in_worker names" and "Re-pin both"): `in_worker` is read, as `has_class` is; the test's example of an unknown fn is `in_shared_worker`, re-pinned by "Re-pin both", and a test, appended last, reads `in_worker`.
//! - 2026-11-29T19:27:07Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): carry the checked DOM collection facts through read dom interface fn.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

fn text(literal: &syn::Lit) -> std::option::Option<std::string::String> {
  match literal {
    syn::Lit::Str(text) => std::option::Option::Some(text.value()),
    _ => std::option::Option::None,
  }
}

fn flag(literal: &syn::Lit) -> std::option::Option<bool> {
  match literal {
    syn::Lit::Bool(flag) => std::option::Option::Some(flag.value),
    _ => std::option::Option::None,
  }
}

/// Adds what `function` (in `file`) answers to `tables`.
pub fn read_dom_interface_fn(
  function: &syn::ImplItemFn,
  file: &str,
  tables: &mut crate::dom_interface_tables::DomInterfaceTables,
) -> std::result::Result<(), crate::dom_gen_error::DomGenError> {
  let name = function.sig.ident.to_string();
  let refused = |reason: &str| crate::dom_gen_error::DomGenError::HandSource {
    file: std::string::String::from(file),
    reason: std::format!("`DomInterface::{name}` {reason}"),
  };
  let unread = || refused("is not a `match self` of variants to literals");
  match name.as_str() {
    "text" => tables
      .text
      .extend(crate::read_match_arms::read_match_arms(function, text).ok_or_else(unread)?),
    "is_node" => tables
      .is_node
      .extend(crate::read_match_arms::read_match_arms(function, flag).ok_or_else(unread)?),
    "has_class" => tables
      .has_class
      .get_or_insert_default()
      .extend(crate::read_match_arms::read_match_arms(function, flag).ok_or_else(unread)?),
    "in_worker" => tables
      .in_worker
      .get_or_insert_default()
      .extend(crate::read_match_arms::read_match_arms(function, flag).ok_or_else(unread)?),
    "is_element" => tables
      .is_element
      .get_or_insert_default()
      .extend(crate::read_match_arms::read_match_arms(function, flag).ok_or_else(unread)?),
    _ => return std::result::Result::Err(refused("is a fn the agreement check does not know")),
  }
  std::result::Result::Ok(())
}

#[cfg(test)]
mod tests {
  fn read(
    sources: &[&str],
  ) -> std::result::Result<crate::dom_interface_tables::DomInterfaceTables, std::string::String> {
    let mut tables = crate::dom_interface_tables::DomInterfaceTables::default();
    for source in sources {
      match syn::parse_str::<syn::ImplItemFn>(source) {
        std::result::Result::Ok(function) => {
          super::read_dom_interface_fn(&function, "d.rs", &mut tables)
            .map_err(|error| error.to_string())?
        }
        std::result::Result::Err(error) => std::panic!("{source}: {error}"),
      }
    }
    std::result::Result::Ok(tables)
  }

  #[test]
  fn text_is_node_and_has_class_fill_their_tables_and_nothing_else_is_read() {
    // Test: `text`, `is_node` and `has_class` fill their tables (`has_class` only when present); a `text` of bools,
    // an `is_node` or `has_class` of strings, and an unknown fn (`in_shared_worker`) are refused by name.
    // Justification: the DomInterface facts are checked from these tables; a fact read into the wrong table, or a
    // new fact skipped, would leave a core table unchecked against the file.
    let text = "const fn text(self) -> &'static str { match self { D::A => \"a\" } }";
    let is_node = "const fn is_node(self) -> bool { match self { D::A => true } }";
    let has_class = "const fn has_class(self) -> bool { match self { D::A => false } }";
    match read(&[text, is_node]) {
      std::result::Result::Ok(tables) => {
        std::assert_eq!(
          tables.text.get("A").map(std::string::String::as_str),
          std::option::Option::Some("a")
        );
        std::assert_eq!(tables.is_node.get("A"), std::option::Option::Some(&true));
        std::assert_eq!(tables.has_class, std::option::Option::None);
      }
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
    match read(&[has_class]) {
      std::result::Result::Ok(tables) => std::assert_eq!(
        tables.has_class.and_then(|table| table.get("A").copied()),
        std::option::Option::Some(false)
      ),
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
    let unread = "is not a `match self` of variants to literals";
    for (source, reason) in [
      (
        "const fn text(self) -> bool { match self { D::A => true } }",
        std::format!("`DomInterface::text` {unread}"),
      ),
      (
        "const fn is_node(self) -> bool { match self { D::A => \"a\" } }",
        std::format!("`DomInterface::is_node` {unread}"),
      ),
      (
        "const fn has_class(self) -> bool { match self { D::A => \"a\" } }",
        std::format!("`DomInterface::has_class` {unread}"),
      ),
      (
        "const fn in_shared_worker(self) -> bool { match self { D::A => true } }",
        std::string::String::from(
          "`DomInterface::in_shared_worker` is a fn the agreement check does not know",
        ),
      ),
    ] {
      std::assert_eq!(
        read(&[source]).map(|_| ()),
        std::result::Result::Err(std::format!("d.rs: {reason}")),
        "{source}"
      );
    }
  }

  #[test]
  fn in_worker_fills_its_table_only_when_present_and_must_be_flags() {
    // Test: `in_worker` fills its own table (absent until the fn is read), and an `in_worker` of strings is refused
    // by name.
    // Justification: the owner's ruling "Admit in_worker names" has the audit read `DomInterface::in_worker`, so its
    // hand answers must reach the check against lib.webworker.d.ts; one read into another table would go unchecked.
    match read(&["const fn in_worker(self) -> bool { match self { D::A => true, D::B => false } }"])
    {
      std::result::Result::Ok(tables) => {
        let table = tables.in_worker.unwrap_or_default();
        std::assert_eq!(
          (table.get("A"), table.get("B")),
          (
            std::option::Option::Some(&true),
            std::option::Option::Some(&false)
          )
        );
        std::assert_eq!(tables.has_class, std::option::Option::None);
      }
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
    std::assert_eq!(
      read(&["const fn in_worker(self) -> bool { match self { D::A => \"a\" } }"]).map(|_| ()),
      std::result::Result::Err(std::string::String::from(
        "d.rs: `DomInterface::in_worker` is not a `match self` of variants to literals"
      ))
    );
    match read(&["const fn text(self) -> &'static str { match self { D::A => \"a\" } }"]) {
      std::result::Result::Ok(tables) => {
        std::assert_eq!(tables.in_worker, std::option::Option::None)
      }
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }
}
