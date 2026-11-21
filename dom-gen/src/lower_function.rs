//! `lower_function`: one `declare function` overload.
//!
//! oxc's declaration-file grammar already refuses a body and a generator, so neither reaches here as a tree.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

/// The function's name, the overload's signature and its line.
pub fn lower_function(
  function: &oxc::ast::ast::Function<'_>,
  source: &crate::source_text::SourceText<'_>,
) -> std::result::Result<
  (std::string::String, crate::signature::Signature, u32),
  crate::dom_gen_error::DomGenError,
> {
  let line = source.line(function.span);
  let refused = |construct: &'static str| {
    std::result::Result::Err(crate::dom_gen_error::DomGenError::Unrepresented { line, construct })
  };
  let std::option::Option::Some(id) = function.id.as_ref() else {
    return refused("a function with no name");
  };
  if function.r#async {
    return refused("an async function");
  }
  let signature = crate::lower_signature::lower_signature(
    function.type_parameters.as_deref(),
    function.this_param.as_deref(),
    &function.params,
    function.return_type.as_deref(),
    line,
    source,
  )?;
  std::result::Result::Ok((std::string::String::from(id.name.as_str()), signature, line))
}

#[cfg(test)]
mod tests {
  #[test]
  fn an_async_function_is_refused_at_its_line() {
    // Test: `declare async function f(): void;` is `Unrepresented` at line 2.
    // Justification: `async` changes what the function returns; dropping it would model a different signature.
    std::assert_eq!(
      crate::parse_declarations::parse_declarations("\ndeclare async function f(): void;\n"),
      std::result::Result::Err(crate::dom_gen_error::DomGenError::Unrepresented {
        line: 2,
        construct: "an async function",
      })
    );
  }
}
