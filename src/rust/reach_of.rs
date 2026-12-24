//! `reach_of!`: the `Ambient` implementations of one area's generated markers, which dom-gen lists in `dom_reach`
//! (0.2.0 Phase C, census mechanisms C and D).
//!
//! dom-gen writes one invocation per area, behind the area's feature: the markers lib.webworker.d.ts declares too
//! (`everywhere`) and the others (`dom_only`), each from the `in_worker` fact the audit reads through `LibClass`,
//! `LibType` and `DomInterface`. Each implementation is `#[diagnostic::do_not_recommend]`, as every `Ambient`
//! implementation is. In the crate's tests the invocation also names the area's agreement checks (`$area`), which
//! `reach_agreement` runs against the audit.
//!
//! Revision History
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): NEW.

/// Implements `Ambient` for each marker of one area with its reach, and, in the crate's tests, names the area's
/// agreement checks `$area`.
macro_rules! reach_of {
  (
    $area:ident,
    everywhere: [$($everywhere:ty),* $(,)?],
    dom_only: [$($dom_only:ty),* $(,)?] $(,)?
  ) => {
    $(
      #[diagnostic::do_not_recommend]
      impl crate::rust::ambient::Ambient for $everywhere {
        type Reach = crate::rust::everywhere::Everywhere;
      }
    )*
    $(
      #[diagnostic::do_not_recommend]
      impl crate::rust::ambient::Ambient for $dom_only {
        type Reach = crate::rust::dom_only::DomOnly;
      }
    )*
    /// The agreement check of each of the area's markers.
    #[cfg(test)]
    const $area: &[fn() -> std::result::Result<(), std::string::String>] = &[
      $(crate::rust::reach_agreement::agrees::<$everywhere>,)*
      $(crate::rust::reach_agreement::agrees::<$dom_only>,)*
    ];
  };
}
