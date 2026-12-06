//! `Reference`: a place an expression can read and an assignment can write.
//!
//! ECMA-262's Reference, the subset the first generated seam needs: a name in scope or a member
//! (`object.property`). Reads wrap one in `Expr::Reference`; `Expr::Assign` takes one as its target,
//! so an assignment to something that is not a place (a call, a literal) cannot be built. A method
//! call is an `Expr::Call` whose callee is a member reference, so `this` binds as JavaScript binds it
//! and there is one model value per printed call (injective, the design book ch15 §151). A name is a
//! `js_literal::name::Name` (a `JsIdent` or a `UnicodeIdent`); a member's property is a `MemberName`, which asks the same
//! check and admits the reserved words JavaScript allows after a `.` (`promise.catch`). A computed
//! access (`object[key]`) takes a LITERAL key only, an `IndexKey`; a key computed at run time is the typed
//! layer's (the owner's ruling, 2026-11-17).
//!
//! Language-neutral (the owner's F3): nothing here is TypeScript-only.
//!
//! Revision History
//! - 2026-10-15T19:50:00Z @AI(typewright-v1 M1A + M1B partial, the subset the first generated seam needs):
//!   NEW. `Reference::{Name, Member}` and their builders.
//! - 2026-10-15T20:30:00Z @AI(typewright-v1 M1A + M1B partial, review fix): the `member` doctest's fixture
//!   name is neutral (`node`); code unchanged.
//! - 2026-10-23T13:35:21Z @AI(typewright-v1 TW-1): the package and every path in this file renamed the predecessor generator -> typewright (name only; no behaviour change).
//! - 2026-11-17T21:40:00Z @AI(typewright-v1 TW-11 L4): `Reference::Index`, appended last, with `index`.
//! - 2026-11-18T14:32:00Z @AI(typewright-v1 TW-11, Unicode names, on the owner's ruling "A name enum per position"): `Name` holds a `js_literal::name::Name` (`Ascii` or `Unicode`); `Reference::name` takes any `Into<Name>`.
//! - 2026-11-20T03:37:20Z @AI(typewright-v1 TW-10 E8, the vocabulary parameter, on the owner's ruling "Generic now, Page in core"): `Reference` gains the vocabulary parameter `V` (default `Page`); the model types it carries are at `V`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A readable and assignable place.
#[derive(Debug, Clone, PartialEq)]
pub enum Reference<
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  /// A name in scope (a binding, or a global such as `document`).
  Name(crate::domain::js_literal::name::Name),
  /// `object.property`.
  Member {
    /// The object whose property is referenced.
    object: std::boxed::Box<crate::domain::ts_module::expr::Expr<V>>,
    /// The property's name.
    property: crate::domain::ts_module::member_name::MemberName,
  },
  /// `object[key]`, the key a literal (`index_key::IndexKey`). Appended last (TW-11 L4).
  Index {
    /// The object whose property is referenced.
    object: std::boxed::Box<crate::domain::ts_module::expr::Expr<V>>,
    /// The property's key.
    key: crate::domain::ts_module::index_key::IndexKey<V>,
  },
}

impl Reference {
  /// A name in scope.
  pub fn name(name: impl std::convert::Into<crate::domain::js_literal::name::Name>) -> Reference {
    Reference::Name(name.into())
  }

  /// `object.property`.
  ///
  /// ```
  /// let node = typewright::domain::ts_module::expr::Expr::ident(
  ///   typewright::domain::js_literal::js_ident::JsIdent::new("node")?,
  /// );
  /// let place = typewright::domain::ts_module::reference::Reference::member(
  ///   node,
  ///   typewright::domain::ts_module::member_name::MemberName::new("muted")?,
  /// );
  /// let write = typewright::domain::ts_module::expr::Expr::assign(
  ///   place,
  ///   typewright::domain::ts_module::expr::Expr::boolean(false),
  /// );
  /// std::assert!(std::matches!(write, typewright::domain::ts_module::expr::Expr::Assign { .. }));
  /// # std::result::Result::Ok::<(), typewright::error::ident_error::IdentError>(())
  /// ```
  pub fn member(
    object: crate::domain::ts_module::expr::Expr,
    property: crate::domain::ts_module::member_name::MemberName,
  ) -> Reference {
    Reference::Member {
      object: std::boxed::Box::new(object),
      property,
    }
  }

  /// `object[key]`.
  pub fn index(
    object: crate::domain::ts_module::expr::Expr,
    key: crate::domain::ts_module::index_key::IndexKey,
  ) -> Reference {
    Reference::Index {
      object: std::boxed::Box::new(object),
      key,
    }
  }
}
