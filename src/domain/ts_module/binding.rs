//! `Binding`: a declared name and its optional type annotation (a `const`, a `let`, a parameter).
//!
//! The name is a `domain::js_literal::name::Name`: a `JsIdent` (the ASCII check, W0-A) or a `UnicodeIdent`
//! (letters beyond ASCII, chosen by the caller), each validated at construction; this module never validates a
//! second time (PRD-875 plan M1A; UCE-JOINT question 8). A READ of a name is `reference::Reference::Name`, over
//! the same `Name`; the name
//! after a `.` is `member_name::MemberName`, which asks the same check. `ident` stays W0-A's
//! placeholder for the model's identifier node.
//!
//! The optional annotation is the binding's one type slot: the TypeScript projection prints it as
//! `name: Type` (`binding_printer`), the JavaScript projection erases it, and the Python printer
//! (W5-HERMES) maps it to its own annotation or refuses the type. A destructuring declaration binds a
//! pattern, not a `Binding` (`stmt::Stmt::ConstPattern`, `destructuring::Destructuring`).
//!
//! Revision History
//! - 2026-10-15T19:50:00Z @AI(PRD-875 M1A + M1B partial, the subset the first generated seam needs):
//!   NEW in `ident.rs`: `Binding { name, annotation }` with `typed`, `untyped`, `name`, `annotation`.
//! - 2026-10-15T20:30:00Z @AI(PRD-875 M1A + M1B partial, review fix): MOVED to this LAST-POSITION leaf,
//!   named for its item; `ident.rs` is W0-A's placeholder again. Code unchanged; fixtures use
//!   `TsType::Dom`.
//! - 2026-10-23T13:35:21Z @AI(PRD-875-EXT TW-1): the package and every path in this file renamed squillo_tsgen -> typewright (name only; no behaviour change).
//! - 2026-11-18T13:30:00Z @AI(PRD-875-EXT TW-11 L8, destructuring): the module paragraph points at the destructuring declarations in place of "destructuring patterns are not modelled"; docs only.
//! - 2026-11-18T14:32:00Z @AI(PRD-875-EXT TW-11, Unicode names, on Scott's ruling "A name enum per position"): the name is a `js_literal::name::Name` (`Ascii` or `Unicode`); `typed` and `untyped` take any `Into<Name>`, so a `JsIdent` still builds one; `name()` returns the `Name`.
//! - 2026-11-20T03:37:20Z @AI(PRD-875-EXT TW-10 E8, the vocabulary parameter, on Scott's ruling "Generic now, Page in core"): `Binding` gains the vocabulary parameter `V` (default `Page`); the model types it carries are at `V`.
//! - 2026-11-20T16:21:14Z @AI(PRD-875-EXT TW-10 E8 stage 2, on Scott's ruling "Generic now, Page in core"): `name` and `annotation` are at every vocabulary, for the generic printer and audit; the builders stay Page's.

/// A declared name and its optional type annotation.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Binding<
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  /// The bound name, already checked.
  name: crate::domain::js_literal::name::Name,
  /// The type annotation, printed only in the TypeScript projection.
  annotation: std::option::Option<crate::domain::ts_module::types::TsType<V>>,
}

impl Binding {
  /// A binding with a type annotation (`name: Type` in TypeScript, `name` in JavaScript).
  ///
  /// ```
  /// let event = typewright::domain::js_literal::js_ident::JsIdent::new("event")?;
  /// let binding = typewright::domain::ts_module::binding::Binding::typed(
  ///   event,
  ///   typewright::domain::ts_module::types::TsType::Dom(
  ///     typewright::domain::ts_module::dom_interface::DomInterface::MouseEvent,
  ///   ),
  /// );
  /// std::assert_eq!(binding.name().as_str(), "event");
  /// # std::result::Result::Ok::<(), typewright::error::ident_error::IdentError>(())
  /// ```
  pub fn typed(
    name: impl std::convert::Into<crate::domain::js_literal::name::Name>,
    annotation: crate::domain::ts_module::types::TsType,
  ) -> Binding {
    Binding {
      name: name.into(),
      annotation: std::option::Option::Some(annotation),
    }
  }

  /// A binding without a type annotation (TypeScript infers the type).
  pub fn untyped(name: impl std::convert::Into<crate::domain::js_literal::name::Name>) -> Binding {
    Binding {
      name: name.into(),
      annotation: std::option::Option::None,
    }
  }
}

impl<V: crate::domain::ts_module::vocabulary::Vocabulary> Binding<V> {
  /// The bound name.
  pub fn name(&self) -> &crate::domain::js_literal::name::Name {
    &self.name
  }

  /// The type annotation, if any.
  pub fn annotation(&self) -> std::option::Option<&crate::domain::ts_module::types::TsType<V>> {
    self.annotation.as_ref()
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_two_builders_differ_only_in_the_annotation() {
    // Test: `typed` keeps its annotation, `untyped` has none, both keep the name.
    // Justification: the erasure invariant compares a typed program with its untyped twin, so the
    // two builders must agree on everything but the slot.
    let name = match crate::domain::js_literal::js_ident::JsIdent::new("target") {
      std::result::Result::Ok(ident) => ident,
      std::result::Result::Err(refusal) => std::panic!("fixture name: {refusal}"),
    };
    let element = crate::domain::ts_module::types::TsType::Dom(
      crate::domain::ts_module::dom_interface::DomInterface::Element,
    );
    let typed = super::Binding::typed(name.clone(), element.clone());
    let untyped = super::Binding::untyped(name.clone());
    std::assert_eq!(typed.name(), &name);
    std::assert_eq!(untyped.name(), &name);
    std::assert_eq!(typed.annotation(), std::option::Option::Some(&element));
    std::assert_eq!(untyped.annotation(), std::option::Option::None);
  }
}
