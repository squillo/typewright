//! Typed operations shared by mutable and readonly arrays.
//!
//! Revision History
//! - 2026-11-28T20:38:57Z @AI(PRD-875-EXT iteration landing I3, on Scott's ruling "Full combinator set"): NEW.

/// An array whose elements all have the same type. Only the two array markers implement it.
pub trait ArrayOf: crate::rust::ty::Ty {
  /// The element passed to the callback.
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

  /// Reads the first match. `Block::guard_defined` checks that it exists.
  pub fn find(
    &self,
    callback: &crate::rust::ex::Ex<
      's,
      crate::rust::fn1::Fn1<A::Item, crate::rust::ts_boolean::TsBoolean>,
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
    self.call_method(
      "reduce",
      std::vec![callback.expr().clone(), initial.expr().clone()],
      &[callback.refs(), initial.refs()].concat(),
    )
  }

  fn apply_item<U: crate::rust::ty::Ty, V: crate::rust::ty::Ty>(
    &self,
    method: &str,
    callback: &crate::rust::ex::Ex<'s, crate::rust::fn1::Fn1<A::Item, U>>,
  ) -> std::result::Result<crate::rust::ex::Ex<'s, V>, crate::error::build_error::BuildError> {
    self.call_method(method, std::vec![callback.expr().clone()], callback.refs())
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
          std::assert_eq!(xs.find(&pred)?.refs(), expected);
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
}
