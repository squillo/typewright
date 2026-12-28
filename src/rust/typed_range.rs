//! A live DOM range paired with the original selected container.
//!
//! `content_range` selects the contents of an element whose model admits text. It saves the selected
//! node once. Each insertion evaluates its argument, compares the current start container with the
//! saved node by identity, and inserts only on a match. Removing the original element can move the
//! live range to its parent. In that case the insertion is skipped and the enclosing block continues.
//!
//! Revision History
//! - 2026-12-01T21:05:47Z @AI(typewright-v1 tour gap G3, on the owner's rulings "Type Range now" and "Typed content model (Recommended)"): NEW.
//! - 2026-12-03T20:38:38Z @AI(typewright-v1 G3, on the owner's ruling "Typed content model (Recommended)"): Integrate content-model checks.
//! - 2026-12-03T23:17:40Z @AI(typewright-v1 02, on the owner's ruling "Check before insert (Recommended)"): Snapshot the original container and check its identity immediately before every insert.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// A `Range` over the contents of an element whose content model is `C`.
pub struct TypedRange<'s, C> {
  range: crate::rust::var::Var<'s, crate::rust::dom::core::range::Range>,
  target: crate::rust::var::Var<'s, crate::rust::dom::core::node::Node>,
  model: std::marker::PhantomData<fn() -> C>,
}

impl<'s, C: crate::rust::model_kind::ModelKind> TypedRange<'s, C> {
  /// Insert a permitted node if the live range still starts in the selected element.
  pub fn insert_node<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    N: crate::rust::ty::Ty,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    node: &crate::rust::ex::Ex<'s, N>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>
  where
    C: crate::rust::admits::Admits<N>,
  {
    let start =
      crate::rust::dom::core::abstract_range::AbstractRangeMembers::start_container(&*self.range)?;
    block.scope.check(start.refs())?;
    let node = block.range_operand(node)?;
    block.if_(&start.strict_eq(&self.target), |inner| {
      inner.run(&self.range.call_method::<crate::rust::ts_void::TsVoid>(
        "insertNode",
        std::vec![node.expr().clone()],
        node.refs(),
      )?)
    })
  }
}

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `const name = document.createRange(); name.selectNodeContents(element);`: a range over the contents of
  /// `element`, in a place that has the DOM, only when `element`'s content model admits a text node.
  pub fn content_range<E, C>(
    &mut self,
    name: &(impl crate::rust::binding_name::BindingName + ?Sized),
    element: &crate::rust::ex::Ex<'s, E>,
  ) -> std::result::Result<TypedRange<'s, C>, crate::error::build_error::BuildError>
  where
    At: crate::rust::has::Has<crate::rust::dom::Dom>,
    E: crate::rust::content_model::ContentModel<Model = C>,
    C: crate::rust::admits::Admits<crate::rust::dom::core::text::Text>,
  {
    self.scope.check(element.refs())?;
    let made = self
      .document()
      .call_method::<crate::rust::dom::core::range::Range>(
        "createRange",
        std::vec::Vec::new(),
        &[],
      )?;
    let range = self.constant(name, &made)?;
    let original = crate::rust::ex::Ex::<crate::rust::dom::core::node::Node>::from_parts(
      element.expr().clone(),
      element.refs().to_vec(),
    );
    let target = self.range_operand(&original)?;
    let select = range.call_method::<crate::rust::ts_void::TsVoid>(
      "selectNodeContents",
      std::vec![target.expr().clone()],
      target.refs(),
    )?;
    self.run(&select)?;
    Ok(TypedRange {
      range,
      target,
      model: std::marker::PhantomData,
    })
  }
}

impl<'s, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, '_, R, At>
{
  /// Snapshot an operand before another DOM operation can change its value.
  fn range_operand<T: crate::rust::ty::Ty>(
    &mut self,
    value: &crate::rust::ex::Ex<'s, T>,
  ) -> Result<crate::rust::var::Var<'s, T>, crate::error::build_error::BuildError> {
    self.scope.check(value.refs())?;
    let (name, id) = self
      .scope
      .declare_resolved(self.scope.range_temporary().into())?;
    self.push(
      crate::domain::ts_module::stmt::Stmt::Const {
        binding: crate::domain::ts_module::binding::Binding::inferred(name.clone(), T::ts_type()),
        init: value.expr().clone(),
      },
      value.refs(),
    )?;
    Ok(crate::rust::var::Var::declared(name, id))
  }
}

#[cfg(test)]
mod tests {
  #[test]
  #[cfg(feature = "dom-html")]
  fn a_range_over_a_paragraph_selects_its_contents_and_inserts_a_text_node() {
    // Select the narrowed paragraph once, evaluate the insertion argument once, and read the live
    // start immediately before insertNode. The saved operand bindings make that order observable.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let document = b.document();
        b.add_event_listener(
          &document,
          crate::rust::click::Click,
          "event",
          true,
          |h, event| {
            let target = h.constant("note", &event.target()?)?;
            let note = h.guard_instance_of::<
              _,
              crate::rust::dom::html::html_paragraph_element::HtmlParagraphElement,
            >(&target)?;
            let range = h.content_range("range", &note)?;
            let markup = h.string("<b>x</b>");
            let made = crate::rust::dom::core::document::DocumentMembers::create_text_node(
              &*document, &markup,
            )?;
            let text = h.constant("text", &made)?;
            range.insert_node(h, &text)
          },
        )
      },
    );
    let module = match module {
      std::result::Result::Ok(module) => module,
      std::result::Result::Err(error) => std::panic!("{error:?}"),
    };
    let artifact = crate::domain::compile_native::compile_native(module.module());
    std::assert!(
      artifact.ts().contains(
        "    const range = document.createRange();\n    const typewright$range12 = note;\n    range.selectNodeContents(typewright$range12);\n    const text = document.createTextNode('<b>x</b>');\n    const typewright$range14 = text;\n    if (range.startContainer === typewright$range12) {\n      range.insertNode(typewright$range14);\n    }\n"
      ),
      "{}",
      artifact.ts()
    );
  }

  #[test]
  #[cfg(feature = "dom-html")]
  fn an_insertion_whose_node_reads_a_closed_scope_is_refused() {
    // Test: a text node made inside an `if` body and inserted through a paragraph's range in the outer block is
    // refused as `OutOfScope`, naming it.
    // Justification: the insertion is a statement of its block and reads its range and its node; one that skipped the
    // scope check would print a name that is not in scope there.
    let built = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let document = b.document();
        b.add_event_listener(
          &document,
          crate::rust::click::Click,
          "event",
          true,
          |h, event| {
            let target = h.constant("note", &event.target()?)?;
            let note = h.guard_instance_of::<
              _,
              crate::rust::dom::html::html_paragraph_element::HtmlParagraphElement,
            >(&target)?;
            let range = h.content_range("range", &note)?;
            let yes = h.boolean(true);
            let mut escaped = std::option::Option::None;
            h.if_(&yes, |inner| {
              let data = inner.string("x");
              let made = crate::rust::dom::core::document::DocumentMembers::create_text_node(
                &*document, &data,
              )?;
              escaped = std::option::Option::Some(inner.constant("words", &made)?);
              std::result::Result::Ok(())
            })?;
            match escaped {
              std::option::Option::Some(words) => range.insert_node(h, &words),
              std::option::Option::None => std::result::Result::Ok(()),
            }
          },
        )
      },
    );
    std::assert_eq!(
      built,
      std::result::Result::Err(crate::error::build_error::BuildError::OutOfScope {
        ident: std::string::String::from("words"),
      })
    );
  }

  #[test]
  #[cfg(feature = "dom-html")]
  fn a_range_over_an_element_of_a_closed_scope_is_refused() {
    // Test: a paragraph bound inside an `if` body and given to `content_range` in the outer block is refused as
    // `OutOfScope`, naming it.
    // Justification: `selectNodeContents` is a statement of its block and reads its element; a range made without the
    // scope check would print a name that is not in scope there.
    let built = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let document = b.document();
        b.add_event_listener(
          &document,
          crate::rust::click::Click,
          "event",
          true,
          |h, event| {
            let target = h.constant("target", &event.target()?)?;
            let note = h.guard_instance_of::<
              _,
              crate::rust::dom::html::html_paragraph_element::HtmlParagraphElement,
            >(&target)?;
            let yes = h.boolean(true);
            let mut escaped = std::option::Option::None;
            h.if_(&yes, |inner| {
              escaped = std::option::Option::Some(inner.constant("copy", &note)?);
              std::result::Result::Ok(())
            })?;
            match escaped {
              std::option::Option::Some(copy) => h.content_range("range", &copy).map(|_| ()),
              std::option::Option::None => std::result::Result::Ok(()),
            }
          },
        )
      },
    );
    std::assert_eq!(
      built,
      std::result::Result::Err(crate::error::build_error::BuildError::OutOfScope {
        ident: std::string::String::from("copy"),
      })
    );
  }
  #[cfg(feature = "dom-html")]
  #[test]
  fn a_refusal_keeps_the_range_name_and_next_operand_available()
  -> Result<(), crate::error::build_error::BuildError> {
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let doc = b.document();
        let p = crate::rust::dom::core::document::DocumentMembers::create_element(
          &*doc,
          crate::rust::dom::tags::PTag,
        )?;
        let text = crate::rust::dom::core::document::DocumentMembers::create_text_node(
          &*doc,
          &b.string("x"),
        )?;
        let mut closed = None;
        b.if_(&b.boolean(true), |inner| {
          closed = Some((
            inner.constant("old", &p)?,
            inner.constant("oldText", &text)?,
            inner.content_range("oldRange", &p)?,
          ));
          Ok(())
        })?;
        let (old, old_text, old_range) = closed.unwrap();
        let next = b.scope.range_temporary();
        assert!(matches!(
          b.content_range("retry", &old),
          Err(crate::error::build_error::BuildError::OutOfScope { .. })
        ));
        assert!(matches!(
          old_range.insert_node(b, &text),
          Err(crate::error::build_error::BuildError::OutOfScope { .. })
        ));
        assert_eq!(next, b.scope.range_temporary());
        let range = b.content_range("retry", &p)?;
        let next = b.scope.range_temporary();
        assert!(matches!(
          range.insert_node(b, &old_text),
          Err(crate::error::build_error::BuildError::OutOfScope { .. })
        ));
        assert_eq!(next, b.scope.range_temporary());
        range.insert_node(b, &text)
      },
    )?;
    let artifact = crate::domain::compile_native::compile_native(module.module());
    assert_eq!(
      artifact.ts().matches("document.createElement('p')").count(),
      3
    );
    Ok(())
  }
}
