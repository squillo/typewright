//! `RenderTag`: `{@render snippet(args)}`, a snippet rendered in place.
//!
//! Svelte requires the expression of a render tag to be a call or an optional call (`render_tag_invalid_expression`)
//! with no spread argument (`render_tag_invalid_spread_argument`), so `new` refuses anything else. The call is printed
//! by the one expression printer, in the JavaScript projection, as a markup expression is. A render tag inserts the
//! snippet's markup, which typewright built elsewhere; it never inserts a string as HTML.
//!
//! Revision History
//! - 2026-11-20T02:45:46Z @AI(typewright-v1, Svelte render tags for a consumer's Layout-by-route): NEW, with its test.
//! - 2026-11-20T03:37:20Z @AI(typewright-v1 TW-10 E8, the vocabulary parameter, on the owner's ruling "Generic now, Page in core"): `RenderTag` gains the vocabulary parameter `V` (default `Page`); the model types it carries are at `V`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `{@render call}`.
#[derive(Debug, Clone, PartialEq)]
pub struct RenderTag<
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  /// The call rendered.
  call: crate::domain::ts_module::expr::Expr<V>,
}

impl RenderTag {
  /// A render tag, or the Svelte rule `call` breaks.
  ///
  /// ```
  /// let children = typewright::domain::ts_module::expr::Expr::ident(
  ///   typewright::domain::js_literal::js_ident::JsIdent::new("children")?,
  /// );
  /// let call = typewright::domain::ts_module::expr::Expr::call(children.clone(), std::vec![]);
  /// std::assert!(typewright::domain::svelte::render_tag::RenderTag::new(call).is_ok());
  /// std::assert!(typewright::domain::svelte::render_tag::RenderTag::new(children).is_err());
  /// # std::result::Result::<(), std::boxed::Box<dyn std::error::Error>>::Ok(())
  /// ```
  pub fn new(
    call: crate::domain::ts_module::expr::Expr,
  ) -> std::result::Result<RenderTag, crate::domain::svelte::svelte_error::SvelteError> {
    let args = match &call {
      crate::domain::ts_module::expr::Expr::Call { args, .. }
      | crate::domain::ts_module::expr::Expr::OptionalCall { args, .. } => args,
      _ => {
        return std::result::Result::Err(
          crate::domain::svelte::svelte_error::SvelteError::RenderOfNonCall,
        );
      }
    };
    if args
      .iter()
      .any(|arg| std::matches!(arg, crate::domain::ts_module::argument::Argument::Spread(_)))
    {
      return std::result::Result::Err(
        crate::domain::svelte::svelte_error::SvelteError::SpreadInRender,
      );
    }
    std::result::Result::Ok(RenderTag { call })
  }

  /// The call rendered.
  pub fn call(&self) -> &crate::domain::ts_module::expr::Expr {
    &self.call
  }
}

#[cfg(test)]
mod tests {
  fn children() -> crate::domain::ts_module::expr::Expr {
    crate::domain::ts_module::expr::Expr::ident(
      crate::domain::js_literal::js_ident::JsIdent::new("children").expect("a name"),
    )
  }

  fn value(name: &str) -> crate::domain::ts_module::argument::Argument {
    crate::domain::ts_module::argument::Argument::Value(
      crate::domain::ts_module::expr::Expr::ident(
        crate::domain::js_literal::js_ident::JsIdent::new(name).expect("a name"),
      ),
    )
  }

  fn spread(name: &str) -> crate::domain::ts_module::argument::Argument {
    crate::domain::ts_module::argument::Argument::Spread(
      crate::domain::ts_module::expr::Expr::ident(
        crate::domain::js_literal::js_ident::JsIdent::new(name).expect("a name"),
      ),
    )
  }

  #[test]
  fn a_render_tag_renders_a_call_or_an_optional_call_without_a_spread() {
    // Test: `children()`, `children?.()` and `children(a, b)` build and keep the call; `children` alone and the
    // string `'x'` are `RenderOfNonCall`; `children(...a)`, `children(a, ...b)` and `children?.(...a)` are
    // `SpreadInRender`.
    // Justification: Svelte refuses a render tag whose expression is not a call (`render_tag_invalid_expression`)
    // or whose call spreads (`render_tag_invalid_spread_argument`); a model that let either through would print a
    // component Svelte does not compile.
    let calls = [
      crate::domain::ts_module::expr::Expr::call_with(children(), std::vec![]),
      crate::domain::ts_module::expr::Expr::optional_call_with(children(), std::vec![]),
      crate::domain::ts_module::expr::Expr::call_with(
        children(),
        std::vec![value("a"), value("b")],
      ),
    ];
    for call in calls {
      std::assert_eq!(
        super::RenderTag::new(call.clone()).map(|tag| tag.call().clone()),
        std::result::Result::Ok(call)
      );
    }
    for other in [
      children(),
      crate::domain::ts_module::expr::Expr::string("x"),
    ] {
      std::assert_eq!(
        super::RenderTag::new(other),
        std::result::Result::Err(crate::domain::svelte::svelte_error::SvelteError::RenderOfNonCall)
      );
    }
    let spreads = [
      crate::domain::ts_module::expr::Expr::call_with(children(), std::vec![spread("a")]),
      crate::domain::ts_module::expr::Expr::call_with(
        children(),
        std::vec![value("a"), spread("b")],
      ),
      crate::domain::ts_module::expr::Expr::optional_call_with(children(), std::vec![spread("a")]),
    ];
    for call in spreads {
      std::assert_eq!(
        super::RenderTag::new(call),
        std::result::Result::Err(crate::domain::svelte::svelte_error::SvelteError::SpreadInRender)
      );
    }
  }
}
