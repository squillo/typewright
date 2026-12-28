//! `Dictionary<'s, D>`: a value of the DOM dictionary `D` being built, in script `'s`.
//!
//! A generated dictionary's `new` takes its required members and gives one of these. Each optional member, its
//! ancestors' too, has a generated setter that sets it and gives the dictionary back, and `build` gives the
//! `Ex<'s, D>`: an object literal of the members set (the owner's ruling "Plan's builder"). The literal lists them in
//! `D`'s declaration order, ancestors' first, whatever order they were set in. A member set again keeps its place and
//! takes the new value, with the new value's reads only. The members and their places come from the generated code,
//! so only it can start or extend one. It is compiled with `dom-core`, which every `dom-*` area turns on, because
//! only the generated dictionaries build one.
//!
//! Revision History
//! - 2026-11-23T06:51:45Z @AI(typewright-v1 TW-7 (c) dictionaries, piece 2, on the owner's ruling "Plan's builder"): NEW.
//! - 2026-11-29T17:34:37Z @AI(typewright-v1 FD, on the owner's ruling "as D at construction (Recommended)"): carry the generated lib type on the checked object.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// A value of the dictionary `D` being built: the members set so far, by their place in `D`'s declaration order.
pub struct Dictionary<'s, D: crate::rust::ty::Ty> {
  members: std::collections::BTreeMap<
    usize,
    (
      &'static str,
      crate::domain::ts_module::expr::Expr,
      std::vec::Vec<crate::rust::decl_ref::DeclRef>,
    ),
  >,
  brand: std::marker::PhantomData<fn(&'s ()) -> &'s ()>,
  kind: std::marker::PhantomData<fn(D) -> D>,
}

impl<'s, D: crate::rust::ty::Ty> Dictionary<'s, D> {
  /// A dictionary with no member set; only a generated `new` calls this.
  pub(crate) fn empty() -> Dictionary<'s, D> {
    Dictionary {
      members: std::collections::BTreeMap::new(),
      brand: std::marker::PhantomData,
      kind: std::marker::PhantomData,
    }
  }

  /// The member `key`, at `place` in `D`'s declaration order, set to `value` in place of any value it had; only the
  /// generated dictionaries call this, each with its own members.
  pub(crate) fn member<T: crate::rust::ty::Ty>(
    mut self,
    place: usize,
    key: &'static str,
    value: &crate::rust::ex::Ex<'s, T>,
  ) -> Dictionary<'s, D> {
    self
      .members
      .insert(place, (key, value.expr().clone(), value.refs().to_vec()));
    self
  }

  /// `({ key: value, … } as D)`: the members set, in declaration order. The lib type keeps omitted
  /// optional members readable. The value reads what its members read.
  ///
  /// # Errors
  ///
  /// `BuildError::Print` when a key is `__proto__`, which an object literal cannot hold as a property
  /// (`Expr::object`); no dictionary of lib.dom has one.
  pub fn build(
    self,
  ) -> std::result::Result<crate::rust::ex::Ex<'s, D>, crate::error::build_error::BuildError> {
    let mut entries = std::vec::Vec::with_capacity(self.members.len());
    let mut refs = std::vec::Vec::new();
    for (key, expr, reads) in self.members.into_values() {
      entries.push((key, expr));
      refs.extend(reads);
    }
    let object = crate::domain::ts_module::expr::Expr::object(entries)?;
    let value = match D::ts_type() {
      std::option::Option::Some(ty @ crate::domain::ts_module::types::TsType::Lib(_)) => {
        crate::domain::ts_module::expr::Expr::as_type(object, ty)
      }
      _ => object,
    };
    std::result::Result::Ok(crate::rust::ex::Ex::from_parts(value, refs))
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_literal_keeps_declaration_order_and_a_member_set_again_keeps_only_its_new_value_and_reads()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: members set at places 2, 0 and then 2 again print as `{ a: 1, c: 3 }`: place order, not set order,
    // and the last value at place 2. The first value at place 2 read the constant `x` and the built value reads
    // nothing; a dictionary that keeps `x` reads it once.
    // Justification: an object literal that followed the order of the calls would print one dictionary in many
    // ways; a replaced value's reads left behind would make the scope check refuse a use the printed text does not
    // make.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let x = b.constant("x", &b.number(2.0))?;
        let replaced = super::Dictionary::<'_, crate::rust::ts_string::TsString>::empty()
          .member(2, "c", &*x)
          .member(0, "a", &b.number(1.0))
          .member(2, "c", &b.number(3.0))
          .build()?;
        std::assert!(replaced.refs().is_empty(), "{replaced:?}");
        b.constant("replaced", &replaced)?;
        let kept = super::Dictionary::<'_, crate::rust::ts_string::TsString>::empty()
          .member(1, "b", &*x)
          .build()?;
        std::assert_eq!(kept.refs().len(), 1, "{kept:?}");
        b.constant("kept", &kept)?;
        std::result::Result::Ok(())
      },
    )?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(module.module()).js(),
      "(function () {\n  const x = 2;\n  const replaced = { a: 1, c: 3 };\n  const kept = { b: x };\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_proto_key_is_refused_as_the_object_literal_refuses_it()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a dictionary whose second member is keyed `__proto__` does not build; the refusal is
    // `PrintError::ProtoKey` naming entry 1.
    // Justification: `build` makes its literal through `Expr::object`, the one place an object entry is checked,
    // so a key that would set the prototype instead of a property can never be printed.
    crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let built = super::Dictionary::<'_, crate::rust::ts_string::TsString>::empty()
          .member(0, "a", &b.number(1.0))
          .member(1, "__proto__", &b.number(2.0))
          .build();
        std::assert!(
          std::matches!(
            built,
            std::result::Result::Err(crate::error::build_error::BuildError::Print(
              crate::error::print_error::PrintError::ProtoKey { entry: 1 }
            ))
          ),
          "{built:?}"
        );
        std::result::Result::Ok(())
      },
    )?;
    std::result::Result::Ok(())
  }
}
