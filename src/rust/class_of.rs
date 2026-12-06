//! `ClassOf<C>`: the class of the DOM type `C` as a value, whose generated class reads are `C`'s statics.
//!
//! `Block::class_of::<C>()` gives one, printed as the class's name (`AbortSignal`), in a place that has the DOM. A
//! generated `impl Ex<'s, ClassOf<C>>` in `C`'s own file offers the statics of `C`'s constructor object, so
//! `b.class_of::<AbortSignal>()?.timeout(&ms)?` prints `AbortSignal.timeout(ms)`. Reading a class holds its name, as
//! every class read does (the owner's ruling "Reserve read class names"): the script cannot declare `AbortSignal` after
//! it, and a read while the script's own `AbortSignal` is visible is refused. A `const` may hold a class, and its
//! `Var` reads the same statics. `ClassOf` has no spelling (the model has no `typeof C`), so it is never annotated,
//! and it is not `NonNull`: no member takes a class, and nothing narrows to one.
//!
//! Revision History
//! - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) class reads, on the owner's rulings "Class handle", "DOM for now" and "Reserve read class names"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The class of `C`.
#[derive(Debug)]
pub struct ClassOf<C>(std::marker::PhantomData<fn() -> C>);

impl<C: crate::rust::instance_class::InstanceClass> crate::rust::seal::Seal for ClassOf<C> {}

impl<C: crate::rust::instance_class::InstanceClass> crate::rust::ty::Ty for ClassOf<C> {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    std::option::Option::None
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_class_has_no_spelling_so_it_is_never_annotated() {
    // Test: the class of `AbortSignal` reports no spelling, while `AbortSignal` itself has one.
    // Justification: `typeof AbortSignal` is not in the model; a class that claimed `AbortSignal` as its spelling
    // would annotate a parameter as an instance where a class is passed, a type TypeScript never checked.
    std::assert_eq!(
      <super::ClassOf<crate::rust::dom::core::abort_signal::AbortSignal> as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::None
    );
    std::assert!(
      <crate::rust::dom::core::abort_signal::AbortSignal as crate::rust::ty::Ty>::ts_type()
        .is_some()
    );
  }

  #[test]
  fn a_class_prints_its_name_and_a_static_prints_off_it_held_or_not()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: in a page, the class of `AbortSignal` calls its generated static `timeout(5000)` directly and through a
    // `const` that holds the class, printing `AbortSignal.timeout(5000)` and `Signals.timeout(5000)`.
    // Justification: the class read is the class's name and nothing else, and a static is one member call on it; a
    // held class is the same value under the script's name, so its static must print off that name.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let ms = b.number(5000.0);
        let class = b.class_of::<crate::rust::dom::core::abort_signal::AbortSignal>()?;
        let signal = class.timeout(&ms)?;
        b.constant("signal", &signal)?;
        let held = b.constant("Signals", &class)?;
        let again = held.timeout(&ms)?;
        b.constant("again", &again)?;
        std::result::Result::Ok(())
      },
    )?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(&module).ts(),
      "(function () {\n  const signal = AbortSignal.timeout(5000);\n  const Signals = AbortSignal;\n  const again = Signals.timeout(5000);\n})();\n"
    );
    std::result::Result::Ok(())
  }
}
