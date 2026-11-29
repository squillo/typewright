//! Typed operations shared by mutable and readonly arrays.
//!
//! Revision History
//! - 2026-11-28T20:38:57Z @AI(PRD-875-EXT iteration landing I3, on Scott's ruling "Full combinator set"): NEW.
//! - 2026-11-29T17:38:20Z @AI(PRD-875-EXT typed fixes, on Scott's ruling "Predicate takes T | undefined"): Type the find predicate for holes and ascribe fresh widening combinator receivers.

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

  /// Gives a fresh widening literal its proven array type before TypeScript checks the callback.
  fn combinator_receiver(
    &self,
  ) -> std::result::Result<std::borrow::Cow<'_, Self>, crate::error::build_error::BuildError> {
    if <A::Item as crate::rust::ty::Ty>::widens()
      && matches!(self.expr(), crate::domain::ts_module::expr::Expr::Array(_))
    {
      let ty =
        A::ts_type().ok_or_else(|| crate::error::build_error::BuildError::Unannotatable {
          ident: std::string::String::from("array receiver"),
        })?;
      return std::result::Result::Ok(std::borrow::Cow::Owned(Self::from_parts(
        crate::domain::ts_module::expr::Expr::as_type(self.expr().clone(), ty),
        self.refs().to_vec(),
      )));
    }
    std::result::Result::Ok(std::borrow::Cow::Borrowed(self))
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
  fn a_fresh_receiver_preserves_reads_and_refuses_a_missing_annotation()
  -> Result<(), crate::error::build_error::BuildError> {
    // Test: mark a literal with a declaration read and require its type ascription to retain that read.
    // Justification: skipping a read would let a fresh array escape its scope. An unspellable type must refuse.
    enum Unspelled {}
    impl crate::rust::seal::Seal for Unspelled {}
    impl crate::rust::ty::Ty for Unspelled {
      fn ts_type() -> Option<crate::domain::ts_module::types::TsType> {
        None
      }
      fn widens() -> bool {
        true
      }
    }
    type UnspelledArray = crate::rust::ts_array::TsArray<Unspelled>;
    let array = crate::rust::ex::Ex::<UnspelledArray>::from_parts(
      crate::domain::ts_module::expr::Expr::array(vec![]),
      vec![],
    );
    assert_eq!(
      array.combinator_receiver().unwrap_err(),
      crate::error::build_error::BuildError::Unannotatable {
        ident: "array receiver".into()
      }
    );
    #[cfg(feature = "dom-core")]
    crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        type Mode = crate::rust::dom::core::request_mode::RequestMode;
        let mode = b.constant("mode", &b.literal(Mode::Cors))?;
        let array = b.array(&mode, &[]);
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
            <Readonly as crate::rust::ty::Ty>::ts_type().expect("RequestMode has a spelling")
          )
        );
        Ok(())
      },
    )?;
    Ok(())
  }
}
