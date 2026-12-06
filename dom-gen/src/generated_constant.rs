//! `GeneratedConstant`: one constant a generated marker holds, as an associated const (TW-7 (c) constants).
//!
//! The const is a `DomConstant<Self>` named in SCREAMING case, made from the file's own spelling, which is what a read
//! prints. Its doc quotes the declaration and names its line.
//!
//! Revision History
//! - 2026-11-24T16:05:04Z @AI(typewright-v1 TW-7 (c) constants, on the owner's rulings "Read by name" and "Upper-case it"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A constant: its Rust name, its name and value as the file writes them, and the 1-based line that declares it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratedConstant {
  /// The const's name: the file's, upper-cased (`FLOAT_MAT2X3`).
  pub rust: std::string::String,
  /// Its name in the file (`FLOAT_MAT2x3`), which a read prints.
  pub dom: std::string::String,
  /// Its value as the file writes it (`0x8B65`, `-1`).
  pub value: std::string::String,
  /// Where it is declared.
  pub line: u32,
}

impl GeneratedConstant {
  /// Its item in the marker's inherent impl: the doc line, then the const.
  pub fn item(&self) -> std::string::String {
    let GeneratedConstant {
      rust,
      dom,
      value,
      line,
    } = self;
    std::format!(
      "  /// `readonly {dom}: {value}` (lib.dom.d.ts line {line}).\n  pub const {rust}: crate::rust::dom_constant::DomConstant<Self> = crate::rust::dom_constant::DomConstant::new(\"{dom}\");\n"
    )
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_item_quotes_the_file_and_names_the_const_in_upper_case() {
    // Test: `FLOAT_MAT2x3`, `0x8B65`, line 39432, renders the doc line quoting `readonly FLOAT_MAT2x3: 0x8B65` and its
    // line, and the const `FLOAT_MAT2X3` made by `DomConstant::new("FLOAT_MAT2x3")`.
    // Justification: these strings are the generated Rust; the const must be upper-case to pass rustc's
    // `non_upper_case_globals` with no `allow`, and the name it carries is what the script prints, so it must be the
    // file's, or `gl.FLOAT_MAT2X3` would read `undefined`.
    let constant = super::GeneratedConstant {
      rust: std::string::String::from("FLOAT_MAT2X3"),
      dom: std::string::String::from("FLOAT_MAT2x3"),
      value: std::string::String::from("0x8B65"),
      line: 39432,
    };
    std::assert_eq!(
      constant.item(),
      "  /// `readonly FLOAT_MAT2x3: 0x8B65` (lib.dom.d.ts line 39432).\n  pub const FLOAT_MAT2X3: crate::rust::dom_constant::DomConstant<Self> = crate::rust::dom_constant::DomConstant::new(\"FLOAT_MAT2x3\");\n"
    );
  }
}
