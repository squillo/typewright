//! `Block::shadow_host` and `Block::mount_on_root`: a `div` with a closed shadow root, put under
//! `document.documentElement` (the owner's ruling "Shadow host door (Recommended)", for a content script's overlay).
//!
//! `shadow_host` prints `const host = document.createElement('div');` and
//! `const root = host.attachShadow({ mode: 'closed' });`: the div is fresh, so the attach cannot throw, and the root is
//! closed, so the page cannot reach it through `host.shadowRoot`. The root is a parent of the node doors
//! (`Block::insert_node_before`, `Block::insert_node_at_end`), which admit text and the elements the script built
//! from the closed `Insertable` list. `mount_on_root` prints `document.documentElement.insertBefore(host, null);`:
//! the host becomes the document element's last child, or moves there again when the page has moved or removed it.
//! It takes a `ShadowHost` only, never another element, since the HTML content model gives `html` no children but
//! `head` and `body`, and a host's own content lives in its root.
//!
//! Revision History
//! - 2026-12-27T23:11:26Z @AI(typewright-v1 0.2.0 overlay shadow host, on the owner's rulings "Update typewright" and "Shadow host door (Recommended)"): NEW.
//! - 2026-12-28T01:56:47Z @AI(typewright-v1 0.2.0 Phase D door, rebased onto the overlay shadow host, on the owner's ruling "Opaque output (Recommended)"): `Script::iife` and `Script::content_script_iife` give a `Program`, so the tests compile `module.module()`.

impl<'s, R: crate::rust::ty::Ty, At: crate::rust::has::Has<crate::rust::dom::Dom>>
  crate::rust::block::Block<'s, '_, R, At>
{
  /// `const host = document.createElement('div');` and `const root = host.attachShadow({ mode: 'closed' });`: a new
  /// `div` and its closed shadow root, held under the two names.
  ///
  /// # Errors
  ///
  /// `Redeclared` when `host` or `root` is taken.
  pub fn shadow_host(
    &mut self,
    host: &(impl crate::rust::binding_name::BindingName + ?Sized),
    root: &(impl crate::rust::binding_name::BindingName + ?Sized),
  ) -> std::result::Result<
    (
      crate::rust::var::Var<'s, crate::rust::shadow_host::ShadowHost>,
      crate::rust::var::Var<'s, crate::rust::closed_shadow_root::ClosedShadowRoot>,
    ),
    crate::error::build_error::BuildError,
  > {
    let made = crate::rust::dom::core::document::DocumentMembers::create_element(
      &*self.document(),
      crate::rust::dom::tags::DivTag,
    )?;
    let host = self.constant(
      host,
      &crate::rust::ex::Ex::<crate::rust::shadow_host::ShadowHost>::from_parts(
        made.expr().clone(),
        made.refs().to_vec(),
      ),
    )?;
    let mode = self.literal(crate::rust::dom::core::shadow_root_mode::ShadowRootMode::Closed);
    let init = crate::rust::dom::core::shadow_root_init::ShadowRootInit::new(&mode).build()?;
    let attached =
      crate::rust::dom::core::element::ElementMembers::attach_shadow(&host.element(), &init)?;
    let root = self.constant(
      root,
      &crate::rust::ex::Ex::<crate::rust::closed_shadow_root::ClosedShadowRoot>::from_parts(
        attached.expr().clone(),
        attached.refs().to_vec(),
      ),
    )?;
    std::result::Result::Ok((host, root))
  }

  /// `document.documentElement.insertBefore(host, null);`: the host appended as the document element's last child.
  ///
  /// # Errors
  ///
  /// `OutOfScope` when `host` reads a declaration whose block has closed.
  pub fn mount_on_root(
    &mut self,
    host: &crate::rust::ex::Ex<'s, crate::rust::shadow_host::ShadowHost>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    let element =
      crate::rust::dom::core::document::DocumentMembers::document_element(&*self.document())?;
    self.run(&element.call_method::<crate::rust::ts_void::TsVoid>(
      crate::domain::ts_module::host_member::INSERT_BEFORE,
      std::vec![
        host.expr().clone(),
        crate::domain::ts_module::expr::Expr::null()
      ],
      host.refs(),
    )?)
  }
}

#[cfg(test)]
mod tests {
  /// The script `body` builds, printed as TypeScript and as JavaScript.
  fn printed<F>(
    body: F,
  ) -> std::result::Result<
    (std::string::String, std::string::String),
    crate::error::build_error::BuildError,
  >
  where
    F: for<'s> FnOnce(
      &mut crate::rust::block::Block<
        's,
        '_,
        crate::rust::ts_void::TsVoid,
        crate::rust::in_page::InPage,
      >,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      body,
    )?;
    let artifact = crate::domain::compile_native::compile_native(module.module());
    std::result::Result::Ok((artifact.ts().to_owned(), artifact.js().to_owned()))
  }

  #[test]
  fn a_shadow_host_is_a_fresh_div_with_a_closed_root_and_is_mounted_last_under_the_document_element()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `shadow_host` prints a fresh `div` and its `attachShadow({ mode: 'closed' })` under the two names, and
    // `mount_on_root` prints `document.documentElement.insertBefore(host, null)`, in TypeScript and in JavaScript.
    // Justification: a fresh div cannot already hold a root, so the attach cannot throw; a closed root is out of the
    // page's reach; and the host is the one element put under the document element.
    let (ts, js) = printed(|b| {
      let (host, _root) = b.shadow_host("host", "root")?;
      b.mount_on_root(&host)
    })?;
    std::assert_eq!(
      ts,
      "(function () {\n  const host = document.createElement('div');\n  const root = host.attachShadow(({ mode: 'closed' } as ShadowRootInit));\n  document.documentElement.insertBefore(host, null);\n})();\n"
    );
    std::assert_eq!(
      js,
      "(function () {\n  const host = document.createElement('div');\n  const root = host.attachShadow(({ mode: 'closed' }));\n  document.documentElement.insertBefore(host, null);\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn the_closed_root_takes_a_built_element_and_a_text_node_through_the_node_doors()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a built `div` and a text node are appended to the closed root by `insert_node_at_end`, which reads the
    // root once into a temporary and prints `insertBefore(node, null)` on it.
    // Justification: the root is a parent of flow content, so the overlay's menu and its words go into it through the
    // same doors as into any built element.
    let (_ts, js) = printed(|b| {
      let (host, root) = b.shadow_host("host", "root")?;
      let menu = b.build_element("menu", crate::rust::dom::tags::DivTag)?;
      b.insert_node_at_end(&root, &menu)?;
      let words = b.string("Stop");
      let label = crate::rust::dom::core::document::DocumentMembers::create_text_node(
        &*b.document(),
        &words,
      )?;
      b.insert_node_at_end(&root, &label)?;
      b.mount_on_root(&host)
    })?;
    std::assert_eq!(
      js,
      "(function () {\n  const host = document.createElement('div');\n  const root = host.attachShadow(({ mode: 'closed' }));\n  const menu = document.createElement('div');\n  const typewright$range10 = root;\n  const typewright$range11 = menu;\n  typewright$range10.insertBefore(typewright$range11, null);\n  const typewright$range12 = root;\n  const typewright$range13 = document.createTextNode('Stop');\n  typewright$range12.insertBefore(typewright$range13, null);\n  document.documentElement.insertBefore(host, null);\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_mount_again_prints_the_insertion_again()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `mount_on_root` called twice on one host prints the insertion twice.
    // Justification: a page may remove or move the host; mounting it again puts it back as the document element's
    // last child, so the door is not once-only.
    let (_ts, js) = printed(|b| {
      let (host, _root) = b.shadow_host("host", "root")?;
      b.mount_on_root(&host)?;
      b.mount_on_root(&host)
    })?;
    std::assert_eq!(
      js.matches("  document.documentElement.insertBefore(host, null);\n")
        .count(),
      2,
      "{js}"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_taken_name_is_refused_for_the_host_and_for_the_root() {
    // Test: `shadow_host` refuses a host name already declared, and a root name equal to the host's.
    // Justification: each name is a `const` of the script; a second declaration would shadow the first.
    let host_taken = printed(|b| {
      let one = b.number(1.0);
      b.constant("host", &one)?;
      b.shadow_host("host", "root").map(|_| ())
    });
    std::assert_eq!(
      host_taken,
      std::result::Result::Err(crate::error::build_error::BuildError::Redeclared {
        ident: std::string::String::from("host"),
      })
    );
    let root_taken = printed(|b| b.shadow_host("menu", "menu").map(|_| ()));
    std::assert_eq!(
      root_taken,
      std::result::Result::Err(crate::error::build_error::BuildError::Redeclared {
        ident: std::string::String::from("menu"),
      })
    );
  }

  #[test]
  fn a_host_whose_block_has_closed_is_refused_by_the_mount() {
    // Test: a host built inside an `if` and mounted after the `if` closed is refused with `OutOfScope`.
    // Justification: the mount reads the host's `const`, which no longer exists outside its block.
    let escaped = printed(|b| {
      let mut held = std::option::Option::None;
      let yes = b.boolean(true);
      b.if_(&yes, |inner| {
        let (host, _root) = inner.shadow_host("host", "root")?;
        held = std::option::Option::Some(host);
        std::result::Result::Ok(())
      })?;
      match held {
        std::option::Option::Some(host) => b.mount_on_root(&host),
        std::option::Option::None => std::result::Result::Ok(()),
      }
    });
    std::assert!(
      std::matches!(
        escaped,
        std::result::Result::Err(crate::error::build_error::BuildError::OutOfScope { .. })
      ),
      "{escaped:?}"
    );
  }
}
