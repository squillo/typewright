//! `render_literal_enum`: the Rust enum of a literal type, which is also its marker.
//!
//! One variant per literal, in the file's order, each documented by its exact text. The enum is `Ty` (its `spelling`
//! is its lib name, and saying it `widens`: a literal in an unannotated object or array literal is inferred as `string`, so
//! the `const` that holds one is annotated, on the owner's ruling "Annotate the const"), `NonNull`, `Extends<TsString>` (a literal passes where a string is wanted) and `LiteralEnum`, whose
//! `text` gives each variant's literal (the owner's ruling "Enum is the marker").
//!
//! Revision History
//! - 2026-11-23T14:07:39Z @AI(typewright-v1 TW-7 (c) literal enums, on the owner's rulings "Enum is the marker" and "N prefix, Empty"): NEW.
//! - 2026-11-28T20:38:53Z @AI(typewright-v1 iteration landing I4, on the owner's ruling "Replace with a match"): the caller can append generated trait items after the literal texts.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): a literal type's `Ty` gives `spelling` (`Ok(Spelling::plain(..))`) in place of `ts_type`; the doc and the test say so.

/// The items of the literal type `lib`, whose Rust name is `rust`, with its `literals` in order.
pub fn render_literal_enum(
  lib: &str,
  rust: &str,
  literals: &[std::string::String],
  items: &str,
) -> std::string::String {
  let variants: std::string::String = literals
    .iter()
    .map(|text| {
      std::format!(
        "  /// `{text:?}`.\n  {},\n",
        crate::literal_variant::literal_variant(text)
      )
    })
    .collect();
  let arms: std::string::String = literals
    .iter()
    .map(|text| {
      std::format!(
        "      {rust}::{} => {text:?},\n",
        crate::literal_variant::literal_variant(text)
      )
    })
    .collect();
  std::format!(
    "\n/// The DOM's `{lib}`: one of its string literals.\n#[derive(Debug, Clone, Copy, PartialEq, Eq)]\npub enum {rust} {{\n{variants}}}\n\nimpl crate::rust::seal::Seal for {rust} {{}}\n\nimpl crate::rust::ty::Ty for {rust} {{\n  fn spelling()\n  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {{\n    std::result::Result::Ok(crate::rust::spelling::Spelling::plain(\n      crate::domain::ts_module::types::TsType::Lib(\n        crate::domain::ts_module::lib_type::LibType::{rust},\n      ),\n    ))\n  }}\n\n  fn widens() -> bool {{\n    true\n  }}\n}}\n\nimpl crate::rust::non_null::NonNull for {rust} {{}}\n\nimpl crate::rust::extends::Extends<crate::rust::ts_string::TsString> for {rust} {{}}\n\nimpl crate::rust::literal_enum::LiteralEnum for {rust} {{\n  fn text(self) -> &'static str {{\n    match self {{\n{arms}    }}\n  }}\n{items}}}\n"
  )
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_literal_is_a_documented_variant_and_the_text_of_its_arm() {
    // Test: `GPUTextureDimension` with "1d" and "2d" renders the enum `GpuTextureDimension` of `N1d` and `N2d`, each
    // documented by its text, the marker impls spelled by `LibType::GpuTextureDimension` and saying it widens,
    // `Extends<TsString>`, and a
    // `text` whose arms give "1d" and "2d"; a text with a quote is escaped in both places.
    // Justification: the variant, its doc and its arm must agree on one literal, or a script would print a value the
    // type does not have; and the text is a Rust string literal, so it must be escaped as one.
    std::assert_eq!(
      super::render_literal_enum(
        "GPUTextureDimension",
        "GpuTextureDimension",
        &[
          std::string::String::from("1d"),
          std::string::String::from("2d")
        ],
        ""
      ),
      "\n/// The DOM's `GPUTextureDimension`: one of its string literals.\n#[derive(Debug, Clone, Copy, PartialEq, Eq)]\npub enum GpuTextureDimension {\n  /// `\"1d\"`.\n  N1d,\n  /// `\"2d\"`.\n  N2d,\n}\n\nimpl crate::rust::seal::Seal for GpuTextureDimension {}\n\nimpl crate::rust::ty::Ty for GpuTextureDimension {\n  fn spelling()\n  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {\n    std::result::Result::Ok(crate::rust::spelling::Spelling::plain(\n      crate::domain::ts_module::types::TsType::Lib(\n        crate::domain::ts_module::lib_type::LibType::GpuTextureDimension,\n      ),\n    ))\n  }\n\n  fn widens() -> bool {\n    true\n  }\n}\n\nimpl crate::rust::non_null::NonNull for GpuTextureDimension {}\n\nimpl crate::rust::extends::Extends<crate::rust::ts_string::TsString> for GpuTextureDimension {}\n\nimpl crate::rust::literal_enum::LiteralEnum for GpuTextureDimension {\n  fn text(self) -> &'static str {\n    match self {\n      GpuTextureDimension::N1d => \"1d\",\n      GpuTextureDimension::N2d => \"2d\",\n    }\n  }\n}\n"
    );
    let quoted = super::render_literal_enum("Q", "Q", &[std::string::String::from("a\"b")], "");
    std::assert!(quoted.contains("  /// `\"a\\\"b\"`.\n  AB,\n"));
    std::assert!(quoted.contains("      Q::AB => \"a\\\"b\",\n"));
  }

  #[test]
  fn extra_trait_items_follow_the_text_method_inside_the_impl() {
    // Test: the last item is the variant table, immediately before the closing brace.
    // Justification: a table outside the trait impl cannot satisfy LiteralEnum.
    let items = "\n  const ALL: &'static [Self] = &[Self::On];\n";
    let rendered = super::render_literal_enum("Mode", "Mode", &["on".into()], items);
    std::assert!(rendered.ends_with(&std::format!("    }}\n  }}\n{items}}}\n")));
  }
}
