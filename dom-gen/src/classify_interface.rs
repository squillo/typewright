//! `classify_interface`: the kind of an interface, decided in a fixed order.
//!
//! 1. A name ending `EventMap` is an event map, and one ending `TagNameMap` a tag map (the file's own naming).
//! 2. An interface whose members are all call signatures, and at least one, is a callback.
//! 3. An interface first declared in the file's LEADING BLOCK is a dictionary. lib.dom.d.ts (and lib.webworker.d.ts)
//!    open with every WebIDL dictionary, alphabetically, before any other statement: lib.dom.d.ts lines 25 to 3190
//!    hold the 484 dictionaries and nothing else, and line 3190 (`type NodeFilter`) ends the block. Nothing in a
//!    dictionary's shape tells it from a mixin (`ARIAMixin` is all writable properties too), so the file's layout
//!    is the only fact that does. A namespace body has no leading block (the WebAssembly namespace puts its
//!    dictionaries last), so no namespace interface is classified a dictionary.
//! 4. Anything else is `Other`.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The kind of the interface `name`, whose merged members are `members`; `in_leading_block` is whether its first
/// declaration is in the file's leading block of interfaces.
pub fn classify_interface(
  name: &str,
  members: &[crate::member::Member],
  in_leading_block: bool,
) -> crate::interface_class::InterfaceClass {
  if name.ends_with("EventMap") {
    crate::interface_class::InterfaceClass::EventMap
  } else if name.ends_with("TagNameMap") {
    crate::interface_class::InterfaceClass::TagMap
  } else if !members.is_empty()
    && members
      .iter()
      .all(|member| std::matches!(member.kind, crate::member_kind::MemberKind::Call { .. }))
  {
    crate::interface_class::InterfaceClass::Callback
  } else if in_leading_block {
    crate::interface_class::InterfaceClass::Dictionary
  } else {
    crate::interface_class::InterfaceClass::Other
  }
}

#[cfg(test)]
mod tests {
  fn class_of(source: &str, name: &str) -> crate::interface_class::InterfaceClass {
    match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(declarations) => match declarations.interfaces.get(name) {
        std::option::Option::Some(interface) => interface.class,
        std::option::Option::None => std::panic!("{name} is not declared"),
      },
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }

  #[test]
  fn the_leading_block_is_dictionaries_and_the_names_and_call_shapes_win_first() {
    // Test: in a file that opens with three interfaces and then a type alias, the opening interfaces are
    // dictionaries, the same shape after the alias is `Other`, an `EventMap`/`TagNameMap` name is a map wherever it
    // is, and an interface of call signatures only is a callback; an empty interface after the block is `Other`, and
    // one with a call signature and a property is `Other`, not a callback.
    // Justification: the agreement check and every later area read these kinds; each rule's order matters (a map
    // in the leading block is still a map) and each boundary is a decision the generator relies on.
    let source = "interface AInit { a?: string; }\ninterface BEventMap { \"x\": Event; }\ninterface CTagNameMap { \"p\": P; }\ntype T = string;\ninterface DInit { a?: string; }\ninterface EEventMap { \"y\": Event; }\ninterface Callback { (x: string): void; }\ninterface Empty {}\ninterface Mixed { (x: string): void; y: number; }\n";
    std::assert_eq!(
      class_of(source, "AInit"),
      crate::interface_class::InterfaceClass::Dictionary
    );
    std::assert_eq!(
      class_of(source, "BEventMap"),
      crate::interface_class::InterfaceClass::EventMap
    );
    std::assert_eq!(
      class_of(source, "CTagNameMap"),
      crate::interface_class::InterfaceClass::TagMap
    );
    std::assert_eq!(
      class_of(source, "DInit"),
      crate::interface_class::InterfaceClass::Other
    );
    std::assert_eq!(
      class_of(source, "EEventMap"),
      crate::interface_class::InterfaceClass::EventMap
    );
    std::assert_eq!(
      class_of(source, "Callback"),
      crate::interface_class::InterfaceClass::Callback
    );
    std::assert_eq!(
      class_of(source, "Empty"),
      crate::interface_class::InterfaceClass::Other
    );
    std::assert_eq!(
      class_of(source, "Mixed"),
      crate::interface_class::InterfaceClass::Other
    );
  }

  #[test]
  fn a_namespace_has_no_leading_block_and_a_reopening_keeps_its_first_place() {
    // Test: an interface opening a namespace body is `Other`; a leading-block interface re-opened after the block is
    // still a dictionary; one first declared after the block and re-opened is `Other`.
    // Justification: the WebAssembly namespace opens with `CompileError`, a class, and the file re-opens 78
    // interfaces late (the iterable sections); the first declaration's place is the one that classifies.
    let source = "interface AInit { a?: string; }\ndeclare namespace N { interface Opening { a?: string; } }\ninterface AInit { b?: string; }\ninterface Late { c?: string; }\ninterface Late { d?: string; }\n";
    std::assert_eq!(
      class_of(source, "AInit"),
      crate::interface_class::InterfaceClass::Dictionary
    );
    std::assert_eq!(
      class_of(source, "Late"),
      crate::interface_class::InterfaceClass::Other
    );
    match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(declarations) => std::assert_eq!(
        declarations.namespaces["N"].declarations.interfaces["Opening"].class,
        crate::interface_class::InterfaceClass::Other
      ),
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }
}
