//! `Scope`: the open scopes of one typed script, and the checks every statement passes.
//!
//! A script owns one `Scope`. It allocates declaration ids, refuses a name that is already visible
//! (no re-declaration, no shadowing), and refuses a statement that reads a declaration whose scope
//! has closed. The root frame declares the seven ambient globals the typed scripts model: `document`,
//! `globalThis`, `Reflect`, `Function`, `Object`, `Map` and `Number`. They are declarations with ids, not
//! free names, so none can be re-declared or shadowed. A global the script reads by its name joins them on its
//! first read (`ambient`): a class (`instanceof C`, `C.timeout(..)`), `String` (`String(x)`), `Date` (`Date.now()`)
//! or, with `dom-core`, a generated global of lib.dom.d.ts (`innerWidth`). The read is refused while one of the
//! script's own declarations holds the name, and from then on the name cannot be declared either. The brand `'s`
//! ties every handle to this scope's script.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW.
//! - 2026-10-23T00:40:00Z @AI(typewright-v1 TW-4): the root frame declares `globalThis`, `Reflect` and
//!   `Function` as well as `document`.
//! - 2026-11-19T00:03:26Z @AI(typewright-v1 TW-11, record read, on the owner's ruling "Own-property guard"): the root frame declares
//!   `Object` as well (the guard reads `Object.prototype.hasOwnProperty`), last, with `object_ref`; the ambient
//!   test names it.
//! - 2026-11-19T02:26:37Z @AI(typewright-v1 TW-11, write contract, on the owner's rulings "All three" and "Annotated const"): the root
//!   frame declares `Map` as well (`Block::map` constructs one), last, with `map_ref`; the ambient test names it.
//! - 2026-11-19T02:34:36Z @AI(typewright-v1 TW-11, write contract, on the owner's ruling "Write only; reads guarded"): the root frame
//!   declares `Number` as well (the checked slot calls `Number.isInteger`), last, with `number_ref`; the ambient test
//!   names it.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) class reads and gated globals, on the owner's rulings "Reserve read class names" and "Read holds the name"): `ambients`, a field appended LAST, and `ambient`, appended LAST: a global read by its name (a class, a generated global) is declared in the root frame on its first read, and refused while the script's own declaration holds the name; their tests, appended LAST.
//! - 2026-11-28T21:05:19Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): Support consumer-declared globals and constant script URLs.
//! - 2026-11-28T22:21:01Z @AI(typewright-v1 TW-11 Unicode bindings, on the owner's ruling "A name enum per position"): validate declaration inputs once and reserve by spelling in every frame.
//! - 2026-11-29T17:29:11Z @AI(typewright-v1 FS, on the owner's ruling "we NEVER hardcord a vendor into typewright"): Reserve generator spellings after name resolution. Collect loader sources from committed reads.
//! - 2026-12-01T18:12:18Z @AI(typewright-v1 tour gap G8, on the owner's ruling "Build all three (Recommended)"): docs only: the module doc names `String` and `Date` among the globals `ambient` declares on their first read (`Block::string_of`, `Block::date_now`); no code changes.
//! - 2026-12-03T21:22:06Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Register checked data declarations in the current script.
//! - 2026-12-03T21:27:02Z @AI(typewright-v1 G7, on the owner's ruling "typewright$ prefix (Recommended)"): Reserve the helper namespace for generated bindings.
//! - 2026-12-03T23:17:40Z @AI(typewright-v1 02, on the owner's ruling "Check before insert (Recommended)"): Name the range operand from the next declaration id.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-09T03:30:58Z @AI(typewright-v1 ts-rs integration, on the owner's ruling "Build option A (Recommended)"): `shared`, appended last behind the `ts-rs` feature: the ts-rs bindings of a module script.
//! - 2026-12-10T13:41:20Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): `forwards`, a field appended last, and `at_top_level`, `open_forward`, `close_forward` and `undefined_forward`, appended last: the forward functions declared and not yet defined (`Block::forward`, `Block::define`), and whether a statement is written at the script's top level.
//! - 2026-12-12T18:24:57Z @AI(typewright-v1 0.2.0 Phase B, on the owner's ruling "Contracts only (Recommended)"): the `function` field and `function_ref` removed with `Block::if_unknown_function`, their one reader; the root frame still declares `Function`, so it stays an ambient name no script re-declares.

/// The open scopes of one typed script.
pub(crate) struct Scope<'s> {
  next: u32,
  frames: std::vec::Vec<crate::rust::frame::Frame>,
  document: crate::rust::var::Var<'s, crate::rust::document::Document>,
  global_this: crate::rust::var::Var<'s, crate::rust::global_this::GlobalThis>,
  reflect: crate::rust::decl_ref::DeclRef,
  object: crate::rust::decl_ref::DeclRef,
  map: crate::rust::decl_ref::DeclRef,
  number: crate::rust::decl_ref::DeclRef,
  /// The globals read by their names so far (a class, a generated global), each declared in the root frame by its
  /// first read.
  ambients: std::vec::Vec<crate::rust::decl_ref::DeclRef>,
  #[cfg(feature = "serde-trace")]
  pub(crate) data: crate::rust::serde_trace::data_registry::DataRegistry,
  pub(crate) foreign: std::vec::Vec<crate::domain::ts_module::decl::ForeignDecl>,
  pub(crate) environment: crate::domain::environment::target_environment::Environment,
  /// The ts-rs bindings a module script imports shared declarations from (`Script::module_iife`); `None` for a
  /// classic IIFE, which cannot import. Appended last.
  #[cfg(feature = "ts-rs")]
  pub(crate) shared: std::option::Option<crate::rust::serde_trace::ts_rs_bindings::TsRsBindings>,
  /// The forward functions declared (`Block::forward`) and not yet defined (`Block::define`), in declaration order.
  /// Appended last.
  forwards: std::vec::Vec<crate::rust::decl_ref::DeclRef>,
}

impl<'s> Scope<'s> {
  /// A scope whose root frame declares the ambient globals.
  pub(crate) fn new(
    environment: crate::domain::environment::target_environment::Environment,
  ) -> std::result::Result<Scope<'s>, crate::error::build_error::BuildError> {
    let document: crate::domain::js_literal::name::Name =
      crate::domain::js_literal::js_ident::JsIdent::new("document")?.into();
    let global_this: crate::domain::js_literal::name::Name =
      crate::domain::js_literal::js_ident::JsIdent::new("globalThis")?.into();
    let reflect: crate::domain::js_literal::name::Name =
      crate::domain::js_literal::js_ident::JsIdent::new("Reflect")?.into();
    let function: crate::domain::js_literal::name::Name =
      crate::domain::js_literal::js_ident::JsIdent::new("Function")?.into();
    let object: crate::domain::js_literal::name::Name =
      crate::domain::js_literal::js_ident::JsIdent::new("Object")?.into();
    let map: crate::domain::js_literal::name::Name =
      crate::domain::js_literal::js_ident::JsIdent::new("Map")?.into();
    let number: crate::domain::js_literal::name::Name =
      crate::domain::js_literal::js_ident::JsIdent::new("Number")?.into();
    let ids = [
      crate::rust::decl_id::DeclId::new(0),
      crate::rust::decl_id::DeclId::new(1),
      crate::rust::decl_id::DeclId::new(2),
      crate::rust::decl_id::DeclId::new(3),
      crate::rust::decl_id::DeclId::new(4),
      crate::rust::decl_id::DeclId::new(5),
      crate::rust::decl_id::DeclId::new(6),
    ];
    let mut root = crate::rust::frame::Frame::new();
    root.declare(ids[0], document.clone());
    root.declare(ids[1], global_this.clone());
    root.declare(ids[2], reflect.clone());
    root.declare(ids[3], function);
    root.declare(ids[4], object.clone());
    root.declare(ids[5], map.clone());
    root.declare(ids[6], number.clone());
    std::result::Result::Ok(Scope {
      next: 7,
      frames: std::vec![root],
      document: crate::rust::var::Var::declared(document, ids[0]),
      global_this: crate::rust::var::Var::declared(global_this, ids[1]),
      reflect: crate::rust::decl_ref::DeclRef::new(ids[2], reflect),
      object: crate::rust::decl_ref::DeclRef::new(ids[4], object),
      map: crate::rust::decl_ref::DeclRef::new(ids[5], map),
      number: crate::rust::decl_ref::DeclRef::new(ids[6], number),
      ambients: std::vec::Vec::new(),
      #[cfg(feature = "serde-trace")]
      data: Default::default(),
      foreign: std::vec::Vec::new(),
      environment,
      #[cfg(feature = "ts-rs")]
      shared: std::option::Option::None,
      forwards: std::vec::Vec::new(),
    })
  }

  /// The ambient `document`.
  pub(crate) fn document(&self) -> crate::rust::var::Var<'s, crate::rust::document::Document> {
    self.document.clone()
  }

  /// The ambient `globalThis`.
  pub(crate) fn global_this(
    &self,
  ) -> crate::rust::var::Var<'s, crate::rust::global_this::GlobalThis> {
    self.global_this.clone()
  }

  /// A use of the ambient `Reflect`.
  pub(crate) fn reflect_ref(&self) -> crate::rust::decl_ref::DeclRef {
    self.reflect.clone()
  }

  /// A use of the ambient `Object`.
  pub(crate) fn object_ref(&self) -> crate::rust::decl_ref::DeclRef {
    self.object.clone()
  }

  /// A use of the ambient `Map`.
  pub(crate) fn map_ref(&self) -> crate::rust::decl_ref::DeclRef {
    self.map.clone()
  }

  /// A use of the ambient `Number`.
  pub(crate) fn number_ref(&self) -> crate::rust::decl_ref::DeclRef {
    self.number.clone()
  }

  /// Opens a frame.
  pub(crate) fn push_frame(&mut self) {
    self.frames.push(crate::rust::frame::Frame::new());
  }

  /// Closes the innermost frame and returns what its statements read from outside it. The root
  /// frame is never closed.
  pub(crate) fn pop_frame(&mut self) -> std::vec::Vec<crate::rust::decl_ref::DeclRef> {
    if self.frames.len() < 2 {
      return std::vec::Vec::new();
    }
    match self.frames.pop() {
      std::option::Option::Some(frame) => frame.free_refs(),
      std::option::Option::None => std::vec::Vec::new(),
    }
  }

  /// Declares `candidate` in the innermost frame: refused when the name is invalid or already
  /// declared in ANY open frame.
  pub(crate) fn declare(
    &mut self,
    candidate: &(impl crate::rust::binding_name::BindingName + ?Sized),
  ) -> std::result::Result<
    (
      crate::domain::js_literal::name::Name,
      crate::rust::decl_id::DeclId,
    ),
    crate::error::build_error::BuildError,
  > {
    let name = candidate.checked()?;
    if crate::domain::js_literal::generator_name::GeneratorName::reserved(name.as_str()) {
      return Err(
        crate::error::ident_error::IdentError::GeneratorName {
          ident: name.as_str().to_owned(),
        }
        .into(),
      );
    }
    self.declare_resolved(name)
  }

  /// Install a validated author binding or a private temporary for a number guard or range operand.
  pub(crate) fn declare_resolved(
    &mut self,
    name: crate::domain::js_literal::name::Name,
  ) -> Result<
    (
      crate::domain::js_literal::name::Name,
      crate::rust::decl_id::DeclId,
    ),
    crate::error::build_error::BuildError,
  > {
    if self.frames.iter().any(|frame| frame.holds_name(&name)) {
      return std::result::Result::Err(crate::error::build_error::BuildError::Redeclared {
        ident: std::string::String::from(name.as_str()),
      });
    }
    let id = self.allocate();
    if let std::option::Option::Some(top) = self.frames.last_mut() {
      top.declare(id, name.clone());
    }
    std::result::Result::Ok((name, id))
  }

  /// A fresh narrowing alias in the innermost frame.
  pub(crate) fn alias(&mut self) -> crate::rust::decl_id::DeclId {
    let id = self.allocate();
    if let std::option::Option::Some(top) = self.frames.last_mut() {
      top.alias(id);
    }
    id
  }

  /// Refuses a read of a declaration whose frame has closed.
  pub(crate) fn check(
    &self,
    refs: &[crate::rust::decl_ref::DeclRef],
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    for used in refs {
      if !self.frames.iter().any(|frame| frame.holds_id(used.id())) {
        return std::result::Result::Err(crate::error::build_error::BuildError::OutOfScope {
          ident: std::string::String::from(used.name().as_str()),
        });
      }
    }
    std::result::Result::Ok(())
  }

  /// Records that the innermost frame's statements read `refs`.
  pub(crate) fn record_used(&mut self, refs: &[crate::rust::decl_ref::DeclRef]) {
    if let std::option::Option::Some(top) = self.frames.last_mut() {
      top.record_used(refs);
    }
  }

  /// The next declaration id.
  fn allocate(&mut self) -> crate::rust::decl_id::DeclId {
    let id = crate::rust::decl_id::DeclId::new(self.next);
    self.next = self.next.saturating_add(1);
    id
  }

  /// A read of the global `candidate` by its name: a class (`instanceof C`, `C.timeout(..)`, `C.NAME`) or a generated
  /// global of lib.dom.d.ts (`innerWidth`). Its first read declares it in the root frame, and every later read is that
  /// declaration, so once it is read the script cannot declare the name in any frame. Refused as `Redeclared` while
  /// one of the script's own declarations holds the name, since the name would then read that declaration and not
  /// the global.
  pub(crate) fn ambient(
    &mut self,
    candidate: &str,
  ) -> std::result::Result<crate::rust::decl_ref::DeclRef, crate::error::build_error::BuildError>
  {
    let name: crate::domain::js_literal::name::Name =
      crate::domain::js_literal::js_ident::JsIdent::new(candidate)?.into();
    if let std::option::Option::Some(global) =
      self.ambients.iter().find(|global| *global.name() == name)
    {
      return std::result::Result::Ok(global.clone());
    }
    if self.frames.iter().any(|frame| frame.holds_name(&name)) {
      return std::result::Result::Err(crate::error::build_error::BuildError::Redeclared {
        ident: std::string::String::from(candidate),
      });
    }
    let id = self.allocate();
    if let std::option::Option::Some(root) = self.frames.first_mut() {
      root.declare(id, name.clone());
    }
    let global = crate::rust::decl_ref::DeclRef::new(id, name);
    self.ambients.push(global.clone());
    std::result::Result::Ok(global)
  }

  /// The loader reads the root document. Its URL travels with that read through nested bodies.
  pub(crate) fn record_script_load(&mut self, url: &'static str) {
    let mut document = self.document.refs()[0].clone();
    document.script_url = Some(url);
    self.record_used(&[document]);
  }

  /// Only reads committed to the root body contribute a source to the policy.
  pub(crate) fn script_urls(&self) -> std::vec::Vec<&'static str> {
    self.frames[0].script_urls()
  }

  /// Whether the innermost frame is the root's: a statement written now is a statement of the script's own function
  /// body, its top level.
  pub(crate) fn at_top_level(&self) -> bool {
    self.frames.len() == 1
  }

  /// Records `forward` as a forward function declared and not yet defined.
  pub(crate) fn open_forward(&mut self, forward: crate::rust::decl_ref::DeclRef) {
    self.forwards.push(forward);
  }

  /// Records that the forward function `id` is defined.
  pub(crate) fn close_forward(&mut self, id: crate::rust::decl_id::DeclId) {
    self.forwards.retain(|open| open.id() != id);
  }

  /// The first forward function declared and not yet defined, if any.
  pub(crate) fn undefined_forward(&self) -> std::option::Option<&crate::rust::decl_ref::DeclRef> {
    self.forwards.first()
  }
}

#[cfg(feature = "dom-core")]
impl Scope<'_> {
  /// The next private range operand binding.
  pub(crate) fn range_temporary(&self) -> crate::domain::js_literal::js_ident::JsIdent {
    crate::domain::js_literal::js_ident::JsIdent::range_temporary(self.next)
  }
}

#[cfg(test)]
mod tests {
  fn script_scope<'s>() -> super::Scope<'s> {
    match super::Scope::new(crate::domain::environment::target_environment::Environment::Page) {
      std::result::Result::Ok(scope) => scope,
      std::result::Result::Err(refusal) => std::panic!("the root scope: {refusal}"),
    }
  }

  #[test]
  fn the_root_declares_the_seven_ambient_globals_and_nothing_else()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `document`, `globalThis`, `Reflect`, `Function`, `Object`, `Map` and `Number` are visible from
    // the start, so none can be re-declared; any other name can.
    // Justification: they are declarations with ids, not free names; shadowing one would print two
    // different bindings under one name.
    let mut scope = script_scope();
    for ambient in [
      "document",
      "globalThis",
      "Reflect",
      "Function",
      "Object",
      "Map",
      "Number",
    ] {
      std::assert_eq!(
        scope.declare(ambient),
        std::result::Result::Err(crate::error::build_error::BuildError::Redeclared {
          ident: std::string::String::from(ambient),
        })
      );
    }
    scope.declare("film")?;
    std::result::Result::Ok(())
  }

  #[test]
  fn a_name_in_an_open_outer_frame_cannot_be_redeclared_inside()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: an inner frame cannot declare a name an outer frame holds.
    // Justification: the no-shadowing rule is over every open frame.
    let mut scope = script_scope();
    scope.declare("x")?;
    scope.push_frame();
    std::assert_eq!(
      scope.declare("x"),
      std::result::Result::Err(crate::error::build_error::BuildError::Redeclared {
        ident: std::string::String::from("x"),
      })
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_closed_frame_takes_its_declarations_with_it()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a use of an inner declaration passes while its frame is open and is `OutOfScope` after
    // the frame closes; the name is free to declare again.
    // Justification: this is the whole scope rule.
    let mut scope = script_scope();
    scope.push_frame();
    let (name, id) = scope.declare("inner")?;
    let used = std::vec![crate::rust::decl_ref::DeclRef::new(id, name)];
    std::assert_eq!(scope.check(&used), std::result::Result::Ok(()));
    scope.pop_frame();
    std::assert_eq!(
      scope.check(&used),
      std::result::Result::Err(crate::error::build_error::BuildError::OutOfScope {
        ident: std::string::String::from("inner"),
      })
    );
    scope.declare("inner")?;
    std::result::Result::Ok(())
  }

  #[test]
  fn a_narrowing_alias_is_visible_only_in_its_frame()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: an alias made in an inner frame stops being visible when that frame closes.
    // Justification: a narrowing holds only inside the block that proved it.
    let mut scope = script_scope();
    let (name, _) = scope.declare("maybe")?;
    scope.push_frame();
    let alias = scope.alias();
    let used = std::vec![crate::rust::decl_ref::DeclRef::new(alias, name)];
    std::assert_eq!(scope.check(&used), std::result::Result::Ok(()));
    scope.pop_frame();
    std::assert!(scope.check(&used).is_err());
    std::result::Result::Ok(())
  }

  #[test]
  fn the_root_frame_is_never_closed() {
    // Test: popping with only the root open changes nothing and returns no refs.
    // Justification: a stray pop must not delete `document`.
    let mut scope = script_scope();
    std::assert!(scope.pop_frame().is_empty());
    std::assert!(scope.declare("document").is_err());
  }

  #[test]
  fn a_name_read_as_a_global_is_declared_by_its_first_read_and_is_the_same_declaration_after()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a read of `Element` inside an inner frame is the root read's declaration; that frame cannot declare
    // `Element`; after the frame closes the read is still in scope; and the root cannot declare `Element` either.
    // Justification: a global read by its name (a class, a generated global) is one binding wherever it is read, and
    // it lives in the root, so a read inside an arrow stays valid after the arrow's frame closes. A script declaration
    // of the name after a read would turn the read into a read of that declaration (the owner's rulings "Reserve read
    // class names" and "Read holds the name").
    let mut scope = script_scope();
    let first = scope.ambient("Element")?;
    scope.push_frame();
    let inner = scope.ambient("Element")?;
    std::assert_eq!(
      scope.declare("Element"),
      std::result::Result::Err(crate::error::build_error::BuildError::Redeclared {
        ident: std::string::String::from("Element"),
      })
    );
    scope.pop_frame();
    std::assert_eq!(first, inner);
    std::assert_eq!(scope.check(&[first]), std::result::Result::Ok(()));
    std::assert_eq!(
      scope.declare("Element"),
      std::result::Result::Err(crate::error::build_error::BuildError::Redeclared {
        ident: std::string::String::from("Element"),
      })
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_global_whose_name_the_script_holds_is_refused_and_one_it_released_is_not()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: with `origin` declared, reading the global `origin` is `Redeclared`; `inner`, declared in a frame that
    // has closed, reads as a global; and `document`, a root ambient, cannot be read through `ambient`.
    // Justification: a name the script's own declaration holds would read that declaration, not the global, so
    // printing it as the global would be a lie; a released name is free again, as `declare` treats it.
    let mut scope = script_scope();
    scope.declare("origin")?;
    std::assert_eq!(
      scope.ambient("origin").err(),
      std::option::Option::Some(crate::error::build_error::BuildError::Redeclared {
        ident: std::string::String::from("origin"),
      })
    );
    scope.push_frame();
    scope.declare("inner")?;
    scope.pop_frame();
    scope.ambient("inner")?;
    std::assert_eq!(
      scope.ambient("document").err(),
      std::option::Option::Some(crate::error::build_error::BuildError::Redeclared {
        ident: std::string::String::from("document"),
      })
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_checked_author_binding_still_reserves_generator_names() {
    // Test: use an already-formed model name at the author declaration boundary.
    // Justification: both forms of an author's input must respect the generator's reservation.
    let reserved = crate::domain::js_literal::generator_name::GeneratorName::ScriptPolicy;
    let name = crate::domain::js_literal::name::Name::from(
      crate::domain::js_literal::js_ident::JsIdent::generated(reserved),
    );
    let mut scope = script_scope();
    let from_text = scope.declare(name.as_str()).unwrap_err();
    std::assert_eq!(scope.declare(&name).unwrap_err(), from_text);
  }

  #[test]
  fn declaration_checks_the_resolved_spelling_before_allocating_an_id()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a consumer supplies harmless diagnostic text but resolves each generator-owned name.
    // Justification: every representation must get the same refusal without consuming a declaration id.
    struct Candidate(crate::domain::js_literal::name::Name);
    impl crate::rust::binding_name::BindingName for Candidate {
      fn text(&self) -> &str {
        "label"
      }

      fn checked(
        &self,
      ) -> Result<crate::domain::js_literal::name::Name, crate::error::ident_error::IdentError>
      {
        Ok(self.0.clone())
      }
    }

    type Generator = crate::domain::js_literal::generator_name::GeneratorName;
    let mut scope = script_scope();
    for reserved in [
      Generator::Html,
      Generator::ScriptPolicy,
      Generator::ScriptElement,
    ] {
      let name = crate::domain::js_literal::js_ident::JsIdent::generated(reserved);
      let refusal = crate::error::ident_error::IdentError::GeneratorName {
        ident: name.as_str().to_owned(),
      };
      std::assert_eq!(scope.declare(&Candidate(name.into())), Err(refusal.into()));
    }
    std::assert_eq!(
      scope.declare("label")?.1,
      script_scope().declare("label")?.1
    );
    Ok(())
  }
}
