//! Test: splitting a string on a number, or asking whether it starts with one, does not compile.
//! Justification: JavaScript would turn the number into its text first (`'a1b'.split(1)` is `['a', 'b']`), and
//! `startsWith` would throw on a regular expression; `split` and `starts_with` on a string take a string only, so the
//! conversion is never silent (G16).
//!
//! Revision History
//! - 2026-12-10T13:33:14Z @AI(typewright-v1 G16-G17 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let text = b.string("a1b");
      let one = b.number(1.0);
      let _ = text.split(&one);
      let _ = text.starts_with(&one);
      std::result::Result::Ok(())
    },
  );
}
