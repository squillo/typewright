//! `ClassOf<C>`: the class of the DOM type `C` as a value, whose generated class reads are `C`'s statics.
//!
//! `Block::class_of::<C>()` gives one, printed as the class's name (`AbortSignal`), in a place that has the DOM. A
//! generated `impl Ex<'s, ClassOf<C>>` in `C`'s own file offers the statics of `C`'s constructor object, so
//! `b.class_of::<AbortSignal>()?.timeout(&ms)?` prints `AbortSignal.timeout(ms)`. Reading a class holds its name, as
//! every class read does (the owner's ruling "Reserve read class names"): the script cannot declare `AbortSignal` after
//! it, and a read while the script's own `AbortSignal` is visible is refused. A `const` may hold a class, and its
//! `Var` reads the same statics. `ClassOf` is spelled `typeof AbortSignal` (`TsType::TypeofClass`, the owner's ruling
//! "Spell all (Recommended)"), and the door that writes that annotation holds the class's name as its read does
//! (`Block::annotation`), so no declaration of the script's own can stand for the name the annotation queries. It is
//! not `NonNull`: no member takes a class, and nothing narrows to one.
//!
//! Revision History
//! - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) class reads, on the owner's rulings "Class handle", "DOM for now" and "Reserve read class names"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): spelled `typeof C` (`TsType::TypeofClass`, from the interface its class read names), and the door that writes it holds the name; the doc says so; the first test asserts the spelling in place of `None`, and two tests, appended last: an annotation holds the name, and so does a `const` of a foreign class's read.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): spelled `typeof C` from `C`'s `InstanceClass::interface`, which every class gives, in place of a match on its class read whose other arm answered `None`.
//! - 2026-12-23T02:52:29Z @AI(typewright-v1 0.2.0 Phase C C merged onto D, on the owner's rulings "Spell all (Recommended)" and "Yes, all of Phase C (Recommended)"): `a_constant_of_a_foreign_class_holds_its_name` declares its page global as D's `ForeignGlobal::<T, InPage>::value(name)`; no assertion changes.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: it is one when its class's instance type is, with that type's reach, since the audit reads a class query of a name as it reads the name.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// The class of `C`.
#[derive(Debug)]
pub struct ClassOf<C>(std::marker::PhantomData<fn() -> C>);

impl<C: crate::rust::instance_class::InstanceClass> crate::rust::seal::Seal for ClassOf<C> {}

impl<C: crate::rust::instance_class::InstanceClass> crate::rust::ty::Ty for ClassOf<C> {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(crate::rust::spelling::Spelling::plain(
      crate::domain::ts_module::types::TsType::TypeofClass(
        <C as crate::rust::instance_class::InstanceClass>::interface(),
      ),
    ))
  }
}

#[diagnostic::do_not_recommend]
impl<C: crate::rust::instance_class::InstanceClass + crate::rust::ambient::Ambient>
  crate::rust::ambient::Ambient for ClassOf<C>
{
  type Reach = <C as crate::rust::ambient::Ambient>::Reach;
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_class_is_spelled_as_the_query_of_its_name() {
    // Test: the class of `AbortSignal` is spelled `TypeofClass(AbortSignal)`, which prints `typeof AbortSignal`, while
    // `AbortSignal` itself is spelled as the instance type.
    // Justification: a class passed where an instance is annotated would be a type TypeScript never checked; the
    // query names the constructor object, statics and all, by the same interface its class read prints.
    let signal = crate::domain::ts_module::dom_interface::DomInterface::Lib(
      crate::domain::ts_module::lib_class::LibClass::AbortSignal,
    );
    std::assert_eq!(
      <super::ClassOf<crate::rust::dom::core::abort_signal::AbortSignal> as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::TypeofClass(signal))
    );
    std::assert_eq!(
      <crate::rust::dom::core::abort_signal::AbortSignal as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::Dom(signal))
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
      crate::domain::compile_native::compile_native(module.module()).ts(),
      "(function () {\n  const signal = AbortSignal.timeout(5000);\n  const Signals = AbortSignal;\n  const again = Signals.timeout(5000);\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn an_annotation_of_a_class_holds_its_name()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: in a page, a map of the class of `AbortSignal`, which reads no class, prints
    // `const classes: Map< string, typeof AbortSignal> = new Map();`, and a `const AbortSignal` after it is
    // `Redeclared`; in another, a `const AbortSignal` declared first makes the same map `Redeclared`, naming
    // `AbortSignal`.
    // Justification: `typeof AbortSignal` reads whatever `AbortSignal` the scope has, so a declaration of the script's
    // own would silently retarget the annotation to its own value (tsc reports nothing); the door that writes the query
    // holds the name as a class read does (the owner's ruling "Reserve read class names").
    type Signal = crate::rust::dom::core::abort_signal::AbortSignal;
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        b.map::<super::ClassOf<Signal>>("classes")?;
        let one = b.number(1.0);
        std::assert_eq!(
          b.constant("AbortSignal", &one).err(),
          std::option::Option::Some(crate::error::build_error::BuildError::Redeclared {
            ident: std::string::String::from("AbortSignal"),
          })
        );
        std::result::Result::Ok(())
      },
    )?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(module.module()).ts(),
      "(function () {\n  const classes: Map< string, typeof AbortSignal> = new Map();\n})();\n"
    );
    crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let one = b.number(1.0);
        b.constant("AbortSignal", &one)?;
        std::assert_eq!(
          b.map::<super::ClassOf<Signal>>("classes").err(),
          std::option::Option::Some(crate::error::build_error::BuildError::Redeclared {
            ident: std::string::String::from("AbortSignal"),
          })
        );
        std::result::Result::Ok(())
      },
    )?;
    std::result::Result::Ok(())
  }

  #[test]
  fn a_constant_of_a_foreign_class_holds_its_name()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a page global declared as the class of `AbortSignal` is read into a `const`, whose inferred type queries
    // `AbortSignal`; a `const AbortSignal` after it is `Redeclared`, and one declared first makes the `const` of the
    // read `Redeclared`, naming `AbortSignal`.
    // Justification: the audit projection annotates the `const` `typeof AbortSignal`, which reads whatever
    // `AbortSignal` the scope has; a foreign global's read reads no class, so the `const` holds the name itself.
    type Signal = crate::rust::dom::core::abort_signal::AbortSignal;
    let global = crate::rust::foreign_global::ForeignGlobal::<
      super::ClassOf<Signal>,
      crate::rust::in_page::InPage,
    >::value("Signals")?;
    let taken = std::option::Option::Some(crate::error::build_error::BuildError::Redeclared {
      ident: std::string::String::from("AbortSignal"),
    });
    crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let read = b.foreign_read(&global)?;
        b.constant("held", &read)?;
        let one = b.number(1.0);
        std::assert_eq!(b.constant("AbortSignal", &one).err(), taken);
        std::result::Result::Ok(())
      },
    )?;
    crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let one = b.number(1.0);
        b.constant("AbortSignal", &one)?;
        let read = b.foreign_read(&global)?;
        std::assert_eq!(b.constant("held", &read).err(), taken);
        std::result::Result::Ok(())
      },
    )?;
    std::result::Result::Ok(())
  }
}
