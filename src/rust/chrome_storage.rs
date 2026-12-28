//! `chrome.storage.local` in the typed layer, promise forms: what is read is JSON data, and what is written is a
//! `JsonText` value. `chrome.storage.onChanged` hands its listener the changes as JSON data too, with the area's name.
//!
//! Revision History
//! - 2026-12-05T02:11:44Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-05T02:48:53Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `local` is the impl's own `LOCAL_AREA`, not a host member const, so a free `local` keeps its meaning in the environment audit.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-10T13:33:14Z @AI(typewright-v1 G16-G17 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): `storage_on_changed`, `chrome.storage.onChanged.addListener(handler)` with a handler of the changes as JSON data and the area's name, and its spelling `ON_CHANGED`, appended LAST; the module doc names it; its tests, appended LAST.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `(chrome.storage.local.get(keys) as Promise<unknown>)`: a promise of the stored items, an object of JSON data by
  /// key.
  ///
  /// # Errors
  ///
  /// `Redeclared` while the script holds the name `chrome`.
  pub fn storage_get(
    &mut self,
    keys: &crate::rust::ex::Ex<
      's,
      crate::rust::ts_array::TsArray<crate::rust::ts_string::TsString>,
    >,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::json_value::JsonValue>>,
    crate::error::build_error::BuildError,
  > {
    let read: crate::rust::ex::Ex<'s, crate::rust::unknown::Unknown> = self.chrome_call(
      &[
        crate::domain::ts_module::host_member::STORAGE,
        Self::LOCAL_AREA,
        crate::domain::ts_module::host_member::GET,
      ],
      std::option::Option::Some(std::vec![keys.expr().clone()]),
      keys.refs(),
    )?;
    std::result::Result::Ok(crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::as_type(
        read.expr().clone(),
        crate::domain::ts_module::types::TsType::promise(
          crate::domain::ts_module::types::TsType::Unknown,
        ),
      ),
      keys.refs().to_vec(),
    ))
  }

  /// `chrome.storage.local.set((items as Record<string, unknown>))`: stores each property of `items`; rejects when
  /// it is not an object. TypeScript cannot know the shape of JSON data, so the TypeScript asserts the object the
  /// API takes; the Rust type is what holds `items` to JSON data.
  ///
  /// # Errors
  ///
  /// `Redeclared` while the script holds the name `chrome`.
  pub fn storage_set<T: crate::rust::json_text::JsonText>(
    &mut self,
    items: &crate::rust::ex::Ex<'s, T>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::ts_void::TsVoid>>,
    crate::error::build_error::BuildError,
  > {
    self.chrome_call(
      &[
        crate::domain::ts_module::host_member::STORAGE,
        Self::LOCAL_AREA,
        crate::domain::ts_module::host_member::SET,
      ],
      std::option::Option::Some(std::vec![crate::domain::ts_module::expr::Expr::as_type(
        items.expr().clone(),
        crate::domain::ts_module::types::TsType::record(
          crate::domain::ts_module::types::TsType::Unknown
        ),
      )]),
      items.refs(),
    )
  }

  /// `chrome.storage.local.remove(keys)`: removes the items at `keys`.
  ///
  /// # Errors
  ///
  /// `Redeclared` while the script holds the name `chrome`.
  pub fn storage_remove(
    &mut self,
    keys: &crate::rust::ex::Ex<
      's,
      crate::rust::ts_array::TsArray<crate::rust::ts_string::TsString>,
    >,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::ts_void::TsVoid>>,
    crate::error::build_error::BuildError,
  > {
    self.chrome_call(
      &[
        crate::domain::ts_module::host_member::STORAGE,
        Self::LOCAL_AREA,
        crate::domain::ts_module::host_member::REMOVE,
      ],
      std::option::Option::Some(std::vec![keys.expr().clone()]),
      keys.refs(),
    )
  }

  /// `local`, the storage area kept on this machine, read only as a member of `chrome.storage`. It is not a host
  /// member const: the environment audit judges every table spelling read as a free name, and a free `local` is an
  /// ordinary binding name in every environment.
  const LOCAL_AREA: &'static str = "local";

  /// `chrome.storage.onChanged.addListener(handler)`: `handler` runs after each change to any storage area, with the
  /// changes and the area's name.
  ///
  /// The changes are JSON data: an object with one `{ oldValue, newValue }` object per changed key, each member there
  /// only when the key had or has a value, and a stored value is always JSON data. They are spelled `unknown`, so the
  /// program narrows them (`json_field`, or the decoder door with `serde-trace`). The area's name (`'local'`, `'sync'`,
  /// `'session'` or `'managed'`) is a string. The handler is a function of exactly those two types returning nothing
  /// (`Block::void_arrow2`), which TypeScript accepts where `chrome` declares a narrower record and the four names.
  ///
  /// # Errors
  ///
  /// `Redeclared` while the script holds the name `chrome`; `OutOfScope` when the handler reads a declaration that
  /// is not in scope here.
  pub fn storage_on_changed(
    &mut self,
    handler: &crate::rust::ex::Ex<
      's,
      crate::rust::fn2::Fn2<
        crate::rust::json_value::JsonValue,
        crate::rust::ts_string::TsString,
        crate::rust::ts_void::TsVoid,
      >,
    >,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  > {
    self.chrome_call(
      &[
        crate::domain::ts_module::host_member::STORAGE,
        Self::ON_CHANGED,
        crate::domain::ts_module::host_member::ADD_LISTENER,
      ],
      std::option::Option::Some(std::vec![handler.expr().clone()]),
      handler.refs(),
    )
  }

  /// `onChanged`, the event of `chrome.storage` that fires for a change to any area, read only as a member of
  /// `chrome.storage`. It is not a host member const, as `LOCAL_AREA` is not: a free `onChanged` is an ordinary
  /// binding name in every environment.
  const ON_CHANGED: &'static str = "onChanged";
}

#[cfg(test)]
mod tests {
  #[test]
  fn on_changed_prints_the_listener_call_with_a_typed_handler_in_typescript_and_a_bare_one_in_javascript()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a handler of `changes` and `area` that writes the changes as JSON text, given to `storage_on_changed` and
    // run, prints `chrome.storage.onChanged.addListener((changes: unknown, area: string): void => { … });` in
    // TypeScript and the same call with `(changes, area) => { … }` in JavaScript.
    // Justification: the path, the event and `addListener` are the whole door: another member, another event or a
    // dropped handler would register nothing; and the annotations are what TypeScript checks against the browser's
    // declaration of the listener, the changes `unknown` so the program must narrow them.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let handler = b
          .void_arrow2::<crate::rust::json_value::JsonValue, crate::rust::ts_string::TsString, _>(
            ["changes", "area"],
            |b, changes, area| {
              let text = b.json_stringify(changes)?;
              b.constant("text", &text)?;
              b.constant("named", area).map(|_| ())
            },
          )?;
        let call = b.storage_on_changed(&handler)?;
        b.run(&call)
      },
    )?;
    let artifact = crate::domain::compile_native::compile_native(module.module());
    std::assert_eq!(
      artifact.ts(),
      "(function () {\n  chrome.storage.onChanged.addListener((changes: unknown, area: string): void => {\n    const text = JSON.stringify(changes);\n    const named = area;\n  });\n})();\n"
    );
    std::assert_eq!(
      artifact.js(),
      "(function () {\n  chrome.storage.onChanged.addListener((changes, area) => {\n    const text = JSON.stringify(changes);\n    const named = area;\n  });\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn on_changed_keeps_the_reads_of_its_handler() {
    // Test: a handler built in an `if` body that reads that body's `inner`, kept and given to `storage_on_changed`
    // after the body closed, is `OutOfScope` naming `inner`.
    // Justification: the call prints the handler, so it carries the handler's reads to the statement it reaches; a
    // call that dropped them would let a statement outside the body print a name it cannot see.
    let built = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let mut kept = std::option::Option::None;
        b.if_(&b.boolean(true), |inner| {
          let read = inner.constant("inner", &inner.string("x"))?;
          kept = std::option::Option::Some(inner.void_arrow2::<
            crate::rust::json_value::JsonValue,
            crate::rust::ts_string::TsString,
            _,
          >(["changes", "area"], |b, _, _| {
            b.constant("copy", &*read).map(|_| ())
          })?);
          std::result::Result::Ok(())
        })?;
        let call = b.storage_on_changed(&kept.expect("the body runs once"))?;
        b.run(&call)
      },
    );
    std::assert_eq!(
      built.err(),
      std::option::Option::Some(crate::error::build_error::BuildError::OutOfScope {
        ident: std::string::String::from("inner"),
      })
    );
  }
}
