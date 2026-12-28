//! `lower_kept_interface`: one interface declaration with every member that lowers, and why each other one does
//! not.
//!
//! The ES lib's model uses it for an interface that `lower_interface` cannot lower whole (the owner's ruling "Keep
//! what lowers (Recommended)"): `PromiseConstructor`'s construct signature lowers, but its `all` constrains a type
//! parameter with a `readonly` type operator the model does not represent. A member that does not lower is dropped
//! and its reason kept (a member refuses only what the model does not represent); a header that does not lower
//! refuses the interface.
//!
//! Revision History
//! - 2026-12-28T15:54:43Z @AI(typewright-v1 0.2.0 overlay promise, on the owner's ruling "Keep what lowers (Recommended)"): NEW.

/// The declaration's header (`lower_interface_header`) with each member that lowers, in order, and the reason of each
/// member left out because the model does not represent it.
pub fn lower_kept_interface(
  declaration: &oxc::ast::ast::TSInterfaceDeclaration<'_>,
  source: &crate::source_text::SourceText<'_>,
) -> std::result::Result<
  (
    crate::interface::Interface,
    std::vec::Vec<std::string::String>,
  ),
  crate::dom_gen_error::DomGenError,
> {
  let header = crate::lower_interface_header::lower_interface_header(declaration, source)?;
  let mut members = std::vec::Vec::new();
  let mut dropped = std::vec::Vec::new();
  for member in &declaration.body.body {
    match crate::lower_member::lower_member(member, source) {
      std::result::Result::Ok(lowered) => members.push(lowered),
      std::result::Result::Err(error) => dropped.push(error.to_string()),
    }
  }
  std::result::Result::Ok((crate::interface::Interface { members, ..header }, dropped))
}

#[cfg(test)]
mod tests {
  fn kept(
    source: &str,
  ) -> std::result::Result<
    (
      crate::interface::Interface,
      std::vec::Vec<std::string::String>,
    ),
    crate::dom_gen_error::DomGenError,
  > {
    let allocator = oxc::allocator::Allocator::default();
    let parsed =
      oxc::parser::Parser::new(&allocator, source, oxc::span::SourceType::d_ts()).parse();
    let text = crate::source_text::SourceText::new(source);
    match parsed.program.body.first() {
      std::option::Option::Some(oxc::ast::ast::Statement::TSInterfaceDeclaration(declaration)) => {
        super::lower_kept_interface(declaration, &text)
      }
      other => std::panic!("{other:?}"),
    }
  }

  #[test]
  fn each_member_that_lowers_is_kept_in_order_and_each_other_is_dropped_with_why() {
    // Test: `P`'s construct signature (line 2) and `size` (line 4) are kept, in order; `all` (line 3), whose type
    // parameter is constrained by a `readonly` type operator, is dropped with its line and reason; the header (name,
    // type parameter, heritage) is kept.
    // Justification: the ES agreement check reads `PromiseConstructor`'s construct signature exactly as written, so
    // a kept member must be the member; a dropped one is recorded, never silently lost, and nothing it said is
    // guessed.
    let (interface, dropped) = match kept(
      "interface P<T> extends Q {\n    new (a: string): P<T>;\n    all<U extends readonly unknown[]>(values: U): U;\n    size: number;\n}\n",
    ) {
      std::result::Result::Ok(kept) => kept,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    std::assert_eq!(interface.name, "P");
    std::assert_eq!(interface.type_parameters.len(), 1);
    std::assert_eq!(interface.extends.len(), 1);
    std::assert_eq!(interface.lines, [1]);
    std::assert_eq!(
      interface
        .members
        .iter()
        .map(|member| member.line)
        .collect::<std::vec::Vec<_>>(),
      [2, 4]
    );
    std::assert_eq!(
      dropped,
      ["line 3: the model does not represent a `readonly` type operator"]
    );
  }

  #[test]
  fn a_header_the_model_does_not_represent_refuses_the_interface() {
    // Test: an interface whose heritage argument is a `symbol` type is refused with the header's reason, though its
    // one member lowers.
    // Justification: a member is kept only under its own interface; an interface whose name, type parameters or
    // ancestors are not represented would put its members on a different type.
    std::assert_eq!(
      kept("interface P extends Q<symbol> {\n    size: number;\n}\n")
        .err()
        .map(|error| error.to_string()),
      std::option::Option::Some(std::string::String::from(
        "line 1: the model does not represent the `symbol` type"
      ))
    );
  }
}
