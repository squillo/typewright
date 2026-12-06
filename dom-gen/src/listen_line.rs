//! `listen_line`: the revision line of a generated file that holds a `ListenTarget` impl.
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The EventIn/listen revision line when `text` implements `ListenTarget`, and nothing otherwise.
pub fn listen_line(text: &str) -> &'static str {
  if text.contains("impl crate::rust::listen_target::ListenTarget for ") {
    "//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings \"Two new traits\", \"Block::listen + ListenTarget\", \"capture: bool now\", \"Checked ledger\" and \"Skip them\"): its `ListenTarget` impl, naming the event map its `addEventListener` is keyed by, generated.\n"
  } else {
    ""
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_text_with_a_listen_target_impl_gets_the_line_and_another_does_not() {
    // Test: a text implementing `ListenTarget` gets the line; one that only names the trait, and an empty one, get
    // nothing.
    // Justification: a file's history must say when it changed and why, and only the files that changed.
    std::assert!(
      super::listen_line("impl crate::rust::listen_target::ListenTarget for m::T {\n").ends_with(
        "its `ListenTarget` impl, naming the event map its `addEventListener` is keyed by, generated.\n"
      )
    );
    std::assert_eq!(
      super::listen_line("T: crate::rust::listen_target::ListenTarget"),
      ""
    );
    std::assert_eq!(super::listen_line(""), "");
  }
}
