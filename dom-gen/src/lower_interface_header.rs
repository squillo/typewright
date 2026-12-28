//! `lower_interface_header`: one interface declaration's name, type parameters, heritage and line, without its
//! members, which `lower_interface` lowers whole and `lower_kept_interface` lowers one by one.
//!
//! Revision History
//! - 2026-12-28T15:54:43Z @AI(typewright-v1 0.2.0 overlay promise, on the owner's ruling "Keep what lowers (Recommended)"): NEW: the header `lower_interface` built inline, moved here unchanged so both lowerings share it.

/// The declaration as an `Interface` with no members and one line; its `class` is `Other` until it is classified.
pub fn lower_interface_header(
  declaration: &oxc::ast::ast::TSInterfaceDeclaration<'_>,
  source: &crate::source_text::SourceText<'_>,
) -> std::result::Result<crate::interface::Interface, crate::dom_gen_error::DomGenError> {
  std::result::Result::Ok(crate::interface::Interface {
    name: std::string::String::from(declaration.id.name.as_str()),
    type_parameters: crate::lower_type_parameters::lower_type_parameters(
      declaration.type_parameters.as_deref(),
      source,
    )?,
    extends: declaration
      .extends
      .iter()
      .map(|heritage| {
        std::result::Result::Ok(crate::heritage::Heritage {
          name: crate::lower_type_name::lower_type_name(&heritage.type_name, source)?,
          arguments: match heritage.type_arguments.as_deref() {
            std::option::Option::Some(arguments) => arguments
              .params
              .iter()
              .map(|argument| crate::lower_type::lower_type(argument, source))
              .collect::<std::result::Result<std::vec::Vec<_>, _>>()?,
            std::option::Option::None => std::vec::Vec::new(),
          },
        })
      })
      .collect::<std::result::Result<std::vec::Vec<_>, crate::dom_gen_error::DomGenError>>()?,
    members: std::vec::Vec::new(),
    lines: std::vec![source.line(declaration.span)],
    class: crate::interface_class::InterfaceClass::Other,
  })
}
