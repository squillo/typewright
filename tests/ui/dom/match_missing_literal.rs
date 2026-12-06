//! A match over a DOM literal union must handle every variant.
//!
//! Revision History
//! - 2026-11-28T20:40:00Z @AI(typewright-v1 iteration landing I4, on the owner's ruling "Replace with a match"): NEW.

fn main() {
  // Test: the arm builder handles Closed and omits Open.
  // Justification: rustc must diagnose the missing variant at the author's match.
  type Mode = typewright::rust::dom::core::shadow_root_mode::ShadowRootMode;
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |block| block.match_literal(&block.literal(Mode::Closed), |arm, mode| match mode {
      Mode::Closed => arm.bail(),
    }),
  );
}
