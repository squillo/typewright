//! `read_spelling`: a marker's spelling, from its `Ty::spelling`.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): a `Dom(Lib(LibClass::X))` spelling is read as `HandSpelling::Lib`, as `Document` and `EventTarget` are now spelled; the test reads one and two malformed forms.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): reads `spelling`, the one required `Ty` item: `Ok(Spelling::plain(TsType::Dom(..)))` in place of `Some(TsType::Dom(..))`, and a marker can no longer answer `None`, so `Absent` is not read; the test reads the new shape and refuses the old one.

/// What the body of `spelling` returns: `Ok(..::plain(..::Dom(..::Variant)))`,
/// `Ok(..::plain(..::Dom(..::Lib(..::Variant))))`, or anything else.
pub fn read_spelling(spelling: &syn::ImplItemFn) -> crate::hand_spelling::HandSpelling {
  let spelled = crate::syn_trailing_expr::syn_trailing_expr(spelling).and_then(|body| match body {
    syn::Expr::Call(ok)
      if crate::syn_path_end::syn_path_end(&ok.func).as_deref()
        == std::option::Option::Some("Ok") =>
    {
      match ok.args.first()? {
        syn::Expr::Call(plain)
          if crate::syn_path_end::syn_path_end(&plain.func).as_deref()
            == std::option::Option::Some("plain") =>
        {
          match plain.args.first()? {
            syn::Expr::Call(dom)
              if crate::syn_path_end::syn_path_end(&dom.func).as_deref()
                == std::option::Option::Some("Dom") =>
            {
              match dom.args.first()? {
                syn::Expr::Call(lib)
                  if crate::syn_path_end::syn_path_end(&lib.func).as_deref()
                    == std::option::Option::Some("Lib") =>
                {
                  crate::syn_path_end::syn_path_end(lib.args.first()?)
                    .map(crate::hand_spelling::HandSpelling::Lib)
                }
                interface => crate::syn_path_end::syn_path_end(interface)
                  .map(crate::hand_spelling::HandSpelling::Dom),
              }
            }
            _ => std::option::Option::None,
          }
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
    match syn::parse_str::<syn::ImplItemFn>(&std::format!("fn spelling() -> X {{ {body} }}")) {
      std::result::Result::Ok(function) => super::read_spelling(&function),
      std::result::Result::Err(error) => std::panic!("{body}: {error}"),
    }
  }

  #[test]
  fn a_dom_spelling_is_read_and_anything_else_is_other() {
    // Test: `Ok(Spelling::plain(TsType::Dom(DomInterface::Element)))` is `Dom("Element")`;
    // `Ok(Spelling::plain(TsType::Dom(DomInterface::Lib(LibClass::Document))))` is `Lib("Document")`; a spelling of
    // another `TsType`, `Dom` of a call, of `Lib` of a call or of nothing, an empty `Dom`, `plain` or `Ok`, another
    // wrapper in place of `Ok`, `plain` or `Dom`, the old `Some(TsType::Dom(..))`, `None`, and a body ending in `;`
    // are `Other`.
    // Justification: a marker's spelling is a checked fact; reading a non-DOM spelling as DOM would let a marker's
    // spelling agree with an interface it does not name.
    std::assert_eq!(
      spelling(
        "std::result::Result::Ok(crate::rust::spelling::Spelling::plain(crate::domain::ts_module::types::TsType::Dom(crate::domain::ts_module::dom_interface::DomInterface::Element)))"
      ),
      crate::hand_spelling::HandSpelling::Dom(std::string::String::from("Element"))
    );
    std::assert_eq!(
      spelling(
        "std::result::Result::Ok(crate::rust::spelling::Spelling::plain(crate::domain::ts_module::types::TsType::Dom(crate::domain::ts_module::dom_interface::DomInterface::Lib(crate::domain::ts_module::lib_class::LibClass::Document))))"
      ),
      crate::hand_spelling::HandSpelling::Lib(std::string::String::from("Document"))
    );
    for other in [
      "Ok(Spelling::plain(TsType::String))",
      "Ok(Spelling::plain(TsType::Dom(f())))",
      "Ok(Spelling::plain(TsType::Dom(DomInterface::Lib(f()))))",
      "Ok(Spelling::plain(TsType::Dom(DomInterface::Lib())))",
      "Ok(Spelling::plain(TsType::Dom()))",
      "Ok(Spelling::plain())",
      "Ok()",
      "Some(Spelling::plain(TsType::Dom(DomInterface::Element)))",
      "Ok(Spelling::local(TsType::Dom(DomInterface::Element)))",
      "Ok(Spelling::plain(Other(DomInterface::Element)))",
      "Some(TsType::Dom(DomInterface::Element))",
      "None",
      "Ok(Spelling::plain(TsType::Dom(DomInterface::Element)));",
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
