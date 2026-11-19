//! `Scope`: the open scopes of one typed script, and the checks every statement passes.
//!
//! A script owns one `Scope`. It allocates declaration ids, refuses a name that is already visible
//! (no re-declaration, no shadowing), and refuses a statement that reads a declaration whose scope
//! has closed. The root frame declares the seven ambient globals the typed scripts model: `document`,
//! `globalThis`, `Reflect`, `Function`, `Object`, `Map` and `Number`. They are declarations with ids, not
//! free names, so none can be re-declared or shadowed. The brand `'s` ties every handle to this scope's script.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): NEW.
//! - 2026-10-23T00:40:00Z @AI(PRD-875-EXT TW-4): the root frame declares `globalThis`, `Reflect` and
//!   `Function` as well as `document`.
//! - 2026-11-19T00:03:26Z @AI(PRD-875-EXT TW-11, record read, on Scott's ruling "Own-property guard"): the root frame declares
//!   `Object` as well (the guard reads `Object.prototype.hasOwnProperty`), last, with `object_ref`; the ambient
//!   test names it.
//! - 2026-11-19T02:26:37Z @AI(PRD-875-EXT TW-11, write contract, on Scott's rulings "All three" and "Annotated const"): the root
//!   frame declares `Map` as well (`Block::map` constructs one), last, with `map_ref`; the ambient test names it.
//! - 2026-11-19T02:34:36Z @AI(PRD-875-EXT TW-11, write contract, on Scott's ruling "Write only; reads guarded"): the root frame
//!   declares `Number` as well (the checked slot calls `Number.isInteger`), last, with `number_ref`; the ambient test
//!   names it.

/// The open scopes of one typed script.
pub(crate) struct Scope<'s> {
  next: u32,
  frames: std::vec::Vec<crate::domain::typed::frame::Frame>,
  document: crate::domain::typed::var::Var<'s, crate::domain::typed::document::Document>,
  global_this: crate::domain::typed::var::Var<'s, crate::domain::typed::global_this::GlobalThis>,
  reflect: crate::domain::typed::decl_ref::DeclRef,
  function: crate::domain::typed::decl_ref::DeclRef,
  object: crate::domain::typed::decl_ref::DeclRef,
  map: crate::domain::typed::decl_ref::DeclRef,
  number: crate::domain::typed::decl_ref::DeclRef,
}

impl<'s> Scope<'s> {
  /// A scope whose root frame declares the ambient globals.
  pub(crate) fn new() -> std::result::Result<Scope<'s>, crate::error::build_error::BuildError> {
    let document = crate::domain::js_literal::js_ident::JsIdent::new("document")?;
    let global_this = crate::domain::js_literal::js_ident::JsIdent::new("globalThis")?;
    let reflect = crate::domain::js_literal::js_ident::JsIdent::new("Reflect")?;
    let function = crate::domain::js_literal::js_ident::JsIdent::new("Function")?;
    let object = crate::domain::js_literal::js_ident::JsIdent::new("Object")?;
    let map = crate::domain::js_literal::js_ident::JsIdent::new("Map")?;
    let number = crate::domain::js_literal::js_ident::JsIdent::new("Number")?;
    let ids = [
      crate::domain::typed::decl_id::DeclId::new(0),
      crate::domain::typed::decl_id::DeclId::new(1),
      crate::domain::typed::decl_id::DeclId::new(2),
      crate::domain::typed::decl_id::DeclId::new(3),
      crate::domain::typed::decl_id::DeclId::new(4),
      crate::domain::typed::decl_id::DeclId::new(5),
      crate::domain::typed::decl_id::DeclId::new(6),
    ];
    let mut root = crate::domain::typed::frame::Frame::new();
    root.declare(ids[0], document.clone());
    root.declare(ids[1], global_this.clone());
    root.declare(ids[2], reflect.clone());
    root.declare(ids[3], function.clone());
    root.declare(ids[4], object.clone());
    root.declare(ids[5], map.clone());
    root.declare(ids[6], number.clone());
    std::result::Result::Ok(Scope {
      next: 7,
      frames: std::vec![root],
      document: crate::domain::typed::var::Var::declared(document, ids[0]),
      global_this: crate::domain::typed::var::Var::declared(global_this, ids[1]),
      reflect: crate::domain::typed::decl_ref::DeclRef::new(ids[2], reflect),
      function: crate::domain::typed::decl_ref::DeclRef::new(ids[3], function),
      object: crate::domain::typed::decl_ref::DeclRef::new(ids[4], object),
      map: crate::domain::typed::decl_ref::DeclRef::new(ids[5], map),
      number: crate::domain::typed::decl_ref::DeclRef::new(ids[6], number),
    })
  }

  /// The ambient `document`.
  pub(crate) fn document(
    &self,
  ) -> crate::domain::typed::var::Var<'s, crate::domain::typed::document::Document> {
    self.document.clone()
  }

  /// The ambient `globalThis`.
  pub(crate) fn global_this(
    &self,
  ) -> crate::domain::typed::var::Var<'s, crate::domain::typed::global_this::GlobalThis> {
    self.global_this.clone()
  }

  /// A use of the ambient `Reflect`.
  pub(crate) fn reflect_ref(&self) -> crate::domain::typed::decl_ref::DeclRef {
    self.reflect.clone()
  }

  /// A use of the ambient `Function`.
  pub(crate) fn function_ref(&self) -> crate::domain::typed::decl_ref::DeclRef {
    self.function.clone()
  }

  /// A use of the ambient `Object`.
  pub(crate) fn object_ref(&self) -> crate::domain::typed::decl_ref::DeclRef {
    self.object.clone()
  }

  /// A use of the ambient `Map`.
  pub(crate) fn map_ref(&self) -> crate::domain::typed::decl_ref::DeclRef {
    self.map.clone()
  }

  /// A use of the ambient `Number`.
  pub(crate) fn number_ref(&self) -> crate::domain::typed::decl_ref::DeclRef {
    self.number.clone()
  }

  /// Opens a frame.
  pub(crate) fn push_frame(&mut self) {
    self.frames.push(crate::domain::typed::frame::Frame::new());
  }

  /// Closes the innermost frame and returns what its statements read from outside it. The root
  /// frame is never closed.
  pub(crate) fn pop_frame(&mut self) -> std::vec::Vec<crate::domain::typed::decl_ref::DeclRef> {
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
    candidate: &str,
  ) -> std::result::Result<
    (
      crate::domain::js_literal::js_ident::JsIdent,
      crate::domain::typed::decl_id::DeclId,
    ),
    crate::error::build_error::BuildError,
  > {
    let name = crate::domain::js_literal::js_ident::JsIdent::new(candidate)?;
    if self.frames.iter().any(|frame| frame.holds_name(&name)) {
      return std::result::Result::Err(crate::error::build_error::BuildError::Redeclared {
        ident: std::string::String::from(candidate),
      });
    }
    let id = self.allocate();
    if let std::option::Option::Some(top) = self.frames.last_mut() {
      top.declare(id, name.clone());
    }
    std::result::Result::Ok((name, id))
  }

  /// A fresh narrowing alias in the innermost frame.
  pub(crate) fn alias(&mut self) -> crate::domain::typed::decl_id::DeclId {
    let id = self.allocate();
    if let std::option::Option::Some(top) = self.frames.last_mut() {
      top.alias(id);
    }
    id
  }

  /// Refuses a read of a declaration whose frame has closed.
  pub(crate) fn check(
    &self,
    refs: &[crate::domain::typed::decl_ref::DeclRef],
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
  pub(crate) fn record_used(&mut self, refs: &[crate::domain::typed::decl_ref::DeclRef]) {
    if let std::option::Option::Some(top) = self.frames.last_mut() {
      top.record_used(refs);
    }
  }

  /// The next declaration id.
  fn allocate(&mut self) -> crate::domain::typed::decl_id::DeclId {
    let id = crate::domain::typed::decl_id::DeclId::new(self.next);
    self.next = self.next.saturating_add(1);
    id
  }
}

#[cfg(test)]
mod tests {
  fn script_scope<'s>() -> super::Scope<'s> {
    match super::Scope::new() {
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
    let used = std::vec![crate::domain::typed::decl_ref::DeclRef::new(id, name)];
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
    let used = std::vec![crate::domain::typed::decl_ref::DeclRef::new(alias, name)];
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
}
