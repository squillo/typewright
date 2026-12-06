//! `FunctionDecl`: a function declaration, `function name(params): returns { body }`.
//!
//! A declaration differs from an arrow bound with `const` in one way a program can observe: it is
//! HOISTED, so its name is callable from the start of the body that holds it, before its own line. Its
//! name is a `JsIdent`, its parameters are `Binding`s, and its return annotation erases in the
//! JavaScript projection, exactly as an arrow's does.
//!
//! WHAT THE MODEL DOES NOT CHECK. A declaration is meant for the top level of a function body (the house
//! IIFE, an arrow's block, another declaration's body) and for a module item. Placed inside an `if` or
//! a bare block it still prints, but a classic script and an ES module then give it different scoping
//! (ECMA-262 Annex B.3.3 applies to the classic script only), and no test here pins either behaviour.
//! Like declaring a name twice, that is a program the model layer can build and does not vouch for.
//!
//! Revision History
//! - 2026-11-15T03:20:00Z @AI(typewright-v1 TW-11 S1, L1): NEW.
//! - 2026-11-15T04:15:00Z @AI(typewright-v1 TW-11 S1, L2): `is_async` and `asynchronous()`: `async function`.
//! - 2026-11-20T03:37:20Z @AI(typewright-v1 TW-10 E8, the vocabulary parameter, on the owner's ruling "Generic now, Page in core"): `FunctionDecl` gains the vocabulary parameter `V` (default `Page`); the model types it carries are at `V`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One function declaration.
#[derive(Debug, Clone, PartialEq)]
pub struct FunctionDecl<
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  /// The declared name.
  pub name: crate::domain::js_literal::js_ident::JsIdent,
  /// The parameters, in order.
  pub params: std::vec::Vec<crate::domain::ts_module::binding::Binding<V>>,
  /// The return annotation, if any; printed in the TypeScript projection only.
  pub returns: std::option::Option<crate::domain::ts_module::types::TsType<V>>,
  /// The body, in order; empty prints `{}`.
  pub body: std::vec::Vec<crate::domain::ts_module::stmt::Stmt<V>>,
  /// Whether it is `async function`: its body may `await` and a call returns a promise.
  pub is_async: bool,
}

impl FunctionDecl {
  /// A declaration of `name` with these parameters, return annotation and body.
  ///
  /// ```
  /// let name = typewright::domain::js_literal::js_ident::JsIdent::new("refresh")?;
  /// let declared = typewright::domain::ts_module::function_decl::FunctionDecl::new(
  ///   name,
  ///   std::vec![],
  ///   std::option::Option::None,
  ///   std::vec![],
  /// );
  /// std::assert_eq!(declared.name.as_str(), "refresh");
  /// # std::result::Result::<(), typewright::error::ident_error::IdentError>::Ok(())
  /// ```
  pub fn new(
    name: crate::domain::js_literal::js_ident::JsIdent,
    params: std::vec::Vec<crate::domain::ts_module::binding::Binding>,
    returns: std::option::Option<crate::domain::ts_module::types::TsType>,
    body: std::vec::Vec<crate::domain::ts_module::stmt::Stmt>,
  ) -> FunctionDecl {
    FunctionDecl {
      name,
      params,
      returns,
      body,
      is_async: false,
    }
  }

  /// This declaration as `async function`.
  pub fn asynchronous(mut self) -> FunctionDecl {
    self.is_async = true;
    self
  }
}
