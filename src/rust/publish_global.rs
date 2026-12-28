//! `Block::publish_global`: a listed hook contract's entries published on `globalThis`, once, under its global.
//!
//! Revision History
//! - 2026-12-28T04:34:23Z @AI(typewright-v1 0.2.0 overlay publish door, on the owner's ruling "Publish over hooks (Recommended)"): NEW. A sibling of `Block::export_hooks` over the same sealed `hook_contract!` and `hook_entry!`: the
//!   contract lists its entries (`const ENTRIES`), and each is written once.

impl<'s, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, '_, R, At>
{
  /// `if (typeof Reflect.getOwnPropertyDescriptor(globalThis, "GLOBAL") === "undefined") { install;
  /// Reflect.set(globalThis, "GLOBAL", { entry: value, … }); }`: publishes contract `C`'s entries on `globalThis`
  /// unless this world's global already has its own property of that name. `install` builds in the `if`'s own scope,
  /// and writes every entry `C` lists exactly once, each a function of its own marker; the object lists them in the
  /// order `const ENTRIES` does.
  ///
  /// The test reads an own property only. A page element whose `id` or `name` is the global is reachable as
  /// `globalThis.GLOBAL` through `Window`'s named properties, which sit on the prototype chain, so it is never an own
  /// property and never reads as the published entries. Running the script again publishes nothing.
  ///
  /// ```
  /// /// The overlay's entries, published on `globalThis`.
  /// pub struct Overlay;
  ///
  /// /// `present()`.
  /// pub struct Present;
  ///
  /// typewright::hook_contract! {
  ///   impl HookContract for Overlay {
  ///     const GLOBAL = "overlay";
  ///     const ENTRIES = [Present];
  ///   }
  /// }
  ///
  /// typewright::hook_entry! {
  ///   impl HookEntry for Present {
  ///     type Contract = Overlay;
  ///     type Signature = typewright::rust::fn0::Fn0<typewright::rust::ts_void::TsVoid>;
  ///     const NAME = "present";
  ///   }
  /// }
  ///
  /// let program = typewright::rust::script::Script::iife(
  ///   typewright::rust::script_kind::ScriptKind::Classic,
  ///   typewright::rust::print_style::PrintStyle::SingleQuote,
  ///   |b| {
  ///     b.publish_global::<Overlay, _>(|b, entries| {
  ///       let present = b.void_arrow(|_| std::result::Result::Ok(()))?;
  ///       let present = b.constant("present", &present)?;
  ///       entries.set::<Present>(&present);
  ///       std::result::Result::Ok(())
  ///     })
  ///   },
  /// )?;
  /// std::assert!(program.ts().contains(
  ///   "if (typeof Reflect.getOwnPropertyDescriptor(globalThis, 'overlay') === 'undefined') {"
  /// ));
  /// std::assert!(program.ts().contains("Reflect.set(globalThis, 'overlay', { present: present });"));
  /// # std::result::Result::<(), typewright::error::build_error::BuildError>::Ok(())
  /// ```
  ///
  /// # Errors
  ///
  /// `PublishedEntries` when an entry `C` lists is written twice or never; what `install` refuses; `OutOfScope` when a
  /// value reads a closed declaration.
  pub fn publish_global<C, F>(
    &mut self,
    install: F,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>
  where
    C: crate::rust::listed_hooks::ListedHooks,
    F: FnOnce(
      &mut crate::rust::block::Block<'s, '_, R, At>,
      &mut crate::rust::global_writes::GlobalWrites<'s, C>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    type Expr = crate::domain::ts_module::expr::Expr;
    const { std::assert!(crate::rust::valid_hook_name::valid_hook_name(C::GLOBAL)) };
    let this = self.global_this();
    let reflect = self.scope.reflect_ref();
    let (consequent, free) = self.framed(|me| {
      let mut inner = me.child::<R>();
      let mut writes = crate::rust::global_writes::GlobalWrites::<'s, C>::new();
      install(&mut inner, &mut writes)?;
      let (writes, refs) = writes.into_parts();
      // `set` takes only the entries `C` lists, whose names are distinct, so each listed name once is every write.
      let once = C::ENTRIES
        .iter()
        .all(|listed| writes.iter().filter(|(name, _)| name == listed).count() == 1);
      if !once {
        return std::result::Result::Err(crate::error::build_error::BuildError::PublishedEntries {
          listed: C::ENTRIES.join(", "),
          written: writes
            .iter()
            .map(|(name, _)| *name)
            .collect::<std::vec::Vec<_>>()
            .join(", "),
        });
      }
      let entries = C::ENTRIES
        .iter()
        .filter_map(|listed| {
          writes
            .iter()
            .find(|(name, _)| name == listed)
            .map(|(name, value)| {
              crate::domain::ts_module::object_property::ObjectProperty::Named(
                crate::domain::ts_module::object_entry::ObjectEntry::checked(name, value.clone()),
              )
            })
        })
        .collect();
      let set = Expr::method_call(
        Expr::ident(reflect.name().clone()),
        crate::domain::ts_module::member_name::MemberName::fixed(
          crate::domain::ts_module::host_member::SET,
        ),
        std::vec![
          this.expr().clone(),
          Expr::string(C::GLOBAL),
          Expr::Object(entries)
        ],
      );
      let reads = [std::slice::from_ref(&reflect), this.refs(), &refs].concat();
      inner.push(
        crate::domain::ts_module::stmt::Stmt::Expression(set),
        &reads,
      )?;
      std::result::Result::Ok(inner.into_stmts())
    })?;
    let own = Expr::method_call(
      Expr::ident(reflect.name().clone()),
      crate::domain::ts_module::member_name::MemberName::fixed(
        crate::domain::ts_module::host_member::REFLECT_GET_OWN_PROPERTY_DESCRIPTOR,
      ),
      std::vec![this.expr().clone(), Expr::string(C::GLOBAL)],
    );
    let test = Expr::binary(
      crate::domain::ts_module::binary_op::BinaryOp::StrictEquals,
      Expr::type_of(own),
      Expr::string("undefined"),
    );
    let reads = [std::slice::from_ref(&reflect), this.refs(), &free].concat();
    self.push(
      crate::domain::ts_module::stmt::Stmt::If {
        test,
        consequent,
        alternate: std::option::Option::None,
      },
      &reads,
    )
  }
}

#[cfg(test)]
mod tests {
  type Text = crate::rust::ts_string::TsString;
  type Void = crate::rust::ts_void::TsVoid;
  type Built =
    std::result::Result<crate::rust::program::Program, crate::error::build_error::BuildError>;
  type Writes = for<'s> fn(
    &mut crate::rust::global_writes::GlobalWrites<'s, Overlay>,
    &crate::rust::ex::Ex<'s, crate::rust::fn1::Fn1<Text, Void>>,
    &crate::rust::ex::Ex<'s, crate::rust::fn0::Fn0<Void>>,
  );

  /// The overlay's entries, published under `overlay`.
  struct Overlay;

  /// `present(text)`.
  struct Present;

  /// `restore()`.
  struct Restore;

  crate::hook_contract! {
    impl HookContract for Overlay {
      const GLOBAL = "overlay";
      const ENTRIES = [Present, Restore];
    }
  }

  crate::hook_entry! {
    impl HookEntry for Present {
      type Contract = Overlay;
      type Signature = crate::rust::fn1::Fn1<Text, Void>;
      const NAME = "present";
    }
  }

  crate::hook_entry! {
    impl HookEntry for Restore {
      type Contract = Overlay;
      type Signature = crate::rust::fn0::Fn0<Void>;
      const NAME = "restore";
    }
  }

  /// The classic script whose body publishes what `writes` writes, after two declared functions.
  fn published(writes: Writes) -> Built {
    crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        b.publish_global::<Overlay, _>(|b, entries| {
          let present = b.void_arrow1::<Text, _>("text", |_, _| std::result::Result::Ok(()))?;
          let present = b.constant("present", &present)?;
          let restore = b.void_arrow(|_| std::result::Result::Ok(()))?;
          let restore = b.constant("restore", &restore)?;
          writes(entries, &present, &restore);
          std::result::Result::Ok(())
        })
      },
    )
  }

  #[test]
  fn the_entries_are_published_in_the_listed_order_inside_the_own_property_test()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: entries written in the other order publish in the order `const ENTRIES` lists them, in one object set
    // on `globalThis` under the contract's global, after the install's declarations and inside the test of an own
    // property of that name; the JavaScript erases only the annotations.
    // Justification: the receiver reads the object the contract describes; an install outside the test would run
    // twice, a test of `globalThis.overlay` would read a page element of that name, and a lost entry breaks the
    // receiver.
    let program = published(|entries, present, restore| {
      entries.set::<Restore>(restore);
      entries.set::<Present>(present);
    })?;
    std::assert_eq!(
      program.ts(),
      "(function () {\n  if (typeof Reflect.getOwnPropertyDescriptor(globalThis, 'overlay') === 'undefined') {\n    const present = (text: string): void => {};\n    const restore = (): void => {};\n    Reflect.set(globalThis, 'overlay', { present: present, restore: restore });\n  }\n})();\n"
    );
    std::assert_eq!(
      program.js(),
      "(function () {\n  if (typeof Reflect.getOwnPropertyDescriptor(globalThis, 'overlay') === 'undefined') {\n    const present = (text) => {};\n    const restore = () => {};\n    Reflect.set(globalThis, 'overlay', { present: present, restore: restore });\n  }\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn an_entry_written_twice_or_never_is_refused_with_both_lists() {
    // Test: writing `present` twice and `restore` never, and writing `present` alone, each refuse with
    // `PublishedEntries`, quoting the listed names and the names written, in order.
    // Justification: an entry written twice is a lost write, and one never written is a call the receiver makes
    // into nothing; both are refused before anything prints.
    std::assert_eq!(
      published(|entries, present, _| {
        entries.set::<Present>(present);
        entries.set::<Present>(present);
      }),
      std::result::Result::Err(crate::error::build_error::BuildError::PublishedEntries {
        listed: std::string::String::from("present, restore"),
        written: std::string::String::from("present, present"),
      })
    );
    std::assert_eq!(
      published(|entries, present, _| entries.set::<Present>(present)),
      std::result::Result::Err(crate::error::build_error::BuildError::PublishedEntries {
        listed: std::string::String::from("present, restore"),
        written: std::string::String::from("present"),
      })
    );
  }

  #[test]
  fn what_the_install_declares_closes_with_the_test() {
    // Test: a function the install declares, read after `publish_global` at the script's root, is `OutOfScope`.
    // Justification: the install runs only when nothing is published yet, so its declarations exist only in the
    // `if`; a read after it would be a ReferenceError on a second run.
    let built = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let mut kept = std::option::Option::None;
        b.publish_global::<Overlay, _>(|b, entries| {
          let present = b.void_arrow1::<Text, _>("text", |_, _| std::result::Result::Ok(()))?;
          let present = b.constant("present", &present)?;
          let restore = b.void_arrow(|_| std::result::Result::Ok(()))?;
          let restore = b.constant("restore", &restore)?;
          entries.set::<Present>(&present);
          entries.set::<Restore>(&restore);
          kept = std::option::Option::Some(restore);
          std::result::Result::Ok(())
        })?;
        match kept {
          std::option::Option::Some(restore) => b.run(&restore.call0()),
          std::option::Option::None => std::result::Result::Ok(()),
        }
      },
    );
    std::assert!(
      std::matches!(
        built,
        std::result::Result::Err(crate::error::build_error::BuildError::OutOfScope { .. })
      ),
      "{built:?}"
    );
  }
}
