//! `TrustedHtml` and `HtmlSinkWrite`: the typed HTML sink (plan D10).
//!
//! The four DOM APIs that parse a string as HTML (`innerHTML`, `outerHTML`, `insertAdjacentHTML`,
//! `document.write`, the closed set `domain::vectors::host::html_sink_api::HtmlSinkApi`) can be written
//! through this node and no other way: `MemberName` refuses the three property and method names, so neither
//! a write nor a read of them can be built from the untyped nodes, and the printer refuses the recognisable
//! `document.write` shape. What a sink may be given is a [`TrustedHtml`], which has exactly two doors:
//!
//! - [`TrustedHtml::constant`]: markup known at emit time. It is REFUSED when it holds a `<script` start
//!   ANYWHERE, because inside foreign content (an `svg` or `math` element, or a fragment parsed as the children
//!   of one) a script element runs and entities decode, so the encoder's escapes do not hold there. The check
//!   reads the markup alone and does not know the receiver, which is exactly why it refuses every script start:
//!   `svgElement.innerHTML = '<script>'` parses the fragment in a foreign context although the markup holds no
//!   `<svg`, so a rule that waited for a foreign-content tag in the markup (the first form of this check) let it
//!   through. It is an OVER-approximation: a script start tag needs the literal `<script` (tag-open, then an
//!   ASCII-alpha name; NUL becomes U+FFFD and is never dropped), so requiring it can refuse markup that is in
//!   fact inert (a script written for an HTML receiver, which an `innerHTML` write never runs) and can never
//!   accept markup that is not. LIMITS, stated plainly: only the script ELEMENT is covered; other ways markup
//!   runs code (`on...=` attributes, `javascript:` URLs) are a separate rule. When a sink node knows its
//!   receiver's type (the typed DOM layer, TW-7) this refusal can relax for an HTML receiver; until then it is
//!   receiver-independent on purpose.
//! - [`TrustedHtml::text`]: a text-only builder. It escapes `&`, `<`, `>`, `"` and `'`, so the result can
//!   never form a tag, a comment or an attribute, whatever the text holds.
//!
//! A sink write is its own statement (`Stmt::HtmlSink`), not an assignment or a call: it prints the ordinary
//! JavaScript, so the printed tree is unchanged for every reader, but the model keeps the fact that it IS a
//! sink. That is also why it survives the functional model as an effect with no rework. `LegacyHtmlSink`
//! (byte-identical transliteration of existing code) is NOT here: its users are the P8 rewrite of the
//! dynamic writes, which carry its census row.
//!
//! Revision History
//! - 2026-10-15T02:40:00Z @AI(PRD-875 W0-A): NEW placeholder, no items. Owner: M1B.
//! - 2026-10-24T19:30:00Z @AI(PRD-875-EXT P1): FILLED. `TrustedHtml::{constant, text}` and `HtmlSinkWrite`.
//! - 2026-10-25T01:10:00Z @AI(PRD-875-EXT P1): Scott's ruling D1 (SQUILLO_BOOK ch15 §527:118): `constant` refuses a
//!   `<script` start ANYWHERE, not only after `<svg` or `<math`, because the check cannot see the receiver
//!   (`svgElement.innerHTML = '<script>'`). The two-state scan became one `windows(7)` search
//!   (`script_start`), and `PrintError::ForeignContentScript { foreign, script }` (added in this slice, never
//!   pushed) became `ScriptInTrustedHtml { script }`. Pinned tests edited with Scott's per-edit permission:
//!   the two script constants of the "kept verbatim" test moved to the refused test, and the variant's
//!   assertions changed shape (their `script` offsets keep their values).
//! - 2026-11-18T19:42:00Z @AI(PRD-875-EXT TW-11, Trusted Types, on Scott's rulings "Always" and "Reserve the name"): `as_printed_expr` (crate-private), the write with its markup passed through the Trusted Types wrapper; it and `as_untyped_expr` share one builder.
//! - 2026-11-20T16:21:14Z @AI(PRD-875-EXT TW-10 E8 stage 2, on Scott's ruling "Generic now, Page in core"): `as_printed_expr` gives way to `wrapped_markup`, the wrapper's call at any vocabulary, which the generic printer hands `Vocabulary::sink_expr`; `with_markup` is crate-visible, as `Page`'s answer to it. The printed bytes are unchanged.

/// Markup a sink may be given: an emit-time constant with no `<script` start, or escaped text.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TrustedHtml {
  /// The markup, exactly as it will reach the sink.
  markup: std::string::String,
}

impl TrustedHtml {
  /// Markup known at emit time, refused if it holds a `<script` start anywhere.
  ///
  /// ```
  /// let fine = typewright::domain::ts_module::html_sink::TrustedHtml::constant("<b>x</b>")?;
  /// std::assert_eq!(fine.as_str(), "<b>x</b>");
  /// let refused = typewright::domain::ts_module::html_sink::TrustedHtml::constant("<svg><script>");
  /// std::assert!(refused.is_err());
  /// let bare = typewright::domain::ts_module::html_sink::TrustedHtml::constant("<script>");
  /// std::assert!(bare.is_err());
  /// # std::result::Result::Ok::<(), typewright::error::print_error::PrintError>(())
  /// ```
  pub fn constant(
    markup: &str,
  ) -> std::result::Result<TrustedHtml, crate::error::print_error::PrintError> {
    if let std::option::Option::Some(script) = script_start(markup) {
      return std::result::Result::Err(
        crate::error::print_error::PrintError::ScriptInTrustedHtml { script },
      );
    }
    std::result::Result::Ok(TrustedHtml {
      markup: std::string::String::from(markup),
    })
  }

  /// Text with `&`, `<`, `>`, `"` and `'` escaped, so it can never form markup.
  ///
  /// ```
  /// let escaped = typewright::domain::ts_module::html_sink::TrustedHtml::text("a<b>&\"c\"");
  /// std::assert_eq!(escaped.as_str(), "a&lt;b&gt;&amp;&quot;c&quot;");
  /// ```
  pub fn text(text: &str) -> TrustedHtml {
    let mut markup = std::string::String::with_capacity(text.len());
    for character in text.chars() {
      match character {
        '&' => markup.push_str("&amp;"),
        '<' => markup.push_str("&lt;"),
        '>' => markup.push_str("&gt;"),
        '"' => markup.push_str("&quot;"),
        '\'' => markup.push_str("&#39;"),
        other => markup.push(other),
      }
    }
    TrustedHtml { markup }
  }

  /// The markup, exactly as it reaches the sink.
  pub fn as_str(&self) -> &str {
    &self.markup
  }
}

/// The offset of the first `<script` start (a `<`, then the six letters of `script` in any ASCII case), if any.
fn script_start(markup: &str) -> std::option::Option<usize> {
  markup
    .as_bytes()
    .windows(7)
    .position(|window| window[0] == b'<' && window[1..].eq_ignore_ascii_case(b"script"))
}

/// One write through an HTML-parsing DOM API, the only way the model expresses one.
#[derive(Debug, Clone, PartialEq)]
pub enum HtmlSinkWrite {
  /// `target.innerHTML = html;`
  InnerHtml {
    /// The element written to.
    target: crate::domain::ts_module::expr::Expr,
    /// The markup.
    html: TrustedHtml,
  },
  /// `target.outerHTML = html;`
  OuterHtml {
    /// The element replaced.
    target: crate::domain::ts_module::expr::Expr,
    /// The markup.
    html: TrustedHtml,
  },
  /// `target.insertAdjacentHTML(position, html);`
  InsertAdjacentHtml {
    /// The element the position is relative to.
    target: crate::domain::ts_module::expr::Expr,
    /// Where the markup goes.
    position: crate::domain::vectors::host::adjacent_position::AdjacentPosition,
    /// The markup.
    html: TrustedHtml,
  },
  /// `document.write(html);`
  DocumentWrite {
    /// The markup.
    html: TrustedHtml,
  },
}

impl HtmlSinkWrite {
  /// Which DOM API this write goes through.
  pub fn api(&self) -> crate::domain::vectors::host::html_sink_api::HtmlSinkApi {
    match self {
      HtmlSinkWrite::InnerHtml { .. } => {
        crate::domain::vectors::host::html_sink_api::HtmlSinkApi::InnerHtml
      }
      HtmlSinkWrite::OuterHtml { .. } => {
        crate::domain::vectors::host::html_sink_api::HtmlSinkApi::OuterHtml
      }
      HtmlSinkWrite::InsertAdjacentHtml { .. } => {
        crate::domain::vectors::host::html_sink_api::HtmlSinkApi::InsertAdjacentHtml
      }
      HtmlSinkWrite::DocumentWrite { .. } => {
        crate::domain::vectors::host::html_sink_api::HtmlSinkApi::DocumentWrite
      }
    }
  }

  /// The ordinary expression this write is, with its markup as a plain string: an assignment for `innerHTML`
  /// and `outerHTML`, a method call for `insertAdjacentHTML` and `document.write`. Its member names bypass the
  /// `MemberName` refusal, which is the one place a sink name is allowed. The printer prints this with the
  /// markup handed through the Trusted Types wrapper instead (`wrapped_markup`, through `Vocabulary::sink_expr`).
  pub fn as_untyped_expr(&self) -> crate::domain::ts_module::expr::Expr {
    self.with_markup(|html| crate::domain::ts_module::expr::Expr::string(html.as_str()))
  }

  /// The write as an expression, its markup spelled by `markup`: `Page`'s answer to `Vocabulary::sink_expr`.
  pub(crate) fn with_markup(
    &self,
    markup: impl Fn(&TrustedHtml) -> crate::domain::ts_module::expr::Expr,
  ) -> crate::domain::ts_module::expr::Expr {
    match self {
      HtmlSinkWrite::InnerHtml { target, html } | HtmlSinkWrite::OuterHtml { target, html } => {
        let property =
          crate::domain::ts_module::member_name::MemberName::sink(self.api().js_name());
        crate::domain::ts_module::expr::Expr::assign(
          crate::domain::ts_module::reference::Reference::member(target.clone(), property),
          markup(html),
        )
      }
      HtmlSinkWrite::InsertAdjacentHtml {
        target,
        position,
        html,
      } => crate::domain::ts_module::expr::Expr::method_call(
        target.clone(),
        crate::domain::ts_module::member_name::MemberName::sink(self.api().js_name()),
        std::vec![
          crate::domain::ts_module::expr::Expr::string(position.js_name()),
          markup(html),
        ],
      ),
      HtmlSinkWrite::DocumentWrite { html } => crate::domain::ts_module::expr::Expr::call(
        crate::domain::ts_module::expr::Expr::member(
          crate::domain::ts_module::expr::Expr::ident(
            crate::domain::js_literal::js_ident::JsIdent::document(),
          ),
          crate::domain::ts_module::member_name::MemberName::sink("write"),
        ),
        std::vec![markup(html)],
      ),
    }
  }

  /// The markup this write hands to the sink.
  pub fn html(&self) -> &TrustedHtml {
    match self {
      HtmlSinkWrite::InnerHtml { html, .. }
      | HtmlSinkWrite::OuterHtml { html, .. }
      | HtmlSinkWrite::InsertAdjacentHtml { html, .. }
      | HtmlSinkWrite::DocumentWrite { html } => html,
    }
  }
}

/// What the printer hands a sink write for its markup: the markup passed through the script's Trusted Types
/// wrapper, `typewright$html('<b>x</b>')`, so the sink receives trusted HTML wherever the browser enforces it
/// (Scott's ruling "Always"). Built from the variants, so it is at any vocabulary. Crate-private: the expression
/// holds the wrapper's reserved name (`trusted_html_wrapper`), and no public function may return a value that does.
pub(crate) fn wrapped_markup<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  html: &TrustedHtml,
) -> crate::domain::ts_module::expr::Expr<V> {
  let markup = std::string::String::from(html.as_str());
  crate::domain::ts_module::expr::Expr::Call {
    callee: std::boxed::Box::new(crate::domain::ts_module::expr::Expr::Reference(
      crate::domain::ts_module::reference::Reference::Name(
        crate::domain::js_literal::js_ident::JsIdent::trusted_html_wrapper().into(),
      ),
    )),
    args: std::vec![crate::domain::ts_module::argument::Argument::Value(
      crate::domain::ts_module::expr::Expr::Literal(
        crate::domain::ts_module::literal::Literal::String(markup),
      ),
    )],
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_constant_without_a_script_start_is_kept_verbatim() {
    // Test: plain markup, markup with an svg that holds no script, a stray `<` and the near misses of a script
    // start (an end tag alone, a truncated name, the bare word, a NUL inside the name) are all accepted, byte
    // for byte.
    // Justification: the refusal is for a `<script` START only; refusing any svg, or any mention of the word,
    // would turn a rule about one hazard into a ban on whole constructs the site uses. A NUL in a tag name
    // becomes U+FFFD in the parser and is never dropped, so `<scr\0ipt>` is not a script start.
    for markup in [
      "",
      "<b>x</b>",
      "<svg viewBox=\"0 0 1 1\"><circle r=\"1\"/></svg>",
      "<svg",
      "a < b",
      "</script>",
      "<scrip",
      "script",
      "<b>script</b>",
      "<scr\0ipt>",
    ] {
      let kept = super::TrustedHtml::constant(markup);
      std::assert_eq!(
        kept.as_ref().map(super::TrustedHtml::as_str),
        std::result::Result::Ok(markup),
        "{markup:?}"
      );
    }
  }

  #[test]
  fn a_script_start_is_refused_wherever_it_is_with_its_offset() {
    // Test: `<script` is refused in any ASCII case and anywhere in the markup, with the offset of the FIRST
    // one: bare, after an svg or math start, with the foreign tag in another case, and when a second script
    // follows. The two constants a script-after-foreign rule used to keep (a script with no foreign content
    // around it) are among them.
    // Justification: the check cannot see the receiver, and `svgElement.innerHTML = '<script>'` parses its
    // fragment in a foreign context although the markup holds no `<svg`, where the script runs and the
    // encoder's escapes do not hold; so every script start is refused, and the offset is how a caller finds
    // the script to move.
    let refused = [
      ("<svg><script>", 5),
      ("<SVG><SCRIPT>", 5),
      ("<math><mi><script", 10),
      ("<MaTh ><sCrIpT", 7),
      ("ab<svg a=1><g><script src=x>", 14),
      ("<svg><script><svg><script>", 5),
      ("<script>a</script><p>b</p>", 0),
      ("<script></script><svg></svg>", 0),
      ("<script>", 0),
      ("<SCRIPT", 0),
      ("a<ScRiPt src=x>", 1),
    ];
    for (markup, script) in refused {
      std::assert_eq!(
        super::TrustedHtml::constant(markup),
        std::result::Result::Err(crate::error::print_error::PrintError::ScriptInTrustedHtml {
          script
        }),
        "{markup:?}"
      );
    }
  }

  #[test]
  fn the_check_is_an_over_approximation_that_reads_neither_closing_tags_nor_whole_names() {
    // Test: `<svg></svg><script>` is refused although the script is outside the svg, and a tag whose name
    // only STARTS with script (`<scripts>`, `<script-x`) counts as a script start.
    // Justification: this documents the deliberate direction of the error. The check never reads closing
    // tags or names to the end, so it can refuse safe markup and cannot accept unsafe markup; making it
    // exact would need a full HTML tokenizer in a crate that has no dependency for one (the independent
    // html5ever check lives in the oracle).
    for markup in [
      "<svg></svg><script>",
      "<svgx><script>",
      "<mathml><script",
      "<scripts>",
      "<script-x",
    ] {
      std::assert!(super::TrustedHtml::constant(markup).is_err(), "{markup:?}");
    }
  }

  #[test]
  fn text_escapes_the_five_characters_and_nothing_else() {
    // Test: each of `& < > " '` becomes its entity, in one pass (an `&` produced by an escape is not
    // escaped again), and other characters, including non-ASCII, pass through.
    // Justification: this is what makes the result unable to form markup; escaping in two passes would
    // turn `<` into `&amp;lt;`, and escaping more would corrupt ordinary text.
    std::assert_eq!(
      super::TrustedHtml::text("a<b>&\"c\"'d'").as_str(),
      "a&lt;b&gt;&amp;&quot;c&quot;&#39;d&#39;"
    );
    std::assert_eq!(
      super::TrustedHtml::text("caf\u{e9} \u{1F600} 100%").as_str(),
      "caf\u{e9} \u{1F600} 100%"
    );
    std::assert_eq!(super::TrustedHtml::text("").as_str(), "");
  }

  #[test]
  fn escaped_text_holds_no_markup_character_and_decodes_back() {
    // Test: for every ASCII character alone and for a mixed string, the escaped text holds none of
    // `< > " '`, and undoing the five entities (the ampersand last) returns the original.
    // Justification: "can never form markup" and "loses nothing" are the two properties a text builder
    // must keep for every input, not for the examples above.
    let mut samples: std::vec::Vec<std::string::String> = (0u8..128)
      .map(|byte| std::string::String::from(byte as char))
      .collect();
    samples.push(std::string::String::from(
      "<svg><script>alert(1)</script></svg>",
    ));
    samples.push(std::string::String::from(
      "&lt;already&gt; &amp; \"quoted\" 'x'",
    ));
    for sample in samples {
      let escaped = super::TrustedHtml::text(&sample);
      std::assert!(
        !escaped.as_str().contains(['<', '>', '"', '\'']),
        "{sample:?} -> {escaped:?}"
      );
      let decoded = escaped
        .as_str()
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&");
      std::assert_eq!(decoded, sample);
    }
  }

  #[test]
  fn text_that_looks_like_a_foreign_script_is_inert_and_still_a_valid_constant() {
    // Test: the text `<svg><script>` escapes to markup that contains no `<`, and that markup is itself
    // accepted by `constant`.
    // Justification: the two doors must agree: what the text builder produces is always something the
    // constant door would take, so a caller can switch between them without a new refusal.
    let escaped = super::TrustedHtml::text("<svg><script>");
    std::assert!(!escaped.as_str().contains('<'));
    std::assert!(super::TrustedHtml::constant(escaped.as_str()).is_ok());
  }

  fn target() -> crate::domain::ts_module::expr::Expr {
    crate::domain::ts_module::expr::Expr::string("t")
  }

  #[test]
  fn each_write_reports_its_api_and_its_markup() {
    // Test: the four variants answer the matching `HtmlSinkApi`, and `html()` returns the markup each holds.
    // Justification: the oracle, the digest and the host all select behaviour by `api()`; a variant that
    // answered another's API would be printed or recorded as the wrong sink.
    let html = super::TrustedHtml::text("x");
    let writes = [
      (
        super::HtmlSinkWrite::InnerHtml {
          target: target(),
          html: html.clone(),
        },
        crate::domain::vectors::host::html_sink_api::HtmlSinkApi::InnerHtml,
      ),
      (
        super::HtmlSinkWrite::OuterHtml {
          target: target(),
          html: html.clone(),
        },
        crate::domain::vectors::host::html_sink_api::HtmlSinkApi::OuterHtml,
      ),
      (
        super::HtmlSinkWrite::InsertAdjacentHtml {
          target: target(),
          position: crate::domain::vectors::host::adjacent_position::AdjacentPosition::AfterEnd,
          html: html.clone(),
        },
        crate::domain::vectors::host::html_sink_api::HtmlSinkApi::InsertAdjacentHtml,
      ),
      (
        super::HtmlSinkWrite::DocumentWrite { html: html.clone() },
        crate::domain::vectors::host::html_sink_api::HtmlSinkApi::DocumentWrite,
      ),
    ];
    for (write, api) in writes {
      std::assert_eq!(write.api(), api);
      std::assert_eq!(write.html(), &html);
    }
  }
}
