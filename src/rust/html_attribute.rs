//! Three HTML attribute names with typed value positions.
//!
//! Revision History
//! - 2026-12-03T20:55:02Z @AI(typewright-v1 tour rebuild, on the owner's ruling "Rebuild on typed layer"): Build and check the typed tour replacement.
//! - 2026-12-03T23:21:47Z @AI(typewright-v1 06, on the owner's ruling "Approve, retire old later (Recommended)"): Place the tour attribute helpers on Block for DOM agreement.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The custom data attributes written by the example programs.
#[derive(Clone, Copy, Debug)]
pub enum DataAttribute {
  /// The current theme.
  Theme,
  /// The page fetched most recently.
  Page,
}

impl<'s, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, '_, R, At>
{
  /// Write a string to the chosen data attribute.
  ///
  /// # Errors
  /// Returns the scope refusal for a closed receiver or value.
  pub fn set_data_attribute<
    E: crate::rust::extends::Extends<crate::rust::html_element::HtmlElement>,
  >(
    &mut self,
    element: &crate::rust::ex::Ex<'s, E>,
    key: DataAttribute,
    value: &crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
  ) -> Result<(), crate::error::build_error::BuildError> {
    let name = match key {
      DataAttribute::Theme => "data-theme",
      DataAttribute::Page => "data-page",
    };
    let call = element.call_method::<crate::rust::ts_void::TsVoid>(
      "setAttribute",
      vec![
        crate::domain::ts_module::expr::Expr::string(name),
        value.expr().clone(),
      ],
      value.refs(),
    )?;
    self.run(&call)
  }

  /// Set or remove the HTML hidden attribute.
  ///
  /// # Errors
  /// Returns the scope refusal for a closed receiver or condition.
  pub fn set_hidden_attribute<
    E: crate::rust::extends::Extends<crate::rust::html_element::HtmlElement>,
  >(
    &mut self,
    element: &crate::rust::ex::Ex<'s, E>,
    hidden: &crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
  ) -> Result<(), crate::error::build_error::BuildError> {
    let key = crate::domain::ts_module::expr::Expr::string("hidden");
    let set = element.call_method::<crate::rust::ts_void::TsVoid>(
      "setAttribute",
      vec![
        key.clone(),
        crate::domain::ts_module::expr::Expr::string(""),
      ],
      &[],
    )?;
    let remove =
      element.call_method::<crate::rust::ts_void::TsVoid>("removeAttribute", vec![key], &[])?;
    match hidden.expr() {
      crate::domain::ts_module::expr::Expr::Literal(
        crate::domain::ts_module::literal::Literal::Boolean(present),
      ) => self.run(if *present { &set } else { &remove }),
      _ => self.run(&hidden.choose(&set, &remove)),
    }
  }
}
