//! `global_path`: a dotted path of global names as the path a session reads or a kickoff calls.
//!
//! Revision History
//! - 2026-11-15T07:30:00Z @AI(typewright-v1 TW-12): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `"app.state.count"` as the path `app` then `state` then `count`; each segment must be a valid
/// identifier, so an empty path, an empty segment or a reserved word is refused here and not at run time.
///
/// ```
/// let path = typewright_boa::kit::global_path::global_path("app.count")?;
/// std::assert_eq!(path.to_string(), "app.count");
/// # std::result::Result::<(), typewright::examples::l0::Failure>::Ok(())
/// ```
pub fn global_path(
  dotted: &str,
) -> std::result::Result<
  typewright::domain::vectors::global_path::GlobalPath,
  typewright::examples::l0::Failure,
> {
  let mut segments = dotted.split('.');
  let root = typewright::domain::js_literal::js_ident::JsIdent::new(segments.next().unwrap_or(""))?;
  let members = segments
    .map(typewright::domain::js_literal::js_ident::JsIdent::new)
    .collect::<std::result::Result<std::vec::Vec<_>, _>>()?;
  std::result::Result::Ok(typewright::domain::vectors::global_path::GlobalPath { root, members })
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_dotted_path_splits_into_its_segments_and_a_bad_segment_is_refused() {
    // Test: one segment and three segments keep their order; an empty path, an empty middle segment and a
    // reserved word are refused.
    // Justification: a path that fails at run time reads as `undefined`, which a test could mistake for
    // "the script did not set it"; refusing at build time names the mistake.
    let one = super::global_path("ready");
    std::assert_eq!(
      one.map(|path| path.to_string()).ok(),
      std::option::Option::Some(std::string::String::from("ready"))
    );
    let three = super::global_path("app.state.count");
    std::assert_eq!(
      three
        .map(|path| (path.to_string(), path.members.len()))
        .ok(),
      std::option::Option::Some((std::string::String::from("app.state.count"), 2))
    );
    for refused in ["", "a..b", "a.class", ".a", "a b"] {
      std::assert!(super::global_path(refused).is_err(), "{refused:?}");
    }
  }
}
