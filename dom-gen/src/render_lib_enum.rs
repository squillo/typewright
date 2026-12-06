//! `render_lib_enum`: the Rust text of one generated table, laid out as `rustfmt` lays it out.
//!
//! The enum, its `ALL` in table order, `text`, and the facts a table carries: `in_worker` (the class and type
//! tables) and `is_node` (the class table). Each fact is an
//! exhaustive `match self` (as the core's hand-written `DomInterface::is_node` is), so the file reads like the hand
//! code beside it. An arm is written on one line when it fits in rustfmt's 100 columns and split as rustfmt
//! splits it otherwise, so the checked-in file is already formatted.
//!
//! Revision History
//! - 2026-11-21T01:08:15Z @AI(typewright-v1 TW-7 step (b), on the owner's rulings "Refuse every lib name" and "Two tables"): NEW.
//! - 2026-11-29T19:27:07Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): carry the checked DOM collection facts through render lib enum.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// rustfmt's default line width, which the crate's `.rustfmt.toml` keeps.
const WIDTH: usize = 100;

/// One `pattern => answer,` arm over `variants`, indented for a `match self` inside an `impl`.
fn arm(name: &str, variants: &[&str], answer: &str, text: &mut std::string::String) {
  let alternatives: std::vec::Vec<std::string::String> = variants
    .iter()
    .map(|variant| std::format!("{name}::{variant}"))
    .collect();
  let line = std::format!("      {} => {answer},", alternatives.join(" | "));
  if line.len() <= WIDTH {
    text.push_str(&line);
    text.push('\n');
    return;
  }
  for (index, alternative) in alternatives.iter().enumerate() {
    text.push_str(if index == 0 { "      " } else { "      | " });
    text.push_str(alternative);
    if index + 1 == alternatives.len() {
      text.push_str(&std::format!(" => {answer},"));
    }
    text.push('\n');
  }
}

/// A `const fn` answering `fact` for each entry, as two exhaustive arms (an empty side has no arm).
fn flag(
  name: &str,
  doc: &str,
  function: &str,
  entries: &[crate::lib_entry::LibEntry],
  fact: fn(&crate::lib_entry::LibEntry) -> bool,
  text: &mut std::string::String,
) {
  text.push_str(&std::format!(
    "\n  /// {doc}\n  pub const fn {function}(self) -> bool {{\n    match self {{\n"
  ));
  for answer in [true, false] {
    let variants: std::vec::Vec<&str> = entries
      .iter()
      .filter(|entry| fact(entry) == answer)
      .map(|entry| entry.variant.as_str())
      .collect();
    if !variants.is_empty() {
      arm(name, &variants, if answer { "true" } else { "false" }, text);
    }
  }
  text.push_str("    }\n  }\n");
}

/// The file text of the table `name`: `module_doc` (its `//!` lines and the enum's `///` line), then the enum and its
/// const fns, with `in_worker` when `with_in_worker` and `is_node` when `with_is_node`.
pub fn render_lib_enum(
  name: &str,
  module_doc: &str,
  entries: &[crate::lib_entry::LibEntry],
  with_in_worker: bool,
  with_is_node: bool,
  with_is_element: bool,
) -> std::string::String {
  let mut text = std::string::String::from(module_doc);
  text.push_str(&std::format!(
    "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]\npub enum {name} {{\n"
  ));
  for entry in entries {
    text.push_str(&std::format!(
      "  /// `{}`.\n  {},\n",
      entry.text,
      entry.variant
    ));
  }
  text.push_str(&std::format!(
    "}}\n\nimpl {name} {{\n  /// Every variant, in the order of the ledger `dom-gen/lib-names.txt`.\n  pub const ALL: [{name}; {}] = [\n",
    entries.len()
  ));
  for entry in entries {
    text.push_str(&std::format!("    {name}::{},\n", entry.variant));
  }
  text.push_str(
    "  ];\n\n  /// The TypeScript spelling.\n  pub const fn text(self) -> &'static str {\n    match self {\n",
  );
  for entry in entries {
    let line = std::format!("      {name}::{} => \"{}\",", entry.variant, entry.text);
    if line.len() <= WIDTH {
      text.push_str(&line);
      text.push('\n');
    } else {
      text.push_str(&std::format!(
        "      {name}::{} => {{\n        \"{}\"\n      }}\n",
        entry.variant,
        entry.text
      ));
    }
  }
  text.push_str("    }\n  }\n");
  if with_in_worker {
    flag(
      name,
      "Whether lib.webworker.d.ts has it too (the module documentation says what that means for this table).",
      "in_worker",
      entries,
      |entry| entry.in_worker,
      &mut text,
    );
  }
  if with_is_node {
    flag(
      name,
      "Whether it is `Node` or extends `Node`, the one kind of type a `NodeListOf<T>` may hold.",
      "is_node",
      entries,
      |entry| entry.is_node,
      &mut text,
    );
  }
  if with_is_element {
    flag(
      name,
      "Whether it is `Element` or extends `Element`.",
      "is_element",
      entries,
      |entry| entry.is_element,
      &mut text,
    );
  }
  text.push_str("}\n");
  text
}

#[cfg(test)]
mod tests {
  fn entry(
    variant: &str,
    text: &str,
    in_worker: bool,
    is_node: bool,
  ) -> crate::lib_entry::LibEntry {
    crate::lib_entry::LibEntry {
      variant: std::string::String::from(variant),
      text: std::string::String::from(text),
      in_worker,
      is_node,
      is_element: false,
    }
  }

  #[test]
  fn a_table_renders_its_enum_all_text_and_facts() {
    // Test: two entries, A (in the worker, a node) and Bb (neither), render the doc, the derive, both variants, `ALL`
    // of 2, `text`, and `in_worker` and `is_node` as a `true` arm and a `false` arm each; without `is_node`, or
    // without both facts, those fns are absent and `text` closes the impl; a fact that holds for every entry has no
    // `false` arm.
    // Justification: the core compiles this text as written, so each part must be present, in order, with every
    // variant answered exactly once.
    let entries = [entry("A", "A", true, true), entry("Bb", "BB", false, false)];
    std::assert_eq!(
      super::render_lib_enum("T", "//! Doc.\n\n/// T.\n", &entries, true, true, false),
      "//! Doc.\n\n/// T.\n#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]\npub enum T {\n  /// `A`.\n  A,\n  /// `BB`.\n  Bb,\n}\n\nimpl T {\n  /// Every variant, in the order of the ledger `dom-gen/lib-names.txt`.\n  pub const ALL: [T; 2] = [\n    T::A,\n    T::Bb,\n  ];\n\n  /// The TypeScript spelling.\n  pub const fn text(self) -> &'static str {\n    match self {\n      T::A => \"A\",\n      T::Bb => \"BB\",\n    }\n  }\n\n  /// Whether lib.webworker.d.ts has it too (the module documentation says what that means for this table).\n  pub const fn in_worker(self) -> bool {\n    match self {\n      T::A => true,\n      T::Bb => false,\n    }\n  }\n\n  /// Whether it is `Node` or extends `Node`, the one kind of type a `NodeListOf<T>` may hold.\n  pub const fn is_node(self) -> bool {\n    match self {\n      T::A => true,\n      T::Bb => false,\n    }\n  }\n}\n"
    );
    let without = super::render_lib_enum("T", "", &entries, true, false, false);
    std::assert!(!without.contains("is_node"), "{without}");
    std::assert!(without.contains("in_worker"), "{without}");
    let bare = super::render_lib_enum("T", "", &entries, false, false, false);
    std::assert!(
      !bare.contains("in_worker") && !bare.contains("is_node"),
      "{bare}"
    );
    std::assert!(
      bare.ends_with("      T::Bb => \"BB\",\n    }\n  }\n}\n"),
      "{bare}"
    );
    let all_in =
      super::render_lib_enum("T", "", &[entry("A", "A", true, false)], true, false, false);
    std::assert!(all_in.contains("      T::A => true,\n    }"), "{all_in}");
    std::assert!(!all_in.contains("=> false"), "{all_in}");
  }

  #[test]
  fn an_arm_too_wide_for_one_line_is_split_as_rustfmt_splits_it() {
    // Test: a spelling whose `text` arm passes 100 columns is written as a block; an or-pattern that passes 100
    // columns puts each alternative on its own line, the later ones led by `| `; one that fits stays on one line.
    // Justification: the core's `cargo fmt --check` covers the generated files, so a line rustfmt would rewrite fails
    // verify; the split must be rustfmt's own.
    let long = "L".repeat(60);
    let text = super::render_lib_enum(
      "T",
      "",
      &[entry(&long, &long, false, false)],
      true,
      false,
      false,
    );
    std::assert!(
      text.contains(&std::format!(
        "      T::{long} => {{\n        \"{long}\"\n      }}\n"
      )),
      "{text}"
    );
    let names: std::vec::Vec<std::string::String> = (0..12)
      .map(|index| std::format!("Name{index:02}"))
      .collect();
    let many: std::vec::Vec<crate::lib_entry::LibEntry> = names
      .iter()
      .map(|name| entry(name, name, true, false))
      .collect();
    let text = super::render_lib_enum("T", "", &many, true, false, false);
    std::assert!(
      text.contains("      T::Name00\n      | T::Name01\n"),
      "{text}"
    );
    std::assert!(text.contains("      | T::Name11 => true,\n"), "{text}");
    let few = super::render_lib_enum("T", "", &many[..2], true, false, false);
    std::assert!(
      few.contains("      T::Name00 | T::Name01 => true,\n"),
      "{few}"
    );
  }

  #[test]
  fn an_arm_of_exactly_one_hundred_columns_stays_on_one_line_and_one_more_splits() {
    // Test: a `text` arm of exactly 100 columns is one line and one of 101 is a block; an or-pattern arm of exactly
    // 100 columns is one line and one of 101 is split.
    // Justification: rustfmt's limit is 100 columns inclusive; an arm one column either side of it is where a wrong
    // comparison or width would make the checked-in file one `cargo fmt --check` rewrites.
    let fits = "V".repeat(42);
    let text = super::render_lib_enum(
      "T",
      "",
      &[entry(&fits, &fits, false, false)],
      false,
      false,
      false,
    );
    let line = std::format!("      T::{fits} => \"{fits}\",\n");
    std::assert_eq!(line.len(), 101);
    std::assert!(text.contains(&line), "{text}");
    let over = std::format!("{fits}W");
    let text = super::render_lib_enum(
      "T",
      "",
      &[entry(&fits, &over, false, false)],
      false,
      false,
      false,
    );
    std::assert!(
      text.contains(&std::format!("      T::{fits} => {{\n")),
      "{text}"
    );
    let left = "A".repeat(38);
    let right = "B".repeat(38);
    let pair = super::render_lib_enum(
      "T",
      "",
      &[
        entry(&left, &left, true, false),
        entry(&right, &right, true, false),
      ],
      true,
      false,
      false,
    );
    let one = std::format!("      T::{left} | T::{right} => true,\n");
    std::assert_eq!(one.len(), 101);
    std::assert!(pair.contains(&one), "{pair}");
    let wider = std::format!("{right}C");
    let split = super::render_lib_enum(
      "T",
      "",
      &[
        entry(&left, &left, true, false),
        entry(&wider, &wider, true, false),
      ],
      true,
      false,
      false,
    );
    std::assert!(
      split.contains(&std::format!(
        "      T::{left}\n      | T::{wider} => true,\n"
      )),
      "{split}"
    );
  }
}
