//! Typed operations shared by mutable and readonly arrays.
//!
//! Revision History
//! - 2026-11-28T20:38:57Z @AI(typewright-v1 iteration landing I3, on the owner's ruling "Full combinator set"): NEW.
//! - 2026-11-29T17:38:20Z @AI(typewright-v1 typed fixes, on the owner's ruling "Predicate takes T | undefined"): Type the find predicate for holes and ascribe fresh widening combinator receivers.
//! - 2026-12-01T18:09:06Z @AI(typewright-v1 tour gap G8, on the owner's ruling "Build all three (Recommended)"): `includes`, `self.includes(item)` with the item of the array's own element type, written once for both markers, appended LAST; its tests, appended LAST.
//! - 2026-12-03T20:33:56Z @AI(typewright-v1 G8, on the owner's ruling "Refuse an all-null array (Recommended)"): Check the numeric guard and array construction contract.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-10T14:05:45Z @AI(typewright-v1 G22 for the STC content script, on the owner's ruling "Bounded recursion"): `slice`, appended last: `items.slice(start)` and `items.slice(start, end)`, a new array of the same element type.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): `combinator_receiver` is infallible: an element that widens holds a literal type, so the array is spelled and the assertion is never refused (its `Unannotatable` arm is gone, and the callers drop their `?`); its test keeps the reads and the readonly assertion, without the unspelled probe.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `combinator_receiver` asserts the array's own `spelling`, so it propagates the spelling's refusal (`?`, as its callers do again) in place of reading `ts_type` through `Spelling::plain_type`, which is gone; its test reads the spelling.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// An array whose elements all have the same type. Only the two array markers implement it.
pub trait ArrayOf: crate::rust::ty::Ty {
  /// The element type. A find predicate can also receive undefined.
  type Item: crate::rust::ty::Ty;
}

impl<T: crate::rust::ty::Ty> ArrayOf for crate::rust::ts_array::TsArray<T> {
  type Item = T;
}

impl<T: crate::rust::ty::Ty> ArrayOf for crate::rust::ts_readonly_array::TsReadonlyArray<T> {
  type Item = T;
}

impl<'s, A: ArrayOf> crate::rust::ex::Ex<'s, A> {
  /// Calls the arrow on each element in order. Pass the result to `Block::run`.
  pub fn for_each(
    &self,
    callback: &crate::rust::ex::Ex<
      's,
      crate::rust::fn1::Fn1<A::Item, crate::rust::ts_void::TsVoid>,
    >,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  > {
    self.apply_item("forEach", callback)
  }

  /// Builds a mutable array of the values returned by the arrow.
  pub fn map<U: crate::rust::ty::Ty>(
    &self,
    callback: &crate::rust::ex::Ex<'s, crate::rust::fn1::Fn1<A::Item, U>>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_array::TsArray<U>>,
    crate::error::build_error::BuildError,
  > {
    self.apply_item("map", callback)
  }

  /// Builds a mutable array of the elements that pass the predicate.
  pub fn filter(
    &self,
    callback: &crate::rust::ex::Ex<
      's,
      crate::rust::fn1::Fn1<A::Item, crate::rust::ts_boolean::TsBoolean>,
    >,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_array::TsArray<A::Item>>,
    crate::error::build_error::BuildError,
  > {
    self.apply_item("filter", callback)
  }

  /// Visits holes as `undefined` and reads the first match. `Block::guard_defined` checks that it exists.
  pub fn find(
    &self,
    callback: &crate::rust::ex::Ex<
      's,
      crate::rust::fn1::Fn1<
        crate::rust::or_undefined::OrUndefined<A::Item>,
        crate::rust::ts_boolean::TsBoolean,
      >,
    >,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::or_undefined::OrUndefined<A::Item>>,
    crate::error::build_error::BuildError,
  >
  where
    A::Item: crate::rust::non_null::NonNull,
  {
    self.apply_item("find", callback)
  }

  /// Whether any element passes the predicate.
  pub fn some(
    &self,
    callback: &crate::rust::ex::Ex<
      's,
      crate::rust::fn1::Fn1<A::Item, crate::rust::ts_boolean::TsBoolean>,
    >,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.apply_item("some", callback)
  }

  /// Whether all elements pass the predicate.
  pub fn every(
    &self,
    callback: &crate::rust::ex::Ex<
      's,
      crate::rust::fn1::Fn1<A::Item, crate::rust::ts_boolean::TsBoolean>,
    >,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.apply_item("every", callback)
  }

  /// Folds the array from left to right. An empty array gives the initial value.
  pub fn reduce<U: crate::rust::ty::Ty>(
    &self,
    callback: &crate::rust::ex::Ex<'s, crate::rust::fn2::Fn2<U, A::Item, U>>,
    initial: &crate::rust::ex::Ex<'s, U>,
  ) -> std::result::Result<crate::rust::ex::Ex<'s, U>, crate::error::build_error::BuildError> {
    self.combinator_receiver()?.call_method(
      "reduce",
      std::vec![callback.expr().clone(), initial.expr().clone()],
      &[callback.refs(), initial.refs()].concat(),
    )
  }

  fn apply_item<U: crate::rust::ty::Ty, V: crate::rust::ty::Ty, I: crate::rust::ty::Ty>(
    &self,
    method: &str,
    callback: &crate::rust::ex::Ex<'s, crate::rust::fn1::Fn1<I, U>>,
  ) -> std::result::Result<crate::rust::ex::Ex<'s, V>, crate::error::build_error::BuildError> {
    let receiver = self.combinator_receiver()?;
    receiver.call_method(method, std::vec![callback.expr().clone()], callback.refs())
  }

  /// Gives a fresh widening literal its proven array type before TypeScript checks the callback: the array's
  /// spelling (the owner's ruling "Make it total (Recommended)"), which names nothing the script declares, since an
  /// element that widens holds a literal type.
  fn combinator_receiver(
    &self,
  ) -> std::result::Result<std::borrow::Cow<'_, Self>, crate::error::build_error::BuildError> {
    if <A::Item as crate::rust::ty::Ty>::widens()
      && matches!(self.expr(), crate::domain::ts_module::expr::Expr::Array(_))
    {
      return std::result::Result::Ok(std::borrow::Cow::Owned(Self::from_parts(
        crate::domain::ts_module::expr::Expr::as_type(
          self.expr().clone(),
          <A as crate::rust::ty::Ty>::spelling()?.into_type(),
        ),
        self.refs().to_vec(),
      )));
    }
    std::result::Result::Ok(std::borrow::Cow::Borrowed(self))
  }

  /// `self.includes(item)`: whether the array holds `item`, as a `boolean`.
  ///
  /// `item` is of the array's own element type, exactly, so an item of another type has no call. Elements are compared
  /// as `===` compares them, except that `NaN` is found (`[NaN].includes(NaN)` is `true`), and an object is found
  /// only as itself. It takes no callback for TypeScript to type, so the receiver prints as it was built, with no
  /// assertion. The value reads every declaration the array and the item read, the array's first.
  pub fn includes(
    &self,
    item: &crate::rust::ex::Ex<'s, A::Item>,
  ) -> crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::method_call(
        self.expr().clone(),
        crate::domain::ts_module::member_name::MemberName::fixed("includes"),
        std::vec![item.expr().clone()],
      ),
      [self.refs(), item.refs()].concat(),
    )
  }

  /// `self.slice(start)` or `self.slice(start, end)`: a NEW mutable array of the elements from `start` up to, not
  /// including, `end` (the end of the array when `None`); the array itself is not changed. A negative position counts
  /// from the end, so `queue.slice(-cap)` keeps the last `cap` elements, and every position is clamped to the array, so
  /// one past either end gives what is there, and an empty array gives an empty one. `-0` is `0`: a cap of `0` keeps
  /// EVERY element, where a loop that drops the first element while the length exceeds the cap would keep none.
  /// The value reads every declaration the array and the positions read, the array's first.
  pub fn slice(
    &self,
    start: &crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    end: std::option::Option<&crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_array::TsArray<A::Item>>,
    crate::error::build_error::BuildError,
  > {
    let mut args = std::vec![start.expr().clone()];
    let mut refs = start.refs().to_vec();
    if let std::option::Option::Some(end) = end {
      args.push(end.expr().clone());
      refs.extend_from_slice(end.refs());
    }
    self
      .combinator_receiver()?
      .call_method("slice", args, &refs)
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn array_iteration_readonly_arrays_keep_the_reads_of_each_call()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: call every method on a readonly receiver. Check the reads, and push to both fresh arrays.
    // Justification: a method call must carry the callback and seed's declaration IDs along with its receiver's.
    crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |block| {
        let arrow = block.void_arrow1::<crate::rust::ts_readonly_array::TsReadonlyArray<
          crate::rust::ts_number::TsNumber,
        >, _>("xs", |b, xs| {
          let callback = b.arrow1("item", |inner, item| {
            std::result::Result::Ok(item.strict_eq(&inner.number(1.0)))
          })?;
          let pred = b.constant("pred", &callback)?;
          let action = b.void_arrow1("item", |_, _| std::result::Result::Ok(()))?;
          let visit = b.constant("visit", &action)?;
          let mapped = xs.map(&pred)?;
          let filtered = xs.filter(&pred)?;
          let expected = [xs.refs(), pred.refs()].concat();
          std::assert_eq!(mapped.refs(), expected);
          std::assert_eq!(filtered.refs(), expected);
          let present = b.arrow1(
            "item",
            |b,
             item: &crate::rust::var::Var<
              '_,
              crate::rust::or_undefined::OrUndefined<crate::rust::ts_number::TsNumber>,
            >| { Ok(item.is_undefined().strict_eq(&b.boolean(false))) },
          )?;
          let present = b.constant("present", &present)?;
          std::assert_eq!(
            xs.find(&present)?.refs(),
            [xs.refs(), present.refs()].concat()
          );
          std::assert_eq!(xs.some(&pred)?.refs(), expected);
          std::assert_eq!(xs.every(&pred)?.refs(), expected);
          std::assert_eq!(
            xs.for_each(&visit)?.refs(),
            [xs.refs(), visit.refs()].concat()
          );
          b.run(&mapped.push(&b.boolean(true))?)?;
          b.run(&filtered.push(&b.number(2.0))?)?;
          let callback = b
            .arrow2::<crate::rust::ts_boolean::TsBoolean, crate::rust::ts_number::TsNumber, _, _>(
              ["acc", "item"],
              |inner, acc, item| {
                std::result::Result::Ok(acc.or(&item.strict_eq(&inner.number(1.0))))
              },
            )?;
          let fold = b.constant("fold", &callback)?;
          let seed = b.constant("seed", &b.boolean(false))?;
          std::assert_eq!(
            xs.reduce(&fold, &seed)?.refs(),
            [xs.refs(), fold.refs(), seed.refs()].concat()
          );
          std::result::Result::Ok(())
        })?;
        block.run(&arrow)
      },
    )?;
    std::result::Result::Ok(())
  }

  #[test]
  fn find_never_accepts_a_number_only_predicate() {
    // Test: ask whether the actual find method can be called with a number-only predicate.
    // Justification: the fast printer mutation gate skips trybuild. A widened signature must fail here too.
    type N = crate::rust::ts_number::TsNumber;
    type Rows = crate::rust::ex::Ex<'static, crate::rust::ts_array::TsArray<N>>;
    type Pred =
      crate::rust::ex::Ex<'static, crate::rust::fn1::Fn1<N, crate::rust::ts_boolean::TsBoolean>>;
    type Hit = crate::rust::ex::Ex<'static, crate::rust::or_undefined::OrUndefined<N>>;
    struct Method<F>(F);
    trait AcceptsNumber {
      fn accepts_number(self) -> bool;
    }
    // The extra borrow is the fallback when the actual signature cannot satisfy Fn(&Rows, &Pred).
    impl<F> AcceptsNumber for &&Method<F> {
      fn accepts_number(self) -> bool {
        false
      }
    }
    impl<F: Fn(&Rows, &Pred) -> Result<Hit, crate::error::build_error::BuildError>> AcceptsNumber
      for &Method<F>
    {
      fn accepts_number(self) -> bool {
        true
      }
    }
    assert!(!(&Method(Rows::find)).accepts_number());
  }

  #[test]
  fn a_fresh_receiver_preserves_reads_and_is_asserted_as_its_array_type()
  -> Result<(), crate::error::build_error::BuildError> {
    // Test: mark a literal with a declaration read and require its type ascription to retain that read; a readonly
    // marker's fresh literal is asserted as its own spelling.
    // Justification: skipping a read would let a fresh array escape its scope; every marker gives its spelling (the
    // owner's ruling "Make it total (Recommended)"), and the assertion is the array's own.
    #[cfg(feature = "dom-core")]
    crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        type Mode = crate::rust::dom::core::request_mode::RequestMode;
        let mode = b.constant("mode", &b.literal(Mode::Cors))?;
        let array = b.array(&mode, &[])?;
        assert_eq!(array.combinator_receiver()?.refs(), mode.refs());
        // A readonly marker has its own spelling, even when the model expression is a fresh literal.
        type Readonly = crate::rust::ts_readonly_array::TsReadonlyArray<Mode>;
        let readonly =
          crate::rust::ex::Ex::<Readonly>::from_parts(array.expr().clone(), array.refs().to_vec());
        let asserted = readonly.combinator_receiver()?;
        assert_eq!(
          asserted.expr(),
          &crate::domain::ts_module::expr::Expr::as_type(
            array.expr().clone(),
            <Readonly as crate::rust::ty::Ty>::spelling()?.into_type()
          )
        );
        Ok(())
      },
    )?;
    Ok(())
  }

  #[test]
  fn includes_prints_a_call_with_its_item_on_both_array_markers()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: with `page` declared, a fresh array prints `[1, 2, 3].includes(page)`, a declared one
    // `pages.includes(page)`, and a readonly array parameter `xs.includes(page)` inside its arrow, annotated
    // `readonly number[]`; the TypeScript is pinned.
    // Justification: `includes` is written once over `ArrayOf`, so both markers print the same call; swapping the array
    // and the item asks the other question, and an array literal is a primary, so it prints with no parentheses.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let page = b.constant("page", &b.number(2.0))?;
        let fresh = b.array(&b.number(1.0), &[&b.number(2.0), &b.number(3.0)])?;
        b.constant("listed", &fresh.includes(&page))?;
        let pages = b.constant("pages", &fresh)?;
        b.constant("held", &pages.includes(&page))?;
        let check = b.void_arrow1::<crate::rust::ts_readonly_array::TsReadonlyArray<
          crate::rust::ts_number::TsNumber,
        >, _>("xs", |inner, xs| {
          inner.constant("has", &xs.includes(&page))?;
          std::result::Result::Ok(())
        })?;
        b.constant("check", &check)?;
        std::result::Result::Ok(())
      },
    )?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(module.module()).ts(),
      "(function () {\n  const page = 2;\n  const listed = [1, 2, 3].includes(page);\n  const pages = [1, 2, 3];\n  const held = pages.includes(page);\n  const check = (xs: readonly number[]): void => {\n    const has = xs.includes(page);\n  };\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn an_array_test_keeps_the_reads_of_the_array_and_the_item() {
    // Test: a test built in an `if` body from that body's `inner`, kept and declared after the body closed, is
    // `OutOfScope` naming `inner`, whether `inner` is the array or the item.
    // Justification: the value prints both, so it carries each one's reads to every statement it reaches; a test that
    // dropped one would let a statement outside the body print a name it cannot see.
    for receiver in [true, false] {
      let built = crate::rust::script::Script::iife(
        crate::domain::artifact::script_kind::ScriptKind::Classic,
        crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
        |b| {
          let mut kept = std::option::Option::None;
          b.if_(&b.boolean(true), |inner| {
            kept = std::option::Option::Some(if receiver {
              let read = inner.constant("inner", &inner.array(&inner.number(1.0), &[])?)?;
              read.includes(&inner.number(1.0))
            } else {
              let read = inner.constant("inner", &inner.number(1.0))?;
              inner.array(&inner.number(2.0), &[])?.includes(&read)
            });
            std::result::Result::Ok(())
          })?;
          b.constant("held", &kept.expect("the body runs once"))?;
          std::result::Result::Ok(())
        },
      );
      std::assert_eq!(
        built.err(),
        std::option::Option::Some(crate::error::build_error::BuildError::OutOfScope {
          ident: std::string::String::from("inner"),
        }),
        "receiver {receiver}"
      );
    }
  }

  #[test]
  fn slice_keeps_the_reads_of_its_receiver_and_positions_and_types_a_fresh_widening_receiver()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a slice reads its receiver's, its start's and its end's declarations, in that order, and on a readonly
    // parameter it prints `xs.slice(start, end)`; with `dom-core`, a fresh array of a literal type is asserted to its
    // type before `.slice`, as a combinator's receiver is.
    // Justification: a position read after its scope closed must be refused when the slice is used, and a bare literal
    // receiver would be inferred `string[]`, which a `RequestMode[]` cannot hold.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let start = b.constant("start", &b.number(1.0))?;
        let end = b.constant("end", &b.number(2.0))?;
        let arrow = b.void_arrow1::<crate::rust::ts_readonly_array::TsReadonlyArray<
          crate::rust::ts_number::TsNumber,
        >, _>("xs", |b, xs| {
          let part = xs.slice(&start, std::option::Option::Some(&end))?;
          std::assert_eq!(part.refs(), [xs.refs(), start.refs(), end.refs()].concat());
          std::assert_eq!(
            xs.slice(&start, std::option::Option::None)?.refs(),
            [xs.refs(), start.refs()].concat()
          );
          b.constant("part", &part)?;
          std::result::Result::Ok(())
        })?;
        b.constant("cut", &arrow)?;
        #[cfg(feature = "dom-core")]
        {
          type Mode = crate::rust::dom::core::request_mode::RequestMode;
          let modes = b.array(&b.literal(Mode::Cors), &[])?;
          b.constant("modes", &modes.slice(&start, std::option::Option::None)?)?;
        }
        std::result::Result::Ok(())
      },
    )?;
    let ts = crate::domain::compile_native::compile_native(module.module())
      .ts()
      .to_owned();
    std::assert!(
      ts.contains("    const part = xs.slice(start, end);\n"),
      "{ts}"
    );
    #[cfg(feature = "dom-core")]
    std::assert!(
      ts.contains("  const modes = (['cors'] as RequestMode[]).slice(start);\n"),
      "{ts}"
    );
    std::result::Result::Ok(())
  }
}
