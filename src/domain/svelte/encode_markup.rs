//! `encode_markup`: caller text as inert HTML text or as the inside of a double-quoted attribute value.
//!
//! ONE encoder for both contexts. It is the typed HTML sink's text escaper (`TrustedHtml::text`: `&`, `<`,
//! `>`, `"` and `'`), reused and not copied, plus the two characters Svelte reads as the start and end of
//! an expression: `{` and `}` become `&#123;` and `&#125;`. The result can never form a tag, close a
//! quoted attribute or open a Svelte expression, whatever the text holds.
//!
//! Revision History
//! - 2026-11-17T16:00:00Z @AI(typewright-v1 TW-11 L12): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Appends `text` to `out`, encoded for HTML text and for a double-quoted attribute value alike.
///
/// ```
/// let mut out = std::string::String::new();
/// typewright::domain::svelte::encode_markup::encode_markup_into(&mut out, "</script> {x} \"q\"");
/// std::assert_eq!(out, "&lt;/script&gt; &#123;x&#125; &quot;q&quot;");
/// ```
pub fn encode_markup_into(out: &mut std::string::String, text: &str) {
  let escaped = crate::domain::ts_module::html_sink::TrustedHtml::text(text);
  for ch in escaped.as_str().chars() {
    match ch {
      '{' => out.push_str("&#123;"),
      '}' => out.push_str("&#125;"),
      other => out.push(other),
    }
  }
}

#[cfg(test)]
mod tests {
  fn encoded(text: &str) -> std::string::String {
    let mut out = std::string::String::new();
    super::encode_markup_into(&mut out, text);
    out
  }

  #[test]
  fn the_seven_characters_are_encoded_and_nothing_else() {
    // Test: each of `& < > " ' { }` prints as its entity; other text, non-ASCII included, is unchanged.
    // Justification: these are every character that can end text, end a quoted value or start a Svelte
    // expression; an encoder that touched more would corrupt honest text.
    std::assert_eq!(encoded("&<>\"'{}"), "&amp;&lt;&gt;&quot;&#39;&#123;&#125;");
    std::assert_eq!(encoded("caf\u{e9} = 1"), "caf\u{e9} = 1");
  }

  #[test]
  fn hostile_text_leaves_no_markup_character_behind() {
    // Test: a script close tag, a quote that would end an attribute, an expression and a raw-HTML tag
    // spelled as text leave no `<`, `>`, `"`, `{` or `}` in the output.
    // Justification: security's cells: such a label is inert in text and in an attribute, and text can
    // never spell `{@html ...}`.
    let out = encoded("</script><img src=x onerror=alert(1)>\" onclick=\"x {@html y}");
    std::assert!(!out.contains(['<', '>', '"', '{', '}', '\'']), "{out}");
  }
}
