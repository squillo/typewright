//! `Attribute`: one attribute of an element. Every variant's parts are validated types, so an attribute
//! that would print something unchecked cannot be built.
//!
//! Revision History
//! - 2026-11-17T16:00:00Z @AI(typewright-v1 TW-11 L12): NEW.
//! - 2026-11-20T03:37:20Z @AI(typewright-v1 TW-10 E8, the vocabulary parameter, on the owner's ruling "Generic now, Page in core"): `Attribute` gains the vocabulary parameter `V` (default `Page`); the model types it carries are at `V`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One attribute.
#[derive(Debug, Clone, PartialEq)]
pub enum Attribute<
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  /// `name="value"`: caller text, printed through the markup encoder inside double quotes.
  Text {
    /// The attribute's name.
    name: crate::domain::svelte::attribute_name::AttributeName,
    /// The value, as the caller wrote it (unencoded).
    value: std::string::String,
  },
  /// `name={value}`: a model expression, printed by the one expression printer.
  Dynamic {
    /// The attribute's name.
    name: crate::domain::svelte::attribute_name::AttributeName,
    /// The expression.
    value: crate::domain::ts_module::expr::Expr<V>,
  },
  /// `href="..."` and the other URL-bearing attributes: only a checked `UrlValue`.
  Url {
    /// Which URL-bearing attribute.
    name: crate::domain::svelte::url_attribute::UrlAttribute,
    /// The checked URL.
    value: crate::domain::svelte::url_value::UrlValue,
  },
  /// `on<event>={handler}`: a reference to a function, never source text.
  On {
    /// The event.
    event: crate::domain::svelte::event_name::EventName,
    /// The function the event calls: a name in scope or a member of one.
    handler: crate::domain::ts_module::reference::Reference<V>,
  },
}

impl Attribute {
  /// The attribute's name as it is printed (`class`, `href`, `onclick`).
  pub fn printed_name(&self) -> std::string::String {
    match self {
      Attribute::Text { name, .. } | Attribute::Dynamic { name, .. } => {
        std::string::String::from(name.as_str())
      }
      Attribute::Url { name, .. } => std::string::String::from(name.as_str()),
      Attribute::On { event, .. } => ["on", event.as_str()].concat(),
    }
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_variant_reports_the_name_it_prints() {
    // Test: a text attribute, a URL attribute and a handler report `class`, `href` and `onclick`.
    // Justification: an element refuses a repeated attribute by this name, so a handler and a text
    // attribute can never both claim one.
    let built = (
      crate::domain::svelte::attribute_name::AttributeName::new("class"),
      crate::domain::svelte::url_value::UrlValue::new("/a"),
      crate::domain::svelte::event_name::EventName::new("click"),
      crate::domain::js_literal::js_ident::JsIdent::new("save"),
    );
    match built {
      (
        std::result::Result::Ok(name),
        std::result::Result::Ok(value),
        std::result::Result::Ok(event),
        std::result::Result::Ok(handler),
      ) => {
        let text = super::Attribute::Text {
          name,
          value: std::string::String::from("x"),
        };
        let url = super::Attribute::Url {
          name: crate::domain::svelte::url_attribute::UrlAttribute::Href,
          value,
        };
        let on = super::Attribute::On {
          event,
          handler: crate::domain::ts_module::reference::Reference::name(handler),
        };
        std::assert_eq!(text.printed_name(), "class");
        std::assert_eq!(url.printed_name(), "href");
        std::assert_eq!(on.printed_name(), "onclick");
      }
      other => std::panic!("fixture: {other:?}"),
    }
  }
}
