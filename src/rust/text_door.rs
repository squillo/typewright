//! The typed text door: `set_text_content`, the one writer of an element's `textContent`, offered only on an element
//! marker whose content model is `TextContent` (the owner's rulings "Typed text door (Recommended)" and "Typed content
//! model (Recommended)").
//!
//! lib.dom.d.ts declares `textContent`'s setter on `Node`, `Element`, `CharacterData`, `Attr` and `DocumentFragment`,
//! and dom-gen generates none of those writes (`dom-gen/exclusions.toml`): on a `script` element the text is the
//! script's source, a text node inside one is part of it, an attribute's value may be an `onclick`'s, and a fragment's
//! text goes wherever the fragment is inserted. A `textContent` write puts one text node in the element and never
//! parses it, so it is safe on an element whose children may be text and which shows that text as text: one whose
//! `ContentModel` is `TextContent`. A value typed `HTMLElement`, `Element`, `SVGElement` or `Node` has no model, so it
//! has no door; nor has a `RawText` element (`script`, `style`, `iframe`, `pre`), a `NoContent` one, a `ChildrenOnly`
//! one or a `Transparent` one, whose model is its untyped parent's.
//!
//! A value of a `TextContent` marker is that element at run time: `guard_instance_of` proves it, `createElement` and a
//! tag lookup make or find the element of their tag, and a generated member gives what lib.dom.d.ts declares. What no
//! type covers: a page script that replaced `textContent`'s setter, or an element's prototype, already runs in the
//! page.
//!
//! Revision History
//! - 2026-12-01T19:48:21Z @AI(typewright-v1 tour gap G3, on the owner's rulings "Typed text door (Recommended)" and "Typed content model (Recommended)"): NEW; the door of the earlier `plain_text_element`, now bound on the element's content model.
//! - 2026-12-03T20:38:38Z @AI(typewright-v1 G3, on the owner's ruling "Typed content model (Recommended)"): Integrate content-model checks.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

impl<
  's,
  E: crate::rust::content_model::ContentModel<Model = crate::rust::text_content::TextContent>,
> crate::rust::ex::Ex<'s, E>
{
  /// `self.textContent = value;`: every child of the element is replaced by one text node holding `value`.
  ///
  /// The value is what lib.dom.d.ts's setter takes, `string | null`: a `string` passes (`T <: T | null`), and `null`
  /// empties the element, since the DOM reads it as the empty string. The text is never parsed, so `<b>x</b>` is shown
  /// as those eight characters.
  pub fn set_text_content<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<
        crate::rust::nullable::Nullable<crate::rust::ts_string::TsString>,
      >,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "textContent", value)
  }
}

#[cfg(test)]
mod tests {
  #[test]
  #[cfg(feature = "dom-html")]
  fn a_text_write_on_a_text_content_element_prints_the_assignment_of_a_string_or_a_nullable_string()
  {
    // Test: on a click target narrowed to `HtmlParagraphElement`, a `TextContent` marker, `set_text_content` with a
    // string prints `note.textContent = '<b>x</b>';`, and with `note.getAttribute('title')`, a `string | null`, prints
    // `note.textContent = title;`.
    // Justification: the writer must print exactly lib.dom.d.ts's member, once, with the value it was given, and take
    // the setter's own type, `string | null`, so the null `getAttribute` gives passes without a guard.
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
            let markup = h.string("<b>x</b>");
            note.set_text_content(h, &markup)?;
            let title = h.constant("title", &note.get_attribute(&h.string("title"))?)?;
            note.set_text_content(h, &title)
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
      artifact
        .ts()
        .contains("    note.textContent = '<b>x</b>';\n    const title = note.getAttribute('title');\n    note.textContent = title;\n"),
      "{}",
      artifact.ts()
    );
  }

  #[test]
  #[cfg(feature = "dom-html")]
  fn a_text_write_whose_value_reads_a_closed_scope_is_refused() {
    // Test: a constant made inside an `if` body and written to a paragraph's text in the outer block is refused as
    // `OutOfScope`, naming it.
    // Justification: the write is a statement of its block and reads its element and its value; one that skipped the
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
            let yes = h.boolean(true);
            let mut escaped = std::option::Option::None;
            h.if_(&yes, |inner| {
              escaped = std::option::Option::Some(inner.constant("words", &inner.string("x"))?);
              std::result::Result::Ok(())
            })?;
            match escaped {
              std::option::Option::Some(words) => note.set_text_content(h, &words),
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
}
