//! `read_spelling`: a marker's spelling, from its `ts_type`.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// What the body of `ts_type` returns: `Some(..::Dom(..::Variant))`, `None`, or anything else.
pub fn read_spelling(ts_type: &syn::ImplItemFn) -> crate::hand_spelling::HandSpelling {
  let spelled = crate::syn_trailing_expr::syn_trailing_expr(ts_type).and_then(|body| match body {
    syn::Expr::Path(_)
      if crate::syn_path_end::syn_path_end(body).as_deref()
        == std::option::Option::Some("None") =>
    {
      std::option::Option::Some(crate::hand_spelling::HandSpelling::Absent)
    }
    syn::Expr::Call(some)
      if crate::syn_path_end::syn_path_end(&some.func).as_deref()
        == std::option::Option::Some("Some") =>
    {
      match some.args.first()? {
        syn::Expr::Call(dom)
          if crate::syn_path_end::syn_path_end(&dom.func).as_deref()
            == std::option::Option::Some("Dom") =>
        {
          crate::syn_path_end::syn_path_end(dom.args.first()?)
            .map(crate::hand_spelling::HandSpelling::Dom)
        }
        _ => std::option::Option::None,
      }
    }
    _ => std::option::Option::None,
  });
  spelled.unwrap_or(crate::hand_spelling::HandSpelling::Other)
}

#[cfg(test)]
mod tests {
  fn spelling(body: &str) -> crate::hand_spelling::HandSpelling {
    match syn::parse_str::<syn::ImplItemFn>(&std::format!("fn ts_type() -> X {{ {body} }}")) {
      std::result::Result::Ok(function) => super::read_spelling(&function),
      std::result::Result::Err(error) => std::panic!("{body}: {error}"),
    }
  }

  #[test]
  fn a_dom_spelling_and_none_are_read_and_anything_else_is_other() {
    // Test: `Some(TsType::Dom(DomInterface::Element))` is `Dom("Element")`; `None` (a path) is `Absent`; `Some(TsType::String)`,
    // `Some(TsType::Dom(f()))`, `Some(Other(x))`, `Absent` (another path), `Some()`... and a body ending in `;` are `Other`.
    // Justification: a marker's spelling is a checked fact; reading a non-DOM spelling as DOM, or anything as
    // `None`, would let `no-spelling` excuse a marker that has one.
    std::assert_eq!(
      spelling(
        "std::option::Option::Some(crate::domain::ts_module::types::TsType::Dom(crate::domain::ts_module::dom_interface::DomInterface::Element))"
      ),
      crate::hand_spelling::HandSpelling::Dom(std::string::String::from("Element"))
    );
    std::assert_eq!(
      spelling("std::option::Option::None"),
      crate::hand_spelling::HandSpelling::Absent
    );
    for other in [
      "Some(TsType::String)",
      "Some(TsType::Dom(f()))",
      "Some(TsType::Dom())",
      "Some(Other(DomInterface::Element))",
      "Some()",
      "Absent",
      "f(TsType::Dom(DomInterface::Element))",
      "None;",
      "1",
    ] {
      std::assert_eq!(
        spelling(other),
        crate::hand_spelling::HandSpelling::Other,
        "{other}"
      );
    }
  }
}
