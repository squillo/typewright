//! `ImportSpecifier`: what a dynamic `import(specifier)` (`Expr::DynamicImport`) loads.
//!
//! SEALED: a specifier is a `StaticPath` constant printed as a string literal (`ImportSpecifier::literal`), or an
//! `ExtensionUrl` printed as `chrome.runtime.getURL('<constant>')` (`ImportSpecifier::extension_url`). Its fields
//! are private and nothing else makes one, so no string the program computes at run time reaches `import()` through
//! an `ImportSpecifier`. A specifier computed at run time is the separate, visibly distinct arm
//! `Expr::DynamicImportComputed` (`Expr::dynamic_import_computed`), which carries an `Expr` and is never one of these.
//!
//! Revision History
//! - 2026-12-05T01:48:55Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-08T14:29:17Z @AI(founder-invite lane, run-time dynamic import): the module documentation scopes the seal to this type and names its run-time sibling, `Expr::DynamicImportComputed`; no code changed.

/// The specifier of a dynamic import.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportSpecifier {
  /// The path, from a `StaticPath` constant.
  path: &'static str,
  /// Whether the path is inside the extension's package, read through `chrome.runtime.getURL`.
  in_extension: bool,
}

impl ImportSpecifier {
  /// The string literal `P::PATH`.
  ///
  /// ```
  /// struct Shim;
  /// impl typewright::domain::ts_module::static_path::StaticPath for Shim {
  ///   const PATH: &'static str = "./shim.js";
  /// }
  /// let specifier = typewright::domain::ts_module::import_specifier::ImportSpecifier::literal::<Shim>();
  /// std::assert_eq!(specifier.module_path(), std::option::Option::Some("./shim.js"));
  /// ```
  pub fn literal<P: crate::domain::ts_module::static_path::StaticPath>() -> ImportSpecifier {
    ImportSpecifier {
      path: P::PATH,
      in_extension: false,
    }
  }

  /// `chrome.runtime.getURL(path)`, from the one value that holds such a call.
  pub fn extension_url(
    url: crate::domain::ts_module::extension_url::ExtensionUrl,
  ) -> ImportSpecifier {
    ImportSpecifier {
      path: url.path(),
      in_extension: true,
    }
  }

  /// The specifier as a module path when it is a string literal; `None` for an extension URL, which is never a
  /// bare module name.
  pub fn module_path(&self) -> std::option::Option<&'static str> {
    if self.in_extension {
      return std::option::Option::None;
    }
    std::option::Option::Some(self.path)
  }

  /// The expression the specifier prints as: the string literal, or the `chrome.runtime.getURL` call. Building
  /// one from it makes no specifier: only the two constructors above do.
  pub fn expr<V: crate::domain::ts_module::vocabulary::Vocabulary>(
    &self,
  ) -> crate::domain::ts_module::expr::Expr<V> {
    let path = crate::domain::ts_module::expr::Expr::Literal(
      crate::domain::ts_module::literal::Literal::String(std::string::String::from(self.path)),
    );
    if !self.in_extension {
      return path;
    }
    let member = |object, property| {
      crate::domain::ts_module::expr::Expr::Reference(
        crate::domain::ts_module::reference::Reference::Member {
          object: std::boxed::Box::new(object),
          property: crate::domain::ts_module::member_name::MemberName::fixed(property),
        },
      )
    };
    let chrome = crate::domain::ts_module::expr::Expr::Reference(
      crate::domain::ts_module::reference::Reference::Name(
        crate::domain::js_literal::js_ident::JsIdent::fixed(
          crate::domain::ts_module::host_member::CHROME,
        )
        .into(),
      ),
    );
    let get_url = member(
      member(chrome, crate::domain::ts_module::host_member::RUNTIME),
      crate::domain::ts_module::host_member::GET_URL,
    );
    crate::domain::ts_module::expr::Expr::Call {
      callee: std::boxed::Box::new(get_url),
      args: std::vec![crate::domain::ts_module::argument::Argument::Value(path)],
    }
  }
}

#[cfg(test)]
mod tests {
  struct Shim;

  impl crate::domain::ts_module::static_path::StaticPath for Shim {
    const PATH: &'static str = "wasm/shim.js";
  }

  #[test]
  fn a_literal_is_a_module_path_and_an_extension_url_is_not() {
    // Test: a literal specifier answers its path as a module path; an extension URL of the same path answers
    // `None`, and the two are not equal.
    // Justification: the audit asks the module path whether it names a Node.js built-in; an extension URL is a
    // `chrome-extension:` URL and never one, and a literal read as a URL would skip that check.
    let literal = super::ImportSpecifier::literal::<Shim>();
    let extension = super::ImportSpecifier::extension_url(
      crate::domain::ts_module::extension_url::ExtensionUrl::get_url::<Shim>(),
    );
    std::assert_eq!(
      literal.module_path(),
      std::option::Option::Some("wasm/shim.js")
    );
    std::assert_eq!(extension.module_path(), std::option::Option::None);
    std::assert_ne!(literal, extension);
  }

  #[test]
  fn each_specifier_builds_the_expression_it_prints() {
    // Test: a literal builds the string literal of its path; an extension URL builds `chrome.runtime.getURL(path)`,
    // named by the host-member consts, compared node for node.
    // Justification: the printer and the audit both read this expression, so a wrong node here would print or
    // audit a different specifier.
    type Expr = crate::domain::ts_module::expr::Expr;
    let literal: Expr = super::ImportSpecifier::literal::<Shim>().expr();
    std::assert_eq!(literal, Expr::string("wasm/shim.js"));
    let extension: Expr = super::ImportSpecifier::extension_url(
      crate::domain::ts_module::extension_url::ExtensionUrl::get_url::<Shim>(),
    )
    .expr();
    let expected = Expr::method_call(
      Expr::member(
        Expr::ident(crate::domain::js_literal::js_ident::JsIdent::fixed(
          "chrome",
        )),
        crate::domain::ts_module::member_name::MemberName::fixed("runtime"),
      ),
      crate::domain::ts_module::member_name::MemberName::fixed("getURL"),
      std::vec![Expr::string("wasm/shim.js")],
    );
    std::assert_eq!(extension, expected);
  }
}
