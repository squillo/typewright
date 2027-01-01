//! `x?.link`: the one builder behind `chain` on a value that may be missing.
//!
//! `Var::chain` (`var.rs`) offers it on a name whose type is `MaybeMissing` (a `P | null` or a `P | undefined`), and
//! `Chained` names its result's type; this file builds the expression. The link is built on a handle of the subject as
//! a `P`, declared in a frame of its own that closes before this returns, as `Block::null_or`'s narrowed handle is, so
//! the handle cannot be used after the link. The link must read the handle exactly once, at its root: then `chain_root`
//! makes the link on the handle optional and keeps every link above it as it was, so `v.trim().length`, on the handle
//! `v` of `text`, prints `text?.trim().length`. Every other link is `NotAChain`: one that reads the handle twice (the
//! chain tests it once), or not at all, or not at its root, such as under an operator (`v + 'x'` has no `?.` form) or
//! as another value's argument; and one that reads another declaration of the subject's name, such as a narrowed handle
//! of it, which would print as the handle. The value reads the subject's declarations first, then those the link reads
//! besides the handle, so a declaration read after its scope closed is refused where the value is used.
//!
//! Revision History
//! - 2026-12-31T15:40:04Z @AI(typewright-v1 0.2.0 Phase D step (b), the typed optional chain, on the owner's ruling "Add it as x.chain(b, |v| ..) (Recommended)"): NEW.

/// `subject?.link`, where `link` builds the read on a handle of `subject` as a `P`; typed `<U as Chained>::Out` by
/// `Chained`, which its callers name.
///
/// # Errors
///
/// `OutOfScope` when `subject` or the link reads a declaration whose block has closed; `NotAChain` when the link does
/// not read the handle exactly once, at its root, through members, indexes and calls.
pub(crate) fn optional_link<'s, S, U, R, At, F>(
  subject: &crate::rust::var::Var<'s, S>,
  b: &mut crate::rust::block::Block<'s, '_, R, At>,
  link: F,
) -> std::result::Result<
  crate::rust::ex::Ex<'s, <U as crate::rust::chained::Chained>::Out>,
  crate::error::build_error::BuildError,
>
where
  S: crate::rust::maybe_missing::MaybeMissing,
  U: crate::rust::chained::Chained,
  R: crate::rust::ty::Ty,
  At: crate::rust::place::Place,
  F: FnOnce(
    &crate::rust::var::Var<'s, <S as crate::rust::maybe_missing::MaybeMissing>::Present>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, U>,
    crate::error::build_error::BuildError,
  >,
{
  b.scope.check(subject.refs())?;
  let name = subject.name().clone();
  let ((rewritten, outer), _free) = b.framed(|me| {
    let alias = me.scope.alias();
    let handle: crate::rust::var::Var<
      's,
      <S as crate::rust::maybe_missing::MaybeMissing>::Present,
    > = crate::rust::var::Var::declared(name.clone(), alias);
    let end = link(&handle)?;
    me.scope.check(end.refs())?;
    let refused = || crate::error::build_error::BuildError::NotAChain {
      ident: std::string::String::from(name.as_str()),
    };
    let mut reads = end.refs().iter().filter(|used| used.name() == &name);
    let read_once = match (reads.next(), reads.next()) {
      (std::option::Option::Some(read), std::option::Option::None) => read.id() == alias,
      _ => false,
    };
    if !read_once {
      return std::result::Result::Err(refused());
    }
    let rewritten = crate::rust::chain_root::chain_root(end.expr(), &name).ok_or_else(refused)?;
    let outer: std::vec::Vec<crate::rust::decl_ref::DeclRef> = end
      .refs()
      .iter()
      .filter(|used| used.id() != alias)
      .cloned()
      .collect();
    std::result::Result::Ok((rewritten, outer))
  })?;
  std::result::Result::Ok(crate::rust::ex::Ex::from_parts(
    rewritten,
    [subject.refs(), &outer[..]].concat(),
  ))
}

#[cfg(test)]
mod tests {
  type Text = crate::rust::ts_string::TsString;
  type Number = crate::rust::ts_number::TsNumber;
  type Built =
    std::result::Result<crate::rust::program::Program, crate::error::build_error::BuildError>;

  crate::state_record! {
    /// A record of two fields.
    pub struct Visit {
      pub url: crate::rust::ts_string::TsString,
      pub count: crate::rust::ts_number::TsNumber,
    }
  }

  /// A page script built by `build`.
  fn script<F>(build: F) -> Built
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
    crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      build,
    )
  }

  /// The TypeScript of a built script.
  fn printed(
    built: Built,
  ) -> std::result::Result<std::string::String, crate::error::build_error::BuildError> {
    built.map(|module| {
      crate::domain::compile_native::compile_native(module.module())
        .ts()
        .to_owned()
    })
  }

  #[test]
  fn a_field_a_method_and_a_longer_chain_each_print_their_root_link_optional() {
    // Test: a chain on a `{ url: string; count: number } | null` that reads `url` prints `visit?.url`, typed
    // `string | undefined`; one on a `string | undefined` that calls `trim()` then reads `length` prints
    // `text?.trim().length`, typed `number | undefined`, the `?.` on the root link only; and one on a
    // `string | null` that calls `startsWith(prefix)` prints `held?.startsWith(prefix)`.
    // Justification: the `?.` must stand on the link that reads the value that may be missing: a plain `.` there
    // throws when it is missing, and a `?.` further out reads its members first; the arrows' return types are the
    // chains' types, so a chain typed as its link's plain type would print another annotation.
    let built = script(|b| {
      let label = b
        .arrow1::<crate::rust::nullable::Nullable<crate::rust::state::State<Visit>>, _, _>(
          "visit",
          |b, visit| visit.chain(b, |v| std::result::Result::Ok(v.places()?.url.get())),
        )?;
      b.constant("label", &label)?;
      let size = b
        .arrow1::<crate::rust::or_undefined::OrUndefined<Text>, _, _>("text", |b, text| {
          text.chain(b, |v| v.trim().length())
        })?;
      b.constant("size", &size)?;
      let held = b.constant("held", &b.string("x").or_null())?;
      let prefix = b.constant("prefix", &b.string("x"))?;
      let starts = held.chain(b, |v| std::result::Result::Ok(v.starts_with(&prefix)))?;
      b.constant("starts", &starts)?;
      std::result::Result::Ok(())
    });
    std::assert_eq!(
      printed(built),
      std::result::Result::Ok(std::string::String::from(
        "(function () {\n  const label = (visit: { url: string; count: number } | null): string | undefined => visit?.url;\n  const size = (text: string | undefined): number | undefined => text?.trim().length;\n  const held = 'x';\n  const prefix = 'x';\n  const starts = held?.startsWith(prefix);\n})();\n"
      ))
    );
  }

  #[test]
  fn an_index_and_a_call_print_their_optional_forms_and_an_index_is_undefined_once() {
    // Test: a chain on a `string[] | null` that indexes it by `at` prints `items?.[at]`, typed `string | undefined`
    // (the element read's own `undefined` and the chain's are one); one on a `((a: number) => number) | undefined`
    // that calls it with `one` prints `step?.(one)`, typed `number | undefined`.
    // Justification: `items?.[at]` and `step?.(one)` are the index and call links of a chain, which skip the key and
    // the arguments when the value is missing; a chain whose type said `undefined` twice, or not at all, would print
    // another annotation.
    let built = script(|b| {
      let pick = b.arrow2::<crate::rust::nullable::Nullable<crate::rust::ts_array::TsArray<Text>>, Number, _, _>(
        ["items", "at"],
        |b, items, at| items.chain(b, |v| std::result::Result::Ok(v.index(at))),
      )?;
      b.constant("pick", &pick)?;
      let apply = b.arrow2::<
        crate::rust::or_undefined::OrUndefined<crate::rust::fn1::Fn1<Number, Number>>,
        Number,
        _,
        _,
      >(["step", "one"], |b, step, one| {
        step.chain(b, |v| std::result::Result::Ok(v.call1(one)))
      })?;
      b.constant("apply", &apply)?;
      std::result::Result::Ok(())
    });
    std::assert_eq!(
      printed(built),
      std::result::Result::Ok(std::string::String::from(
        "(function () {\n  const pick = (items: string[] | null, at: number): string | undefined => items?.[at];\n  const apply = (step: ((a: number) => number) | undefined, one: number): number | undefined => step?.(one);\n})();\n"
      ))
    );
  }

  #[test]
  fn a_void_call_is_void_and_runs_as_a_statement() {
    // Test: a chain on an `HTMLElement | null` that calls `focus()` is typed `void` and runs as the statement
    // `button?.focus();`.
    // Justification: a void call gives nothing to test, so its chain stays `void`, the one type a statement of a call
    // is run for; `void | undefined` has no marker.
    let built = script(|b| {
      let blur = b
        .void_arrow1::<crate::rust::nullable::Nullable<crate::rust::html_element::HtmlElement>, _>(
          "button",
          |b, button| {
            let focused: crate::rust::ex::Ex<'_, crate::rust::ts_void::TsVoid> =
              button.chain(b, |v| v.focus())?;
            b.run(&focused)
          },
        )?;
      b.constant("blur", &blur)?;
      std::result::Result::Ok(())
    });
    std::assert_eq!(
      printed(built),
      std::result::Result::Ok(std::string::String::from(
        "(function () {\n  const blur = (button: HTMLElement | null): void => {\n    button?.focus();\n  };\n})();\n"
      ))
    );
  }

  #[test]
  fn the_value_reads_the_subject_first_then_what_the_link_reads_besides_the_handle() {
    // Test: `held?.startsWith(prefix)` reads `held`'s declaration, then `prefix`'s, and not the handle's.
    // Justification: the subject is read where the value is used, so a subject whose scope closed must be refused
    // there; and the handle's frame has closed, so a value that kept its read would be refused wherever it is used.
    let built = script(|b| {
      let held = b.constant("held", &b.string("x").or_null())?;
      let prefix = b.constant("prefix", &b.string("x"))?;
      let starts = held.chain(b, |v| std::result::Result::Ok(v.starts_with(&prefix)))?;
      std::assert_eq!(starts.refs(), [held.refs(), prefix.refs()].concat());
      b.constant("starts", &starts)?;
      std::result::Result::Ok(())
    });
    std::assert_eq!(built.err(), std::option::Option::None);
  }

  #[test]
  fn a_link_that_is_not_one_read_of_its_handle_at_its_root_is_not_a_chain() {
    // Test: a link that joins the handle with `+`, the handle returned bare, a link that reads the handle twice
    // (`v.startsWith(v)`), one that reads it as another value's argument (`prefix.startsWith(v)`), and one that reads
    // a narrowed handle of the subject in its place, are each refused as `NotAChain`, naming the subject.
    // Justification: an operator and a bare handle have no `?.` form; a chain tests its value once, so a second read
    // would read a missing value; a chain rooted at another value would test the wrong one; and a narrowed handle
    // prints as the subject's name, so its chain would print as the handle's while reading another declaration.
    let built = script(|b| {
      let held = b.constant("held", &b.string("x").or_null())?;
      let prefix = b.constant("prefix", &b.string("x"))?;
      let not_a_chain =
        std::option::Option::Some(crate::error::build_error::BuildError::NotAChain {
          ident: std::string::String::from("held"),
        });
      let joined = held.chain(b, |v| std::result::Result::Ok(v.concat(&prefix)));
      std::assert_eq!(joined.err(), not_a_chain);
      let bare = held.chain(b, |v| std::result::Result::Ok((**v).clone()));
      std::assert_eq!(bare.err(), not_a_chain);
      let twice = held.chain(b, |v| std::result::Result::Ok(v.starts_with(v)));
      std::assert_eq!(twice.err(), not_a_chain);
      let elsewhere = held.chain(b, |v| std::result::Result::Ok(prefix.starts_with(v)));
      std::assert_eq!(elsewhere.err(), not_a_chain);
      let narrowed = b.guard_not_null(&held)?;
      let other = held.chain(b, |_| std::result::Result::Ok(narrowed.trim()));
      std::assert_eq!(other.err(), not_a_chain);
      std::result::Result::Ok(())
    });
    std::assert_eq!(built.err(), std::option::Option::None);
  }

  #[test]
  fn a_handle_carried_out_of_its_link_is_out_of_scope() {
    // Test: a clone of the handle taken out of the link is refused as `OutOfScope` when a `const` reads it, and when a
    // later chain's link reads it.
    // Justification: the handle is the subject narrowed for the link alone; read anywhere else, it would read a value
    // that may be missing as present.
    let built = script(|b| {
      let held = b.constant("held", &b.string("x").or_null())?;
      let mut escaped = std::option::Option::None;
      let trimmed = held.chain(b, |v| {
        escaped = std::option::Option::Some(v.clone());
        std::result::Result::Ok(v.trim())
      })?;
      b.constant("trimmed", &trimmed)?;
      let out_of_scope =
        std::option::Option::Some(crate::error::build_error::BuildError::OutOfScope {
          ident: std::string::String::from("held"),
        });
      match escaped {
        std::option::Option::Some(handle) => {
          std::assert_eq!(b.constant("leaked", &handle.trim()).err(), out_of_scope);
          let again = held.chain(b, |_| std::result::Result::Ok(handle.trim()));
          std::assert_eq!(again.err(), out_of_scope);
        }
        std::option::Option::None => std::panic!("the link was not run"),
      }
      std::result::Result::Ok(())
    });
    std::assert_eq!(built.err(), std::option::Option::None);
  }
}
