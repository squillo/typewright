//! `is_deprecated`: whether the JSDoc block directly above a declaration carries `@deprecated`.
//!
//! The model keeps no comments, so this reads the file's text: the block is the `/** ... */` that ends on the line
//! just above the declaration's first line. A declaration with no block directly above it is not deprecated, even
//! if an earlier one is; a setter that follows its deprecated getter is judged with the getter by the caller.
//!
//! Revision History
//! - 2026-11-21T14:33:06Z @AI(typewright-v1 TW-7 (c)-2, on the owner's rulings "Traits + prelude", "Exclude them too" and "Generated pub use file"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Whether the declaration starting on the 1-based line `line` of the file `lines` has `@deprecated` in the JSDoc
/// block that ends directly above it.
pub fn is_deprecated(lines: &[&str], line: u32) -> bool {
  let std::option::Option::Some(end) = usize::try_from(line)
    .ok()
    .and_then(|line| line.checked_sub(2))
  else {
    return false;
  };
  if !lines
    .get(end)
    .is_some_and(|text| text.trim_end().ends_with("*/"))
  {
    return false;
  }
  lines[..=end]
    .iter()
    .rev()
    .scan(false, |opened, text| {
      if *opened {
        return std::option::Option::None;
      }
      *opened = text.trim_start().starts_with("/**");
      std::option::Option::Some(text.contains("@deprecated"))
    })
    .any(|deprecated| deprecated)
}

#[cfg(test)]
mod tests {
  #[test]
  fn only_the_block_directly_above_is_read() {
    // Test: of seven declarations, the two under a one-line and a many-line block carrying `@deprecated` are
    // deprecated; those under a block without it, under no block, a blank line below a deprecated block, or an
    // undeprecated block below a deprecated one are not; nor is line 0 or a line past the end.
    // Justification: a member is excluded on this answer, so reading the wrong block either drops a live member
    // or generates a deprecated one.
    let text = "a: string;\n/** @deprecated */\nb: string;\n/**\n * @deprecated\n *\n * [MDN]\n */\nc: string;\n/** Fine. */\nd: string;\ne: string;\n/** @deprecated */\n\nf: string;\n/** @deprecated */\n/** Fine. */\ng: string;\n";
    let lines: std::vec::Vec<&str> = text.lines().collect();
    let declarations = [1, 3, 9, 11, 12, 15, 18];
    let deprecated: std::vec::Vec<u32> = declarations
      .into_iter()
      .filter(|line| super::is_deprecated(&lines, *line))
      .collect();
    std::assert_eq!(deprecated, [3, 9]);
    std::assert!(!super::is_deprecated(&lines, 0) && !super::is_deprecated(&lines, 30));
  }
}
