//! `DomConstant<O>`: a constant of the DOM type `O`, by its name (`Node.ELEMENT_NODE`).
//!
//! lib.dom.d.ts declares a constant as a `readonly` property of a numeric literal type (`readonly ELEMENT_NODE: 1;`),
//! on an interface, on its `declare var` constructor object, or on both. dom-gen generates each as a SCREAMING
//! associated const of this type on its owner's marker (`Node::ELEMENT_NODE`). A constant is a number whose name is
//! its meaning, so a script reads it by name, as TypeScript does, in either of two ways:
//!
//! - `Block::class_constant` reads it from the owner's global class (`Node.ELEMENT_NODE`). The owner must have one
//!   (`InstanceClass`): a mixin or a WebGL extension has no class to read it from. The class read holds the owner's
//!   name, as every class read does (the owner's ruling "Reserve read class names").
//! - `of` reads it from a value whose type extends the owner (`target.ELEMENT_NODE`), as every subtype has it.
//!
//! Either read is an `Ex<'s, TsNumber>`: the constant's literal type widened to `number`, the type of every lib.dom
//! member a constant is compared with or passed to. Only the generated markers make one, and dom-gen refuses an owner
//! whose class and instances disagree on a constant, so one constant serves both reads. It is compiled with
//! `dom-core`, which every `dom-*` area turns on, because only the generated markers hold one.
//!
//! Revision History
//! - 2026-11-24T16:05:04Z @AI(typewright-v1 TW-7 (c) constants, on the owner's ruling "Read by name"): NEW.
//! - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) class reads, on the owner's ruling "Reserve read class names"): `class_constant`'s class read holds its owner's name; the test that the script's own declaration of it, before or after, is refused, appended LAST.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// The constant `name` of the DOM type `O`.
pub struct DomConstant<O: crate::rust::ty::Ty> {
  name: &'static str,
  owner: std::marker::PhantomData<fn(O) -> O>,
}

impl<O: crate::rust::ty::Ty> DomConstant<O> {
  /// The constant `name` of `O`, spelled as lib.dom.d.ts spells it; only the generated markers call this.
  pub(crate) const fn new(name: &'static str) -> DomConstant<O> {
    DomConstant {
      name,
      owner: std::marker::PhantomData,
    }
  }

  /// The constant's name, as lib.dom.d.ts spells it (`FLOAT_MAT2x3`, whose Rust name is `FLOAT_MAT2X3`).
  pub(crate) fn name(self) -> &'static str {
    self.name
  }

  /// `value.NAME`: the constant read from `value`, whose type is `O` or a subtype of it, as a number.
  ///
  /// # Errors
  ///
  /// None for a generated constant, whose name is a plain identifier: the error is the member-name check every
  /// member read makes.
  pub fn of<'s, I: crate::rust::extends::Extends<O>>(
    self,
    value: &crate::rust::ex::Ex<'s, I>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    value.read_member(self.name)
  }
}

impl<O: crate::rust::ty::Ty> std::clone::Clone for DomConstant<O> {
  fn clone(&self) -> DomConstant<O> {
    *self
  }
}

impl<O: crate::rust::ty::Ty> std::marker::Copy for DomConstant<O> {}

impl<O: crate::rust::ty::Ty> std::fmt::Debug for DomConstant<O> {
  fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    formatter
      .debug_struct("DomConstant")
      .field("name", &self.name)
      .finish()
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_class_constant_prints_its_class_and_name_and_reads_nothing()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `class_constant` of `Event`'s `AT_TARGET` is an expression that reads no declaration and prints
    // `Event.AT_TARGET`; compared with a number it prints `===` between them.
    // Justification: a class constant is read from the global class by its name, so the printed program must name
    // exactly that class and that constant; and it reads nothing the script declares, so it may be used in any scope.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let constant = super::DomConstant::<crate::rust::event::Event>::new("AT_TARGET");
        let at = b.class_constant(constant)?;
        std::assert!(at.refs().is_empty(), "{at:?}");
        b.constant("at", &at)?;
        let two = b.number(2.0);
        b.constant("same", &two.strict_eq(&at))?;
        std::result::Result::Ok(())
      },
    )?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(module.module()).js(),
      "(function () {\n  const at = Event.AT_TARGET;\n  const same = 2 === Event.AT_TARGET;\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_constant_read_from_a_value_prints_the_value_and_the_file_name_and_keeps_the_values_reads()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: one constant, bound once and copied, is read from the declared `doc` (a `Document`) twice: each read
    // prints `doc.FLOAT_MAT2x3` (the file's spelling, lower-case `x` kept) and reads `doc`, as the value does.
    // Justification: a value's constant is a member read of that value, so it must print the value and the name the
    // file declares, and carry the value's reads, or a read of an out-of-scope value would not be refused.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let document = b.document();
        let doc = b.constant("doc", &*document)?;
        let constant = super::DomConstant::<crate::rust::document::Document>::new("FLOAT_MAT2x3");
        let first = constant.of(&*doc)?;
        std::assert_eq!(doc.refs().len(), 1, "{doc:?}");
        std::assert_eq!(first.refs(), doc.refs(), "{first:?}");
        b.constant("first", &first)?;
        b.constant("second", &constant.of(&*doc)?)?;
        std::result::Result::Ok(())
      },
    )?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(module.module()).js(),
      "(function () {\n  const doc = document;\n  const first = doc.FLOAT_MAT2x3;\n  const second = doc.FLOAT_MAT2x3;\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn debug_names_the_constant() {
    // Test: a constant's `Debug` is `DomConstant { name: "AT_TARGET" }`.
    // Justification: a constant in a refusal or a test failure is read by a person; one that formatted as nothing
    // would not say which constant it is.
    std::assert_eq!(
      std::format!(
        "{:?}",
        super::DomConstant::<crate::rust::event::Event>::new("AT_TARGET")
      ),
      "DomConstant { name: \"AT_TARGET\" }"
    );
  }

  #[test]
  fn a_class_constant_holds_its_class_name_against_the_scripts_own_declaration_in_either_order() {
    // Test: after `class_constant` of `Event`'s `AT_TARGET`, declaring `Event` is `Redeclared` naming `Event`; in a
    // second script, after `const Event = 1;`, `class_constant` of `AT_TARGET` is `Redeclared` too.
    // Justification: `Event.AT_TARGET` reads whatever `Event` names where it runs, so the script's own `Event`, before
    // or after the read, would make it read a property of the script's value; the read holds the name as every class
    // read does (the owner's ruling "Reserve read class names").
    let refused = || {
      std::option::Option::Some(crate::error::build_error::BuildError::Redeclared {
        ident: std::string::String::from("Event"),
      })
    };
    let read_first = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let at = b.class_constant(super::DomConstant::<crate::rust::event::Event>::new(
          "AT_TARGET",
        ))?;
        b.constant("at", &at)?;
        let one = b.number(1.0);
        b.constant("Event", &one)?;
        std::result::Result::Ok(())
      },
    );
    std::assert_eq!(read_first.err(), refused());
    let held_first = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let one = b.number(1.0);
        b.constant("Event", &one)?;
        let _ = b.class_constant(super::DomConstant::<crate::rust::event::Event>::new(
          "AT_TARGET",
        ))?;
        std::result::Result::Ok(())
      },
    );
    std::assert_eq!(held_first.err(), refused());
  }
}
