//! A regular-expression literal is one the library owns (`RegexLiteral::every_outside`, `every_whitespace_run`,
//! `whitespace_run`): a pattern or flags the program computes cannot be one, so the white-space operations are no
//! general regular-expression door (G16).
//!
//! Revision History
//! - 2026-12-10T13:33:14Z @AI(typewright-v1 G16-G17 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.

fn main() {
  let body: &'static str = std::string::String::from("(a+)+$").leak();
  let _ = typewright::domain::ts_module::regex_literal::RegexLiteral { body, flags: "g" };
}
