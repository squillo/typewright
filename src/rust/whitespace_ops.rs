//! White space on a typed string: `collapse_whitespace`, `strip_whitespace` and `split_whitespace`, three named
//! operations, each printing one fixed regular-expression literal the library owns.
//!
//! No general regular-expression door is offered, and the author never writes a pattern: each operation prints `\s+`
//! (`RegexLiteral::every_whitespace_run` or `RegexLiteral::whitespace_run`), and a replacement is a literal of this
//! file with no `$` in it, so it is never read as a pattern. `\s` is ECMAScript's WhiteSpace and LineTerminator, the
//! set `trim` removes: tab, vertical tab, form feed, space, U+00A0, U+FEFF, every other Unicode space separator
//! (U+3000 among them), line feed, carriage return, U+2028 and U+2029, and not U+200B, a zero-width space.
//!
//! `split_whitespace` prints `self.trim().split(/\s+/)`, not `self.split(/\s+/)`. JavaScript's split keeps an empty
//! first part when the text begins with white space and an empty last part when it ends with it (`' a b '` gives
//! `['', 'a', 'b', '']`), and text read from a page usually does both. Trimmed first, the parts are exactly the words,
//! with one exception, pinned: text that is empty after trimming (`''`, or white space only) gives `['']`, one empty
//! part, never `[]`.
//!
//! Revision History
//! - 2026-12-10T13:33:14Z @AI(typewright-v1 G16-G17 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

impl<'s> crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString> {
  /// `self.replace(/\s+/g, ' ')`: every run of white space replaced by one space. A run at either end becomes one
  /// space too (`trim` first to drop them). The value reads what `self` reads.
  pub fn collapse_whitespace(&self) -> crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString> {
    self.replace_whitespace(" ")
  }

  /// `self.replace(/\s+/g, '')`: the string with every white space removed. The value reads what `self` reads.
  pub fn strip_whitespace(&self) -> crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString> {
    self.replace_whitespace("")
  }

  /// `self.trim().split(/\s+/)`: the words of `self`, the runs of anything but white space, in order. Text that is
  /// empty after trimming gives `['']`, one empty part (the module doc says why the receiver is trimmed). The value
  /// reads what `self` reads.
  pub fn split_whitespace(
    &self,
  ) -> crate::rust::ex::Ex<'s, crate::rust::ts_array::TsArray<crate::rust::ts_string::TsString>> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::method_call(
        self.trim().expr().clone(),
        crate::domain::ts_module::member_name::MemberName::fixed("split"),
        std::vec![crate::domain::ts_module::expr::Expr::Regex(
          crate::domain::ts_module::regex_literal::RegexLiteral::whitespace_run(),
        )],
      ),
      self.refs().to_vec(),
    )
  }

  /// `self.replace(/\s+/g, replacement)`, the replacement one of this file's literals.
  fn replace_whitespace(
    &self,
    replacement: &'static str,
  ) -> crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::method_call(
        self.expr().clone(),
        crate::domain::ts_module::member_name::MemberName::fixed("replace"),
        std::vec![
          crate::domain::ts_module::expr::Expr::Regex(
            crate::domain::ts_module::regex_literal::RegexLiteral::every_whitespace_run(),
          ),
          crate::domain::ts_module::expr::Expr::string(replacement),
        ],
      ),
      self.refs().to_vec(),
    )
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_whitespace_operation_prints_its_fixed_pattern_and_groups_a_joined_receiver()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: on the constant `text`, `collapse_whitespace` prints `text.replace(/\s+/g, ' ')`, `strip_whitespace`
    // `text.replace(/\s+/g, '')` and `split_whitespace` `text.trim().split(/\s+/)`; on a joined receiver each groups it,
    // `(' ' + text).replace(…)` and `(' ' + text).trim().split(/\s+/)`; the TypeScript is the same bytes, and the audit
    // projection types the two replacements `string` and the words `string[]`.
    // Justification: the pattern, its flag and the replacement are the whole operation: `/\s/g` would keep a run as
    // several spaces, a missing `g` would replace the first run only, a `g` on the separator is noise the owner did not
    // ask for, and an untrimmed split gives empty first and last parts; a member access binds tighter than `+`, so the
    // grouping is what keeps the joined text whole.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let text = b.constant("text", &b.string(" a \t b "))?;
        b.constant("collapsed", &text.collapse_whitespace())?;
        b.constant("stripped", &text.strip_whitespace())?;
        b.constant("words", &text.split_whitespace())?;
        let joined = b.string(" ").concat(&text);
        b.constant("joined_collapsed", &joined.collapse_whitespace())?;
        b.constant("joined_words", &joined.split_whitespace())?;
        std::result::Result::Ok(())
      },
    )?;
    let artifact = crate::domain::compile_native::compile_native(module.module());
    std::assert_eq!(
      artifact.js(),
      "(function () {\n  const text = ' a \\t b ';\n  const collapsed = text.replace(/\\s+/g, ' ');\n  const stripped = text.replace(/\\s+/g, '');\n  const words = text.trim().split(/\\s+/);\n  const joined_collapsed = (' ' + text).replace(/\\s+/g, ' ');\n  const joined_words = (' ' + text).trim().split(/\\s+/);\n})();\n"
    );
    std::assert_eq!(artifact.ts(), artifact.js());
    std::assert_eq!(
      artifact.audit_ts(),
      "(function () {\n  const text: string = ' a \\t b ';\n  const collapsed: string = text.replace(/\\s+/g, ' ');\n  const stripped: string = text.replace(/\\s+/g, '');\n  const words: string[] = text.trim().split(/\\s+/);\n  const joined_collapsed: string = (' ' + text).replace(/\\s+/g, ' ');\n  const joined_words: string[] = (' ' + text).trim().split(/\\s+/);\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn each_whitespace_operation_keeps_the_reads_of_its_receiver() {
    // Test: a collapse, a strip and a split of white space, each built in an `if` body from that body's `inner`, kept
    // and declared after the body closed, are each `OutOfScope` naming `inner`.
    // Justification: each value prints its receiver, so it carries the receiver's reads to every statement it reaches;
    // a value that dropped them would let a statement outside the body print a name it cannot see.
    for case in 0..3 {
      let built = crate::rust::script::Script::iife(
        crate::domain::artifact::script_kind::ScriptKind::Classic,
        crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
        |b| {
          let mut text = std::option::Option::None;
          let mut words = std::option::Option::None;
          b.if_(&b.boolean(true), |inner| {
            let read = inner.constant("inner", &inner.string("x"))?;
            match case {
              0 => text = std::option::Option::Some(read.collapse_whitespace()),
              1 => text = std::option::Option::Some(read.strip_whitespace()),
              _ => words = std::option::Option::Some(read.split_whitespace()),
            }
            std::result::Result::Ok(())
          })?;
          if let std::option::Option::Some(text) = text {
            b.constant("text", &text)?;
          }
          if let std::option::Option::Some(words) = words {
            b.constant("words", &words)?;
          }
          std::result::Result::Ok(())
        },
      );
      std::assert_eq!(
        built.err(),
        std::option::Option::Some(crate::error::build_error::BuildError::OutOfScope {
          ident: std::string::String::from("inner"),
        }),
        "case {case}"
      );
    }
  }
}
