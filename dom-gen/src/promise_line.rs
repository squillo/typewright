//! `promise_line`: the Promise revision line of a generated file whose members take or give a promise.
//!
//! A generated file is altered by the Promise mechanism exactly when its items name `Promise`, so the line is derived
//! from the items rather than kept by hand, as `function_line` is.
//!
//! Revision History
//! - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) Promise spelling and `then`): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The revision line for a generated file holding `items`: the Promise line when they name `Promise`, else nothing.
pub fn promise_line(items: &str) -> &'static str {
  if items.contains("crate::rust::promise::Promise<") {
    "//! - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) Promise spelling and `then`): its members take or give promises (`Promise<T>`), generated.\n"
  } else {
    ""
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn only_items_that_name_a_promise_get_the_line() {
    // Test: items reading a `Promise<TsVoid>` or taking a `Promise<Animation>` get the Promise line; items naming no
    // promise, items naming `Promise` only as the lib name in a doc line, and the empty items of a marker without
    // members, get nothing.
    // Justification: a file whose text the Promise mechanism did not change must keep its revision history, or every
    // generated file would claim an edit it never had; a doc naming `Promise<boolean>` in lib.dom.d.ts's spelling is
    // not a promise the file's code takes or gives.
    for items in [
      "fn finished(&self) -> Ex<'s, crate::rust::promise::Promise<crate::rust::ts_void::TsVoid>>;",
      "A0: Assignable<crate::rust::promise::Promise<crate::rust::dom::animation::Animation>>",
    ] {
      std::assert!(
        super::promise_line(items)
          .ends_with("its members take or give promises (`Promise<T>`), generated.\n"),
        "{items}"
      );
    }
    std::assert_eq!(super::promise_line("fn x(&self) -> S;"), "");
    std::assert_eq!(
      super::promise_line("/// `self.ready` (lib.dom.d.ts line 3, `Promise<boolean>`).\n"),
      ""
    );
    std::assert_eq!(super::promise_line(""), "");
  }
}
