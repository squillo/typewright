//! `trailing_line`: the revision line of a generated file whose members take optional or rest arguments.
//!
//! A generated file is altered by the optional and rest arguments mechanism exactly when one of its members ends in
//! `call_trailing`, or is a call whose doc names trailing parameters it does not take yet (a method this mechanism
//! offers without them, whose body is a plain `call_method`), so the line is derived from the items rather than kept
//! by hand, as `function_line` is.
//!
//! Revision History
//! - 2026-11-25T03:53:57Z @AI(typewright-v1 TW-7 (c) optional and rest arguments, on the owner's rulings "Given or None" and "Stop at first unmapped"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The revision line for a generated file holding `items`: the optional and rest arguments line when a member calls
/// `call_trailing` or its doc names a parameter it does not take yet, else nothing.
pub fn trailing_line(items: &str) -> &'static str {
  if items.contains("self.call_trailing(") || items.contains("; it does not take `") {
    "//! - 2026-11-25T03:53:57Z @AI(typewright-v1 TW-7 (c) optional and rest arguments, on the owner's rulings \"Given or None\", \"Stop at first unmapped\" and \"Exact rest slice\"): its members take optional and rest arguments, generated.\n"
  } else {
    ""
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn only_items_that_call_with_trailing_arguments_or_leave_them_out_get_the_line() {
    // Test: items whose body calls `call_trailing` get the line, and so do items whose doc names a parameter the call
    // does not take yet, though their body is `call_method`; items that call only `call_method` with no such doc,
    // and the empty items of a marker without members, get nothing.
    // Justification: a file whose text this mechanism did not change must keep its revision history, or every
    // generated file would claim an edit it never had; and a method this mechanism offers without its trailing
    // parameters is new text too, so its file must say so.
    let line = "its members take optional and rest arguments, generated.\n";
    std::assert!(
      super::trailing_line(
        "fn to_data_url(&self, type_: O0) -> R {\nself.call_trailing(\"toDataURL\", std::vec::Vec::new(), &[], [p])\n}"
      )
      .ends_with(line)
    );
    std::assert!(
      super::trailing_line(
        "/// `self.scrollIntoView()` (lib.dom.d.ts line 3); it does not take `arg?` yet.\nfn scroll_into_view(&self) -> R {\nself.call_method(\"scrollIntoView\", std::vec::Vec::new(), &[])\n}"
      )
      .ends_with(line)
    );
    std::assert_eq!(
      super::trailing_line("self.call_method(\"stop\", std::vec::Vec::new(), &[])"),
      ""
    );
    std::assert_eq!(super::trailing_line(""), "");
  }
}
