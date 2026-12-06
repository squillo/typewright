//! `ComponentTag`: a child component written in markup, `<Name />`.
//!
//! Svelte reads a capitalised tag as a component, so the name is a JavaScript name (`JsIdent`) whose first
//! character is an ASCII capital letter; the binding it names is the instance script's, typically a default import
//! of a sibling `.svelte` file. It takes no props and no children in this slice, and prints self-closed. What the
//! component renders is not known here, so the element rules (`placement_refusal`) cannot read through it.
//!
//! Revision History
//! - 2026-11-20T02:45:46Z @AI(typewright-v1, Svelte component tags for a consumer's Layout-by-route): NEW, with its test.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `<Name />`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ComponentTag {
  /// The component's name, capitalised.
  name: crate::domain::js_literal::js_ident::JsIdent,
}

impl ComponentTag {
  /// A component tag, or `InvalidComponentName` when `name` does not begin with an ASCII capital letter.
  ///
  /// ```
  /// let header = typewright::domain::js_literal::js_ident::JsIdent::new("Header")?;
  /// std::assert!(typewright::domain::svelte::component_tag::ComponentTag::new(header).is_ok());
  /// let lower = typewright::domain::js_literal::js_ident::JsIdent::new("header")?;
  /// std::assert!(typewright::domain::svelte::component_tag::ComponentTag::new(lower).is_err());
  /// # std::result::Result::<(), std::boxed::Box<dyn std::error::Error>>::Ok(())
  /// ```
  pub fn new(
    name: crate::domain::js_literal::js_ident::JsIdent,
  ) -> std::result::Result<ComponentTag, crate::domain::svelte::svelte_error::SvelteError> {
    if !name
      .as_str()
      .starts_with(|first: char| first.is_ascii_uppercase())
    {
      return std::result::Result::Err(
        crate::domain::svelte::svelte_error::SvelteError::InvalidComponentName {
          name: std::string::String::from(name.as_str()),
        },
      );
    }
    std::result::Result::Ok(ComponentTag { name })
  }

  /// The component's name.
  pub fn name(&self) -> &crate::domain::js_literal::js_ident::JsIdent {
    &self.name
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_component_name_begins_with_an_ascii_capital_and_any_other_is_refused_by_name() {
    // Test: `Header`, `Fill_HOME_HEADER` and `A` build and keep their name; `header`, `_Header` and `$Header` are
    // each `InvalidComponentName` naming the candidate.
    // Justification: Svelte reads a tag as a component only when its name is capitalised (or dotted, not built
    // here); a lowercase or `_`/`$`-led name would print as an element, or be refused, and not render the component.
    for name in ["Header", "Fill_HOME_HEADER", "A"] {
      let tag = super::ComponentTag::new(
        crate::domain::js_literal::js_ident::JsIdent::new(name).expect("a name"),
      );
      std::assert_eq!(
        tag.map(|built| std::string::String::from(built.name().as_str())),
        std::result::Result::Ok(std::string::String::from(name))
      );
    }
    for name in ["header", "_Header", "$Header"] {
      std::assert_eq!(
        super::ComponentTag::new(
          crate::domain::js_literal::js_ident::JsIdent::new(name).expect("a name")
        ),
        std::result::Result::Err(
          crate::domain::svelte::svelte_error::SvelteError::InvalidComponentName {
            name: std::string::String::from(name),
          }
        )
      );
    }
  }
}
