//! The value delivered by promise resolution to an await or a fulfilment handler.
//!
//! Revision History
//! - 2026-11-28T22:15:43Z @AI(typewright-v1 TW-11 typed async, on the owner's ruling "Expression body when it can"): NEW.
//! - 2026-11-29T17:42:34Z @AI(typewright-v1 typed fixes, on the owner's ruling "Settled payloads only (Recommended)"): Resolve ordinary values, functions, unions and records whose entries cannot be called.
//! - 2026-11-29T18:45:21Z @AI(typewright-v1 TW-7 string or URL, on the owner's ruling "Settled payloads only (Recommended)"): A string or a URL object is settled data.
//! - 2026-11-29T20:10:57Z @AI(typewright-v1 TW-7 string or Algorithm, on the owner's ruling "Structural name (Recommended)"): settle the algorithm identifier and admit it as a non-callable record entry.
//! - 2026-11-29T21:31:02Z @AI(typewright-v1 TW-7 string or URLPatternInit, on the owner's ruling "Structural name (Recommended)"): settle the URL pattern input and admit it as a non-callable record entry.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-10T13:22:02Z @AI(typewright-v1 G11-G14 for the STC popup, on the owner's word "CODE EVERYTHING WE CAN!"): `JsonValue` is settled data, appended last (G15): `chrome.storage.local.get`'s promise of JSON data takes a `then` handler of exactly a `JsonValue`; a test, appended last.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `AnyFunction`'s settlement removed with the marker; the tests' callable entry is `Fn0<number>`, which settles as itself and is not `NonCallable`, as `AnyFunction` was.

/// The value after JavaScript recursively adopts promises. The marker set is sealed by `Ty`.
pub trait Awaited: crate::rust::ty::Ty {
  /// The value delivered on fulfilment.
  type Value: crate::rust::ty::Ty;
}

impl Awaited for crate::rust::ts_void::TsVoid {
  type Value = Self;
}

impl Awaited for crate::rust::ts_number::TsNumber {
  type Value = Self;
}

impl Awaited for crate::rust::ts_string::TsString {
  type Value = Self;
}

impl Awaited for crate::rust::ts_boolean::TsBoolean {
  type Value = Self;
}

impl Awaited for crate::rust::unknown::Unknown {
  type Value = Self;
}

impl<T: crate::rust::ty::Ty> Awaited for crate::rust::ts_array::TsArray<T> {
  type Value = Self;
}

impl<T: crate::rust::ty::Ty> Awaited for crate::rust::ts_readonly_array::TsReadonlyArray<T> {
  type Value = Self;
}

// The DOM classes in the vendored declaration have no callable `then`.
impl<T: crate::rust::instance_class::InstanceClass> Awaited for T {
  type Value = Self;
}

impl<T: Awaited> Awaited for crate::rust::promise::Promise<T> {
  type Value = T::Value;
}

impl<T: crate::rust::ty::Ty> Awaited for crate::rust::ts_map::TsMap<T> {
  type Value = Self;
}

impl<T: crate::rust::non_null::NonNull + Awaited> Awaited for crate::rust::nullable::Nullable<T>
where
  T::Value: crate::rust::non_null::NonNull,
{
  type Value = crate::rust::nullable::Nullable<T::Value>;
}

impl<T: crate::rust::non_null::NonNull + Awaited> Awaited
  for crate::rust::or_undefined::OrUndefined<T>
where
  T::Value: crate::rust::non_null::NonNull,
{
  type Value = crate::rust::or_undefined::OrUndefined<T::Value>;
}

macro_rules! settled_data {
  ($($ty:ty),+ $(,)?) => { $(
    impl crate::rust::awaited::Awaited for $ty {
      type Value = Self;
    }
    impl crate::rust::non_callable::NonCallable for $ty {}
  )+ };
}

settled_data!(crate::rust::document::Document);
settled_data!(crate::rust::event_target::EventTarget);
settled_data!(crate::rust::global_this::GlobalThis);
#[cfg(feature = "dom-core")]
settled_data!(crate::rust::string_or_number::StringOrNumber);
#[cfg(feature = "dom-core")]
settled_data!(crate::rust::string_or_boolean::StringOrBoolean);
#[cfg(feature = "dom-css")]
settled_data!(crate::rust::number_or_css_numeric_value::NumberOrCssNumericValue);
#[cfg(feature = "dom-net")]
settled_data!(crate::rust::string_or_url::StringOrUrl);
#[cfg(feature = "dom-crypto")]
settled_data!(crate::rust::string_or_algorithm::StringOrAlgorithm);
#[cfg(feature = "dom-core")]
settled_data!(crate::rust::string_or_url_pattern_init::StringOrUrlPatternInit);

impl<T: crate::rust::non_callable::NonCallable> Awaited for crate::rust::ts_record::TsRecord<T> {
  type Value = Self;
}

macro_rules! settled_function {
  ($module:ident::$function:ident<$($param:ident),+>) => {
    impl<$($param: crate::rust::ty::Ty),+> Awaited for crate::rust::$module::$function<$($param),+> {
      type Value = Self;
    }
  };
}

settled_function!(fn0::Fn0<R>);
settled_function!(fn1::Fn1<A, R>);
settled_function!(fn2::Fn2<A, B, R>);
settled_function!(fn3::Fn3<A, B, C, R>);
settled_function!(fn4::Fn4<A, B, C, D, R>);
settled_function!(fn5::Fn5<A, B, C, D, E, R>);

#[cfg(feature = "dom-core")]
impl<C: crate::rust::instance_class::InstanceClass> Awaited for crate::rust::class_of::ClassOf<C> {
  type Value = Self;
}

#[cfg(feature = "dom-core")]
impl<T: crate::rust::non_null::NonNull + Awaited<Value = T>> Awaited
  for crate::rust::value_or_array::ValueOrArray<T>
{
  type Value = Self;
}

#[cfg(feature = "dom-core")]
impl<T: crate::rust::boolean_dictionary::BooleanDictionary> Awaited
  for crate::rust::value_or_boolean::ValueOrBoolean<T>
{
  type Value = Self;
}

// JSON data: JSON has no function, so a parsed value (or what `chrome.storage` resolves to) is never a thenable and
// settles as itself, and is never called as a record entry.
settled_data!(crate::rust::json_value::JsonValue);

#[cfg(test)]
mod tests {
  #[test]
  fn resolution_unwraps_promises_and_preserves_containers() {
    // Test: check the associated Rust type before and after resolving nested promises.
    // Justification: returning a promise adopts it recursively, while arrays retain their promised elements.
    fn equals<T: super::Awaited, U: crate::rust::ty::Ty>() -> bool {
      std::any::TypeId::of::<T::Value>() == std::any::TypeId::of::<U>()
    }
    type N = crate::rust::ts_number::TsNumber;
    type P = crate::rust::promise::Promise<N>;
    type A = crate::rust::ts_array::TsArray<P>;
    type Readonly = crate::rust::ts_readonly_array::TsReadonlyArray<P>;
    type Map = crate::rust::ts_map::TsMap<P>;
    type V = crate::rust::ts_void::TsVoid;
    type B = crate::rust::ts_boolean::TsBoolean;
    type S = crate::rust::ts_string::TsString;
    type U = crate::rust::unknown::Unknown;
    type E = crate::rust::element::Element;
    std::assert!(equals::<V, V>());
    std::assert!(equals::<B, B>());
    std::assert!(equals::<S, S>());
    std::assert!(equals::<U, U>());
    std::assert!(equals::<E, E>());
    std::assert!(equals::<crate::rust::promise::Promise<P>, N>());
    std::assert!(equals::<A, A>());
    std::assert!(equals::<Readonly, Readonly>());
    std::assert!(equals::<Map, Map>());
    std::assert!(equals::<
      crate::rust::nullable::Nullable<P>,
      crate::rust::nullable::Nullable<N>,
    >());
    std::assert!(equals::<
      crate::rust::or_undefined::OrUndefined<P>,
      crate::rust::or_undefined::OrUndefined<N>,
    >());
  }

  #[test]
  fn ordinary_payloads_have_identity_resolution() {
    // Test: check each additional kind of settled payload, including records whose values may themselves be promises.
    // Justification: admitting ordinary .then calls requires the associated value to be exactly the original marker.
    fn identity<T: super::Awaited>() -> bool {
      std::any::TypeId::of::<T>() == std::any::TypeId::of::<T::Value>()
    }
    type N = crate::rust::ts_number::TsNumber;
    type Record<T> = crate::rust::ts_record::TsRecord<T>;
    assert!(identity::<crate::rust::document::Document>());
    assert!(identity::<crate::rust::event_target::EventTarget>());
    assert!(identity::<crate::rust::global_this::GlobalThis>());
    assert!(identity::<crate::rust::fn0::Fn0<N>>());
    assert!(identity::<crate::rust::fn1::Fn1<N, N>>());
    assert!(identity::<crate::rust::fn2::Fn2<N, N, N>>());
    assert!(identity::<crate::rust::fn3::Fn3<N, N, N, N>>());
    assert!(identity::<crate::rust::fn4::Fn4<N, N, N, N, N>>());
    assert!(identity::<crate::rust::fn5::Fn5<N, N, N, N, N, N>>());
    assert!(identity::<Record<crate::rust::promise::Promise<N>>>());
    #[cfg(feature = "dom-core")]
    {
      assert!(identity::<crate::rust::dom::core::request_mode::RequestMode>());
      assert!(identity::<crate::rust::dom::core::request_init::RequestInit>());
      assert!(identity::<
        crate::rust::class_of::ClassOf<crate::rust::element::Element>,
      >());
      assert!(identity::<crate::rust::value_or_array::ValueOrArray<N>>());
      assert!(identity::<crate::rust::string_or_number::StringOrNumber>());
      assert!(identity::<crate::rust::string_or_boolean::StringOrBoolean>());
      assert!(identity::<
        crate::rust::value_or_boolean::ValueOrBoolean<
          crate::rust::dom::core::scroll_into_view_options::ScrollIntoViewOptions,
        >,
      >());
    }
    #[cfg(feature = "dom-css")]
    assert!(identity::<
      crate::rust::number_or_css_numeric_value::NumberOrCssNumericValue,
    >());
    #[cfg(feature = "dom-net")]
    assert!(identity::<crate::rust::string_or_url::StringOrUrl>());
  }

  #[test]
  fn direct_then_is_absent_for_payloads_that_can_be_adopted() {
    // Test: a callable then entry, an adopted union arm or a promise cannot reach the direct emitter.
    // Justification: the printer mutation gate must notice a weakened bound even while it skips the UI suite.
    type N = crate::rust::ts_number::TsNumber;
    type P<T> = crate::rust::promise::Promise<T>;
    type Record<T> = crate::rust::ts_record::TsRecord<T>;
    type F = crate::rust::fn0::Fn0<N>;
    type Handler<T> = crate::rust::fn1::Fn1<T, crate::rust::ts_void::TsVoid>;
    // An available inherent method wins over this test-only fallback and returns Ok.
    trait MissingThen<'s, T: crate::rust::ty::Ty> {
      fn then(&self, _: &crate::rust::ex::Ex<'s, Handler<T>>) -> Result<(), ()> {
        Err(())
      }
    }
    impl<'s, T: crate::rust::ty::Ty> MissingThen<'s, T> for crate::rust::ex::Ex<'s, P<T>> {}
    fn expr<T: crate::rust::ty::Ty>() -> crate::rust::ex::Ex<'static, T> {
      crate::rust::ex::Ex::from_parts(crate::domain::ts_module::expr::Expr::undefined(), vec![])
    }
    macro_rules! record_accepts {
      ($($entry:ty),+ $(,)?) => { $(
        assert!(expr::<P<Record<$entry>>>().then(&expr()).is_ok(), stringify!($entry));
      )+ };
    }
    record_accepts!(
      crate::rust::ts_void::TsVoid,
      crate::rust::ts_boolean::TsBoolean,
      N,
      crate::rust::ts_string::TsString,
      crate::rust::element::Element,
      crate::rust::document::Document,
      P<F>,
      crate::rust::ts_array::TsArray<F>,
      crate::rust::ts_readonly_array::TsReadonlyArray<F>,
      crate::rust::ts_map::TsMap<F>,
      Record<F>,
      crate::rust::nullable::Nullable<N>,
      crate::rust::or_undefined::OrUndefined<N>,
    );
    #[cfg(feature = "dom-core")]
    record_accepts!(
      crate::rust::dom::core::request_mode::RequestMode,
      crate::rust::value_or_array::ValueOrArray<N>,
      crate::rust::value_or_boolean::ValueOrBoolean<
        crate::rust::dom::core::scroll_into_view_options::ScrollIntoViewOptions,
      >,
    );
    #[cfg(feature = "dom-crypto")]
    record_accepts!(crate::rust::string_or_algorithm::StringOrAlgorithm);
    #[cfg(feature = "dom-core")]
    record_accepts!(crate::rust::string_or_url_pattern_init::StringOrUrlPatternInit);
    assert!(expr::<P<P<N>>>().then(&expr::<Handler<P<N>>>()).is_err());
    assert!(
      expr::<P<Record<F>>>()
        .then(&expr::<Handler<Record<F>>>())
        .is_err()
    );
    assert!(
      expr::<P<Record<crate::rust::unknown::Unknown>>>()
        .then(&expr())
        .is_err()
    );
    assert!(
      expr::<P<Record<crate::rust::nullable::Nullable<F>>>>()
        .then(&expr())
        .is_err()
    );
    assert!(
      expr::<P<Record<crate::rust::or_undefined::OrUndefined<F>>>>()
        .then(&expr())
        .is_err()
    );
    #[cfg(feature = "dom-core")]
    {
      assert!(
        expr::<P<crate::rust::value_or_array::ValueOrArray<P<N>>>>()
          .then(&expr())
          .is_err()
      );
      assert!(
        expr::<P<Record<crate::rust::value_or_array::ValueOrArray<F>>>>()
          .then(&expr())
          .is_err()
      );
    }
  }

  #[test]
  fn json_data_settles_as_itself() {
    // Test: `JsonValue` and a record of it resolve to themselves.
    // Justification: `chrome.storage.local.get` resolves to JSON data, so its `then` handler must take exactly a
    // `JsonValue`; JSON holds no function, so no value of it is a thenable that promise resolution would adopt.
    fn identity<T: super::Awaited>() -> bool {
      std::any::TypeId::of::<T>() == std::any::TypeId::of::<T::Value>()
    }
    assert!(identity::<crate::rust::json_value::JsonValue>());
    assert!(identity::<
      crate::rust::ts_record::TsRecord<crate::rust::json_value::JsonValue>,
    >());
  }
}
