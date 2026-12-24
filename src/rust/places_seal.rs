//! The seal behind `Places`, and the environments a foreign global's places give its declaration at run time.
//!
//! `Places` has this trait as a supertrait and its module is `pub(crate)`, as `place_seal` is for `Place`, so
//! only this crate's place markers and tuples of two to four of them are a foreign global's places. `ENVIRONMENTS` is
//! the list `ForeignGlobal` declares its global for, and checks its annotation in, one environment per place in the
//! order the type names them: what its constructors took as an argument before 0.2.0. What the places can declare is
//! asked at compile time, by `PlacesAdmit<T>`, which has this trait as a supertrait; the check of the annotation in
//! each environment is the backstop of a reach carrier written by hand through `__private`.
//!
//! Revision History
//! - 2026-12-22T02:16:37Z @AI(typewright-v1 0.2.0 Phase C D, on the owner's ruling "Yes, all of Phase C (Recommended)"): NEW.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's rulings "B: Ambient+Reach (Recommended)" and "Keep as backstops (Recommended)"): the doc says `PlacesAdmit<T>` asks what the places can declare at compile time, and the annotation's check in `ENVIRONMENTS` is the backstop; no code changed.

/// Implemented by a place marker and by each tuple of two to four place markers.
pub trait PlacesSeal {
  /// The environment of each place, in the order the type names them.
  const ENVIRONMENTS: &'static [crate::domain::environment::target_environment::Environment];
}

impl<A: crate::rust::place_environment::PlaceEnvironment> PlacesSeal for A {
  const ENVIRONMENTS: &'static [crate::domain::environment::target_environment::Environment] =
    &[A::ENVIRONMENT];
}

impl<
  A: crate::rust::place_environment::PlaceEnvironment,
  B: crate::rust::place_environment::PlaceEnvironment,
> PlacesSeal for (A, B)
{
  const ENVIRONMENTS: &'static [crate::domain::environment::target_environment::Environment] =
    &[A::ENVIRONMENT, B::ENVIRONMENT];
}

impl<
  A: crate::rust::place_environment::PlaceEnvironment,
  B: crate::rust::place_environment::PlaceEnvironment,
  C: crate::rust::place_environment::PlaceEnvironment,
> PlacesSeal for (A, B, C)
{
  const ENVIRONMENTS: &'static [crate::domain::environment::target_environment::Environment] =
    &[A::ENVIRONMENT, B::ENVIRONMENT, C::ENVIRONMENT];
}

impl<
  A: crate::rust::place_environment::PlaceEnvironment,
  B: crate::rust::place_environment::PlaceEnvironment,
  C: crate::rust::place_environment::PlaceEnvironment,
  D: crate::rust::place_environment::PlaceEnvironment,
> PlacesSeal for (A, B, C, D)
{
  const ENVIRONMENTS: &'static [crate::domain::environment::target_environment::Environment] = &[
    A::ENVIRONMENT,
    B::ENVIRONMENT,
    C::ENVIRONMENT,
    D::ENVIRONMENT,
  ];
}

#[cfg(test)]
mod tests {
  type Env = crate::domain::environment::target_environment::Environment;
  type Page = crate::rust::in_page::InPage;
  type ContentScript = crate::rust::in_content_script::InContentScript;
  type ServiceWorker = crate::rust::in_service_worker::InServiceWorker;
  type Worker = crate::rust::in_worker::InWorker;

  fn environments<P: super::PlacesSeal>() -> &'static [Env] {
    P::ENVIRONMENTS
  }

  #[test]
  fn each_place_lists_its_own_environment() {
    // Test: a single place marker lists the one environment its script constructor runs in.
    // Justification: the declaration of a global for that place is audited, and read, in that environment alone.
    std::assert_eq!(environments::<Page>(), &[Env::Page]);
    std::assert_eq!(environments::<ContentScript>(), &[Env::ContentScript]);
    std::assert_eq!(environments::<ServiceWorker>(), &[Env::ServiceWorker]);
    std::assert_eq!(environments::<Worker>(), &[Env::Worker]);
  }

  #[test]
  fn a_tuple_lists_each_place_once_in_the_order_it_names_them() {
    // Test: tuples of two, three and four places list every place's environment, in the tuple's order, and two tuples
    // of the same places in another order list them in that order.
    // Justification: the list replaced the `&[Environment]` a constructor took, which the annotation audit walks in
    // order; a place dropped or repeated would audit, or declare, the global in the wrong places.
    std::assert_eq!(environments::<(Page, Worker)>(), &[Env::Page, Env::Worker]);
    std::assert_eq!(environments::<(Worker, Page)>(), &[Env::Worker, Env::Page]);
    std::assert_eq!(
      environments::<(ServiceWorker, Page, ContentScript)>(),
      &[Env::ServiceWorker, Env::Page, Env::ContentScript]
    );
    std::assert_eq!(
      environments::<(ContentScript, Worker, ServiceWorker)>(),
      &[Env::ContentScript, Env::Worker, Env::ServiceWorker]
    );
    std::assert_eq!(
      environments::<(Page, ContentScript, ServiceWorker, Worker)>(),
      &Env::ALL
    );
    std::assert_eq!(
      environments::<(Worker, ServiceWorker, ContentScript, Page)>(),
      &[
        Env::Worker,
        Env::ServiceWorker,
        Env::ContentScript,
        Env::Page
      ]
    );
  }
}
