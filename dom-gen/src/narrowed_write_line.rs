//! `narrowed_write_line`: the revision line of a generated file that offers a narrowed write.
//!
//! `HTMLElement.hidden` is written as a `boolean` (`narrowed_write`, the owner's ruling "Generated, with duration
//! (Recommended)"). lib.dom declares one writable `hidden`, on `HTMLElement` (`Document`'s is read-only), so the line
//! is derived from the text, as `single_constructor_line` is, and no other file's history changes.
//!
//! Revision History
//! - 2026-12-30T16:02:33Z @AI(typewright-v1 0.2.0 Phase D step (b), .hidden, on the owner's ruling "Generated, with duration (Recommended)"): NEW.

/// The narrowed write's revision line when `text` offers `set_hidden`, and nothing otherwise.
pub fn narrowed_write_line(text: &str) -> &'static str {
  if text.contains("fn set_hidden<") {
    "//! - 2026-12-30T16:02:33Z @AI(typewright-v1 0.2.0 Phase D step (b), .hidden, on the owner's ruling \"Generated, with duration (Recommended)\"): `set_hidden`, its `hidden` written as lib's `boolean` arm only, generated.\n"
  } else {
    ""
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn only_a_file_that_offers_set_hidden_earns_the_line() {
    // Test: a file declaring `fn set_hidden<` earns the line; one declaring only the read `fn hidden(`, one declaring
    // another setter, and an empty text do not.
    // Justification: a file the narrowed write did not change must keep its revision history, and `Document`'s
    // read-only `hidden` is no write.
    std::assert!(
      super::narrowed_write_line("pub trait HtmlElementMembers<'s> {\n  fn set_hidden<\n")
        .contains("set_hidden")
    );
    for text in [
      "pub trait DocumentMembers<'s> {\n  fn hidden(\n",
      "pub trait HtmlElementMembers<'s> {\n  fn set_inert<\n",
      "",
    ] {
      std::assert_eq!(super::narrowed_write_line(text), "", "{text}");
    }
  }
}
