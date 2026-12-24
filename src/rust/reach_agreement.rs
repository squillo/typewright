//! `reach_agreement`: every marker's reach (`Ambient::Reach`) against the audit of its spelling.
//!
//! A foreign global is declared for a place where its type's reach admits it (`PlacesAdmit`): a `DomOnly` type only
//! where there is a DOM. The run-time audit (`audit::ty`) is the backstop, so the two must agree: a type is `DomOnly`
//! exactly when the audit refuses its spelling in an environment with no DOM, and the audit admits every spelling
//! where there is a DOM. A reach the audit disagrees with either refuses at `cargo check` a declaration TypeScript
//! accepts, or lets one compile that the build then refuses. `agrees` checks one type, and the test checks the hand
//! markers, a composite of each kind with a `DomOnly` part in each position, a state record and a namespace written by
//! their macros, and every generated marker (`dom_reach::checks`). A second test checks `PlacesAdmit` itself, each
//! place and tuple of places against the audit in each of its environments.
//!
//! Revision History
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's rulings "B: Ambient+Reach (Recommended)" and "Yes, all of them (Recommended)"): NEW.
//! - 2026-12-24T22:31:58Z @AI(typewright-v1 0.2.0 Phase C C+D, fix forward from the M1 release gate on b43737f): the test's closed set is `open` and `closed`, two texts of different lengths, so row G8L06's mutant (`has_duplicate` comparing lengths only) still compiles and is judged; no expected value changes.

/// Whether `T`'s reach agrees with the audit of its spelling in every environment: admitted where its reach is
/// `Everywhere` or the environment has the DOM, refused otherwise. `Err` names the type and the first environment
/// that disagrees, or says the type has no plain spelling.
pub(crate) fn agrees<T: crate::rust::ambient::Ambient>()
-> std::result::Result<(), std::string::String> {
  let name = std::any::type_name::<T>();
  let ty = T::ts_type().ok_or_else(|| std::format!("`{name}` has no plain spelling"))?;
  let dom_only = <T::Reach as crate::rust::reach::Reach>::DOM_ONLY;
  crate::domain::environment::target_environment::Environment::ALL
    .iter()
    .try_for_each(|&environment| {
      let reached = !dom_only
        || crate::domain::environment::environment_profile::EnvironmentProfile::of(environment)
          .has(crate::domain::environment::capability::Capability::Dom);
      let admitted = crate::domain::environment::audit::ty(&ty, environment).is_ok();
      if reached == admitted {
        std::result::Result::Ok(())
      } else {
        std::result::Result::Err(std::format!(
          "`{name}` is {} but the audit {} it in {}",
          if dom_only { "DomOnly" } else { "Everywhere" },
          if admitted { "admits" } else { "refuses" },
          environment.name()
        ))
      }
    })
}

#[cfg(test)]
mod tests {
  crate::literal_enum! {
    /// A closed set of two texts.
    pub enum Mode { Open = "open", Closed = "closed" }
  }

  crate::state_record! {
    /// A record of a worker's types.
    pub struct Plain {
      pub label: crate::rust::ts_string::TsString,
      pub count: crate::rust::ts_number::TsNumber,
    }
  }

  crate::state_record! {
    /// A record whose last field is an element.
    pub struct Held {
      pub label: crate::rust::ts_string::TsString,
      pub video: crate::rust::html_video_element::HtmlVideoElement,
    }
  }

  crate::state_record! {
    /// A record whose first field is an element.
    pub struct Leading {
      pub video: crate::rust::html_video_element::HtmlVideoElement,
      pub label: crate::rust::ts_string::TsString,
    }
  }

  /// A contract of a worker's functions.
  pub struct Tools;

  crate::module_contract! {
    impl ModuleContract for Tools {
      exports = [Count];
    }
  }

  /// A function of numbers.
  pub struct Count;

  crate::module_export! {
    impl ModuleExport for Count {
      type Contract = Tools;
      type Signature = crate::rust::fn1::Fn1<crate::rust::ts_number::TsNumber, crate::rust::ts_number::TsNumber>;
      const NAME = "count";
    }
  }

  /// A contract whose second export takes an element.
  pub struct Widgets;

  crate::module_contract! {
    impl ModuleContract for Widgets {
      exports = [Label, Mount];
    }
  }

  /// A function of strings.
  pub struct Label;

  crate::module_export! {
    impl ModuleExport for Label {
      type Contract = Widgets;
      type Signature = crate::rust::fn0::Fn0<crate::rust::ts_string::TsString>;
      const NAME = "label";
    }
  }

  /// A function of an element.
  pub struct Mount;

  crate::module_export! {
    impl ModuleExport for Mount {
      type Contract = Widgets;
      type Signature = crate::rust::fn1::Fn1<crate::rust::element::Element, crate::rust::ts_void::TsVoid>;
      const NAME = "mount";
    }
  }

  /// A contract whose first export takes an element.
  pub struct Panels;

  crate::module_contract! {
    impl ModuleContract for Panels {
      exports = [Attach, Title];
    }
  }

  /// A function of an element.
  pub struct Attach;

  crate::module_export! {
    impl ModuleExport for Attach {
      type Contract = Panels;
      type Signature =
        crate::rust::fn1::Fn1<crate::rust::html_element::HtmlElement, crate::rust::ts_void::TsVoid>;
      const NAME = "attach";
    }
  }

  /// A function of strings.
  pub struct Title;

  crate::module_export! {
    impl ModuleExport for Title {
      type Contract = Panels;
      type Signature = crate::rust::fn0::Fn0<crate::rust::ts_string::TsString>;
      const NAME = "title";
    }
  }

  type Text = crate::rust::ts_string::TsString;
  type Video = crate::rust::html_video_element::HtmlVideoElement;
  type Check = fn() -> std::result::Result<(), std::string::String>;

  /// The hand markers, and a composite of each kind of a worker's type and with an element in each position.
  const HAND: &[Check] = &[
    super::agrees::<crate::rust::ts_null::TsNull>,
    super::agrees::<crate::rust::ts_number::TsNumber>,
    super::agrees::<Text>,
    super::agrees::<crate::rust::ts_boolean::TsBoolean>,
    super::agrees::<crate::rust::ts_void::TsVoid>,
    super::agrees::<crate::rust::unknown::Unknown>,
    super::agrees::<crate::rust::json_value::JsonValue>,
    super::agrees::<crate::rust::json_number::JsonNumber>,
    super::agrees::<crate::rust::interval_id::IntervalId>,
    super::agrees::<crate::rust::timeout_id::TimeoutId>,
    super::agrees::<crate::rust::global_this::GlobalThis>,
    super::agrees::<crate::rust::in_walk::InWalk>,
    super::agrees::<crate::rust::event_target::EventTarget>,
    super::agrees::<crate::rust::event::Event>,
    super::agrees::<crate::rust::runtime_port::RuntimePort>,
    super::agrees::<crate::rust::document::Document>,
    super::agrees::<crate::rust::element::Element>,
    super::agrees::<crate::rust::html_element::HtmlElement>,
    super::agrees::<Video>,
    super::agrees::<crate::rust::mouse_event::MouseEvent>,
    super::agrees::<crate::rust::nullable::Nullable<Text>>,
    super::agrees::<crate::rust::nullable::Nullable<Video>>,
    super::agrees::<crate::rust::or_undefined::OrUndefined<Text>>,
    super::agrees::<crate::rust::or_undefined::OrUndefined<Video>>,
    super::agrees::<crate::rust::ts_array::TsArray<Text>>,
    super::agrees::<crate::rust::ts_array::TsArray<Video>>,
    super::agrees::<crate::rust::ts_readonly_array::TsReadonlyArray<Text>>,
    super::agrees::<crate::rust::ts_readonly_array::TsReadonlyArray<Video>>,
    super::agrees::<crate::rust::ts_record::TsRecord<Text>>,
    super::agrees::<crate::rust::ts_record::TsRecord<Video>>,
    super::agrees::<crate::rust::ts_map::TsMap<Text>>,
    super::agrees::<crate::rust::ts_map::TsMap<Video>>,
    super::agrees::<crate::rust::ts_set::TsSet<Text>>,
    super::agrees::<crate::rust::ts_set::TsSet<Video>>,
    super::agrees::<crate::rust::promise::Promise<Text>>,
    super::agrees::<crate::rust::promise::Promise<Video>>,
    super::agrees::<crate::rust::literal::Literal<Mode>>,
    super::agrees::<crate::rust::fn0::Fn0<Text>>,
    super::agrees::<crate::rust::fn0::Fn0<Video>>,
    super::agrees::<crate::rust::fn1::Fn1<Text, Text>>,
    super::agrees::<crate::rust::fn1::Fn1<Video, Text>>,
    super::agrees::<crate::rust::fn1::Fn1<Text, Video>>,
    super::agrees::<crate::rust::fn2::Fn2<Text, Text, Text>>,
    super::agrees::<crate::rust::fn2::Fn2<Video, Text, Text>>,
    super::agrees::<crate::rust::fn2::Fn2<Text, Video, Text>>,
    super::agrees::<crate::rust::fn2::Fn2<Text, Text, Video>>,
    super::agrees::<crate::rust::fn3::Fn3<Text, Text, Text, Text>>,
    super::agrees::<crate::rust::fn3::Fn3<Video, Text, Text, Text>>,
    super::agrees::<crate::rust::fn3::Fn3<Text, Video, Text, Text>>,
    super::agrees::<crate::rust::fn3::Fn3<Text, Text, Video, Text>>,
    super::agrees::<crate::rust::fn3::Fn3<Text, Text, Text, Video>>,
    super::agrees::<crate::rust::fn4::Fn4<Text, Text, Text, Text, Text>>,
    super::agrees::<crate::rust::fn4::Fn4<Video, Text, Text, Text, Text>>,
    super::agrees::<crate::rust::fn4::Fn4<Text, Video, Text, Text, Text>>,
    super::agrees::<crate::rust::fn4::Fn4<Text, Text, Video, Text, Text>>,
    super::agrees::<crate::rust::fn4::Fn4<Text, Text, Text, Video, Text>>,
    super::agrees::<crate::rust::fn4::Fn4<Text, Text, Text, Text, Video>>,
    super::agrees::<crate::rust::fn5::Fn5<Text, Text, Text, Text, Text, Text>>,
    super::agrees::<crate::rust::fn5::Fn5<Video, Text, Text, Text, Text, Text>>,
    super::agrees::<crate::rust::fn5::Fn5<Text, Video, Text, Text, Text, Text>>,
    super::agrees::<crate::rust::fn5::Fn5<Text, Text, Video, Text, Text, Text>>,
    super::agrees::<crate::rust::fn5::Fn5<Text, Text, Text, Video, Text, Text>>,
    super::agrees::<crate::rust::fn5::Fn5<Text, Text, Text, Text, Video, Text>>,
    super::agrees::<crate::rust::fn5::Fn5<Text, Text, Text, Text, Text, Video>>,
    super::agrees::<crate::rust::state::State<Plain>>,
    super::agrees::<crate::rust::state::State<Held>>,
    super::agrees::<crate::rust::state::State<Leading>>,
    super::agrees::<crate::rust::namespace::Namespace<Tools>>,
    super::agrees::<crate::rust::namespace::Namespace<Widgets>>,
    super::agrees::<crate::rust::namespace::Namespace<Panels>>,
  ];

  /// The hand markers and composites of the DOM core.
  #[cfg(feature = "dom-core")]
  const CORE: &[Check] = &[
    super::agrees::<crate::rust::class_of::ClassOf<crate::rust::event::Event>>,
    super::agrees::<crate::rust::class_of::ClassOf<Video>>,
    super::agrees::<crate::rust::value_or_array::ValueOrArray<Text>>,
    super::agrees::<crate::rust::value_or_array::ValueOrArray<Video>>,
    super::agrees::<
      crate::rust::value_or_boolean::ValueOrBoolean<
        crate::rust::dom::core::event_listener_options::EventListenerOptions,
      >,
    >,
    super::agrees::<
      crate::rust::value_or_boolean::ValueOrBoolean<
        crate::rust::dom::core::scroll_into_view_options::ScrollIntoViewOptions,
      >,
    >,
    super::agrees::<crate::rust::made::Made<Text>>,
    super::agrees::<crate::rust::made::Made<Video>>,
    super::agrees::<crate::rust::tagged::Tagged<crate::rust::dom::tags::ATag>>,
    super::agrees::<crate::rust::string_or_number::StringOrNumber>,
    super::agrees::<crate::rust::string_or_boolean::StringOrBoolean>,
    super::agrees::<crate::rust::string_or_url_pattern_init::StringOrUrlPatternInit>,
  ];

  /// The hand marker of the CSS area.
  #[cfg(feature = "dom-css")]
  const CSS: &[Check] =
    &[super::agrees::<crate::rust::number_or_css_numeric_value::NumberOrCssNumericValue>];

  /// The hand marker of the net area.
  #[cfg(feature = "dom-net")]
  const NET: &[Check] = &[super::agrees::<crate::rust::string_or_url::StringOrUrl>];

  /// The hand marker of the crypto area.
  #[cfg(feature = "dom-crypto")]
  const CRYPTO: &[Check] = &[super::agrees::<crate::rust::string_or_algorithm::StringOrAlgorithm>];

  #[test]
  fn the_reach_agrees_with_the_audit() {
    // Test: each hand marker, a composite of each kind over a string and over an element in each of its positions
    // (`ClassOf`, `Tagged` and `Made` too), a literal set, state records of a worker's types and with an element
    // first or last, and namespaces whose exports are a worker's or take an element first or last, and every
    // generated marker of the areas that are on: each reach agrees with the audit of its spelling in all four
    // environments. With every area on, the generated markers' checks are 1478 markers and the two collections.
    // Justification: a reach is the compile-time form of the audit a foreign global's declaration runs; one that
    // disagrees refuses a declaration TypeScript accepts, or compiles one the build then refuses, and a composite
    // that joined its parts' reaches wrongly would hide an element in one position.
    let areas: &[&[Check]] = &[
      HAND,
      #[cfg(feature = "dom-core")]
      CORE,
      #[cfg(feature = "dom-css")]
      CSS,
      #[cfg(feature = "dom-net")]
      NET,
      #[cfg(feature = "dom-crypto")]
      CRYPTO,
    ];
    let generated = crate::rust::dom_reach::checks();
    #[cfg(feature = "dom-all")]
    std::assert_eq!(generated.len(), 1480);
    let disagreements: std::vec::Vec<std::string::String> = areas
      .concat()
      .into_iter()
      .chain(generated)
      .filter_map(|check| check().err())
      .collect();
    std::assert!(disagreements.is_empty(), "{}", disagreements.join("\n"));
  }

  /// `Admission::<P, T>::ADMITS` where `P: PlacesAdmit<T>`: this inherent const, which path resolution finds before
  /// `Refused`'s wherever its bound holds.
  pub struct Admission<P, T>(std::marker::PhantomData<fn() -> (P, T)>);

  impl<P: crate::rust::places_admit::PlacesAdmit<T>, T> Admission<P, T> {
    /// `P` admits `T`.
    pub const ADMITS: bool = true;
  }

  /// `Admission::<P, T>::ADMITS` where `P` does not admit `T`: the inherent const's bound fails, so this one is found.
  pub trait Refused {
    /// `P` does not admit `T`.
    const ADMITS: bool = false;
  }

  impl<P, T> Refused for Admission<P, T> {}

  /// The name of the pair `$places` and `$ty`, whether `$places` admits `$ty` (`Admission`), and whether the audit
  /// admits `$ty`'s spelling in every environment of `$places`.
  macro_rules! admission {
    ($places:ty, $ty:ty) => {
      (
        std::any::type_name::<($places, $ty)>(),
        Admission::<$places, $ty>::ADMITS,
        <$places as crate::rust::places_seal::PlacesSeal>::ENVIRONMENTS
          .iter()
          .all(|&environment| {
            <$ty as crate::rust::ty::Ty>::ts_type()
              .is_some_and(|ty| crate::domain::environment::audit::ty(&ty, environment).is_ok())
          }),
      )
    };
  }

  #[cfg(feature = "serde-trace")]
  crate::data_record! {
    #[derive(serde::Deserialize, serde::Serialize)]
    pub struct Sheet {
      pub title: String,
    }
  }

  #[test]
  fn each_place_set_admits_exactly_what_the_audit_admits_in_every_one_of_its_environments() {
    // Test: each place alone, and tuples of two to four places with the one with no DOM in each position, admit a
    // string, an element and a function giving an element exactly where the audit admits the type's spelling in
    // every one of their environments; with `serde-trace`, no place admits a decoded record, which has no plain
    // spelling. Some pairs are admitted and some are not.
    // Justification: `PlacesAdmit` is what a foreign global's constructors ask; a tuple that left a place's bound
    // out, or a place that left out `Ambient` or `WithoutDom`, would compile a declaration the build then refuses.
    // A tuple here may name a place twice, as `Places` refuses only for a foreign global, so that a place with no
    // DOM can stand alone among places that have one.
    type Page = crate::rust::in_page::InPage;
    type Script = crate::rust::in_content_script::InContentScript;
    type Service = crate::rust::in_service_worker::InServiceWorker;
    type Worker = crate::rust::in_worker::InWorker;
    type Shows = crate::rust::fn1::Fn1<Text, Video>;
    let rows = std::vec![
      admission!(Page, Text),
      admission!(Page, Video),
      admission!(Page, Shows),
      admission!(Script, Video),
      admission!(Service, Text),
      admission!(Service, Video),
      admission!(Worker, Text),
      admission!(Worker, Video),
      admission!(Worker, Shows),
      admission!((Page, Script), Video),
      admission!((Page, Worker), Text),
      admission!((Page, Worker), Video),
      admission!((Worker, Page), Video),
      admission!((Page, Script, Page), Video),
      admission!((Worker, Page, Script), Video),
      admission!((Page, Worker, Script), Video),
      admission!((Page, Script, Worker), Video),
      admission!((Service, Worker, Service), Text),
      admission!((Page, Script, Page, Script), Video),
      admission!((Worker, Page, Script, Page), Video),
      admission!((Page, Worker, Script, Page), Video),
      admission!((Page, Script, Worker, Page), Video),
      admission!((Page, Script, Page, Worker), Shows),
      admission!((Service, Worker, Service, Worker), Text),
    ];
    #[cfg(feature = "serde-trace")]
    let rows = [
      rows,
      std::vec![
        admission!(Page, crate::rust::serde_trace::data::Data<Sheet>),
        admission!(Script, crate::rust::serde_trace::data::Data<Sheet>),
        admission!(Worker, crate::rust::serde_trace::data::Data<Sheet>),
      ],
    ]
    .concat();
    let disagreements: std::vec::Vec<&str> = rows
      .iter()
      .filter(|(_, admits, audited)| admits != audited)
      .map(|(name, ..)| *name)
      .collect();
    std::assert!(disagreements.is_empty(), "{disagreements:?}");
    std::assert!(rows.iter().any(|(_, admits, _)| *admits));
    std::assert!(rows.iter().any(|(_, admits, _)| !*admits));
  }
}
