//! `map_call`: one signature as the parameters a generated call takes and the type it gives, or nothing yet.
//!
//! A signature maps when it has no type parameters, no `this` type, and at most six parameters (with the receiver,
//! the seven arguments clippy allows a function); when each required parameter, every one before the first optional
//! or rest parameter, is of a type that maps (`map_type`); when its optional and rest parameters are taken as
//! `trailing_parameters` gives them (none when a required parameter follows one); and when its return maps or is
//! `void` (`TsVoid`). Each parameter keeps its name, folded to Rust. An interface's method (`owner_members`), a
//! class's static (`class_members`) and a global function (`global_members`) map through it, so the three take the
//! same shapes.
//!
//! Revision History
//! - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) class reads): NEW: the call mapping `owner_members` held, its
//!   trailing parameters included, moved here whole (no rule changes), so the class reads and the globals share it.
//! - 2026-11-25T18:23:38Z @AI(typewright-v1 TW-7 (c) class reads): it returns a `MappedCall`, the same tuple named, so its signature is one clippy's `type_complexity` accepts.
//! - 2026-11-29T03:10:57Z @AI(typewright-v1 TW-7 general unions, on the owner's ruling "Structural name (Recommended)"): keep the unmappable test inputs wider than the supported primitive pairs.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `signature` as a generated call's required parameters (each Rust name with its type), its return and its
/// trailing parameters (`Trailing`), given `places` (as `map_type` takes them).
pub fn map_call(
  dom: &crate::declarations::Declarations,
  places: &std::collections::BTreeMap<
    std::string::String,
    (
      std::string::String,
      std::option::Option<std::string::String>,
    ),
  >,
  signature: &crate::signature::Signature,
) -> std::option::Option<crate::mapped_call::MappedCall> {
  let shaped = signature.type_parameters.is_empty()
    && signature.this.is_none()
    && signature.parameters.len() <= 6;
  if !shaped {
    return std::option::Option::None;
  }
  let (required, after) = signature.parameters.split_at(
    signature
      .parameters
      .iter()
      .take_while(|parameter| !parameter.optional && !parameter.rest)
      .count(),
  );
  let parameters = required
    .iter()
    .map(|parameter| {
      crate::map_type::map_type(dom, places, &parameter.ty).map(|ty| {
        (
          crate::fold_member_name::fold_member_name(&parameter.name),
          ty,
        )
      })
    })
    .collect::<std::option::Option<
      std::vec::Vec<(std::string::String, crate::mapped_type::MappedType)>,
    >>()?;
  let returns = match &signature.returns {
    crate::lib_type::LibType::Keyword(crate::keyword::Keyword::Void) => {
      crate::mapped_type::MappedType {
        rust: std::string::String::from("crate::rust::ts_void::TsVoid"),
        areas: std::collections::BTreeSet::new(),
        nullable: false,
      }
    }
    other => crate::map_type::map_type(dom, places, other)?,
  };
  let trailing = crate::trailing_parameters::trailing_parameters(dom, places, after)?;
  std::option::Option::Some((parameters, returns, trailing))
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_signature_of_up_to_six_parameters_maps_with_its_trailing_parameters_and_no_other_does() {
    // Test: `(key: string, near: Node): void` maps to its two folded parameters and `TsVoid`; `(): number` to no
    // parameters and `TsNumber`; six string parameters map; `f(a?: string)` maps with `a` optional and
    // `g(...a: string[])` with `a` its rest, as `trailing_parameters` gives them; and a generic signature, a `this`
    // type, seven parameters, a parameter that does not map and a return that does not map do not.
    // Justification: a call is generated exactly when its signature maps, so a shape that waits for its mechanism
    // (overloads aside) must give nothing here, or a member would take arguments its function never accepts; and the
    // members, the class reads and the globals all take their shapes from here.
    let source = "interface Node { a: string; }\ninterface Probe {\n    a(key: string, nearNode: Node): void;\n    b(): number;\n    c(a: string, b: string, c: string, d: string, e: string, f: string): void;\n    d<T>(a: T): void;\n    e(this: Node): void;\n    f(a?: string): void;\n    g(...a: string[]): void;\n    h(a: string, b: string, c: string, d: string, e: string, f: string, g: string): void;\n    i(a: string | number | boolean): void;\n    j(): string | number | boolean;\n}\n";
    let dom = match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let places = std::collections::BTreeMap::from([(
      std::string::String::from("Node"),
      (
        std::string::String::from("N"),
        std::option::Option::Some(std::string::String::from("core")),
      ),
    )]);
    let typed = |list: &[(std::string::String, crate::mapped_type::MappedType)]| {
      list
        .iter()
        .map(|(name, ty)| std::format!("{name}: {}", ty.rust))
        .collect::<std::vec::Vec<_>>()
        .join(", ")
    };
    let mapped: std::vec::Vec<std::option::Option<std::string::String>> = dom.interfaces["Probe"]
      .members
      .iter()
      .map(|member| match &member.kind {
        crate::member_kind::MemberKind::Method { signature, .. } => {
          super::map_call(&dom, &places, signature).map(|(parameters, returns, trailing)| {
            std::format!(
              "({}) [{}] [{}] [{}] -> {}",
              typed(&parameters),
              typed(&trailing.optional),
              typed(trailing.rest.as_slice()),
              trailing.waiting.join(", "),
              returns.rust
            )
          })
        }
        other => std::panic!("{other:?}"),
      })
      .collect();
    let string = "crate::rust::ts_string::TsString";
    std::assert_eq!(
      mapped,
      [
        std::option::Option::Some(std::format!(
          "(key: {string}, near_node: N) [] [] [] -> crate::rust::ts_void::TsVoid"
        )),
        std::option::Option::Some(std::string::String::from(
          "() [] [] [] -> crate::rust::ts_number::TsNumber"
        )),
        std::option::Option::Some(std::format!(
          "(a: {string}, b: {string}, c: {string}, d: {string}, e: {string}, f: {string}) [] [] [] -> crate::rust::ts_void::TsVoid"
        )),
        std::option::Option::None,
        std::option::Option::None,
        std::option::Option::Some(std::format!(
          "() [a: {string}] [] [] -> crate::rust::ts_void::TsVoid"
        )),
        std::option::Option::Some(std::format!(
          "() [] [a: {string}] [] -> crate::rust::ts_void::TsVoid"
        )),
        std::option::Option::None,
        std::option::Option::None,
        std::option::Option::None,
      ]
    );
  }
}
