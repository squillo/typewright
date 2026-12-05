//! A character class is one of `CharClass`'s consts: a string the program computes cannot be one.
//!
//! Revision History
//! - 2026-12-05T21:49:13Z @AI(PRD-875-EXT 19-char-class, on Scott's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.

fn main() {
  let body: &'static str = std::string::String::from("[^a-z]").leak();
  let _ = typewright::domain::ts_module::char_class::CharClass { outside: body };
}
