//! The supported supplied widths of a merged instance method.
//!
//! Revision History
//! - 2026-11-29T20:11:12Z @AI(typewright-v1 TW-7 overloads, on the owner's ruling "Supplied JS arguments (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Each accepted prefix carries its source through the ordinary call descriptor. A refusal identifies
/// the declaration and, where only part of it is suppressed, the supplied width.
#[derive(Default)]
pub struct OverloadSelection {
  /// Calls in declaration order, shortest first within each declaration.
  pub calls: std::vec::Vec<crate::generated_member::GeneratedMember>,
  /// The declaration line, supplied width if applicable, and reason.
  pub refused: std::vec::Vec<(u32, Option<usize>, &'static str)>,
}

impl OverloadSelection {
  /// Selects ordinary calls from the complete family. Unavailable siblings still participate in
  /// naming and return checks. The caller keeps keyed dispatch and singleton policy.
  pub fn select(
    dom: &crate::declarations::Declarations,
    lines: &[&str],
    places: &std::collections::BTreeMap<String, (String, Option<String>)>,
    owner: &str,
    name: &str,
    declared: &[&crate::member::Member],
    excluded: bool,
  ) -> Result<Self, crate::dom_gen_error::DomGenError> {
    let mut result = Self::default();
    let signatures = declared
      .iter()
      .filter_map(|member| {
        if let crate::member_kind::MemberKind::Method {
          signature,
          optional,
        } = &member.kind
        {
          Some((member.line, signature, *optional))
        } else {
          None
        }
      })
      .collect::<std::vec::Vec<_>>();
    let family_reason = if excluded {
      Some("excluded call")
    } else if matches!(name, "addEventListener" | "removeEventListener") {
      Some("listener protocol")
    } else if signatures.iter().any(|(_, sig, _)| {
      sig
        .parameters
        .iter()
        .any(|p| matches!(p.ty, crate::lib_type::LibType::Literal(_)))
    }) {
      Some("literal key")
    } else if signatures.iter().any(|(_, sig, _)| {
      sig
        .type_parameters
        .iter()
        .any(|p| matches!(p.constraint, Some(crate::lib_type::LibType::Keyof(_))))
    }) {
      Some("keyed lookup")
    } else if signatures.iter().any(|(_, sig, _)| {
      sig
        .parameters
        .iter()
        .any(|p| crate::mentions::mentions(&crate::render_type::render_type(&p.ty), "Iterable"))
    }) {
      Some("Iterable family")
    } else {
      None
    };
    let minimum = |sig: &crate::signature::Signature| {
      sig
        .parameters
        .iter()
        .rposition(|p| !p.optional && !p.rest)
        .map_or(0, |i| i + 1)
    };
    let accepts = |sig: &crate::signature::Signature, width| {
      minimum(sig) <= width
        && (width <= sig.parameters.len() || sig.parameters.iter().any(|p| p.rest))
    };
    let canonical = |ty: &crate::lib_type::LibType| {
      let expanded =
        crate::expand_union::expand_union(ty, &dom.type_aliases, &mut Default::default());
      crate::normalize_type::normalize_type(expanded.as_ref().unwrap_or(ty))
    };
    let mut seen = std::collections::BTreeMap::new();
    let base = crate::fold_member_name::fold_member_name(name);
    for &(line, sig, optional) in &signatures {
      let reason = family_reason.or_else(|| {
        if crate::is_deprecated::is_deprecated(lines, line) {
          Some("deprecated declaration")
        } else if optional {
          Some("optional method")
        } else if sig.parameters.len() > 6 {
          Some("more than six formals")
        } else if sig.parameters.iter().any(|p| p.rest) {
          Some("variadic declaration")
        } else if !sig.type_parameters.is_empty() || sig.this.is_some() {
          Some("generic or explicit receiver")
        } else {
          None
        }
      });
      if let Some(reason) = reason {
        result.refused.push((line, None, reason));
        continue;
      }
      let Some((mut parameters, returns, trailing)) = crate::map_call::map_call(dom, places, sig)
      else {
        result
          .refused
          .push((line, None, "unmapped required tuple or result"));
        continue;
      };
      let required = parameters.len();
      parameters.extend(trailing.optional);
      for width in required..=sig.parameters.len() {
        let Some(prefix) = parameters.get(..width) else {
          result
            .refused
            .push((line, Some(width), "unmapped trailing argument"));
          continue;
        };
        let tuple = &sig.parameters[..width];
        let mut distinct = false;
        let mut disputed = false;
        for &(_, sibling, _) in &signatures {
          if !accepts(sibling, width) {
            continue;
          }
          let other = sibling.parameters.iter().take(width);
          distinct |= !sibling.parameters.iter().any(|p| p.rest)
            && !tuple
              .iter()
              .map(|p| canonical(&p.ty))
              .eq(other.clone().map(|p| canonical(&p.ty)));
          // A signature with the same observable result cannot invalidate this result. For a
          // different one, every admitted tuple must miss at least one sibling parameter.
          if (!sibling.type_parameters.is_empty()
            || canonical(&sig.returns) != canonical(&sibling.returns))
            && !tuple.iter().zip(other).any(|(a, b)| {
              !b.rest && crate::overload_disjoint::overload_disjoint(dom, &a.ty, &b.ty)
            })
          {
            disputed = true;
          }
        }
        if disputed {
          result
            .refused
            .push((line, Some(width), "overlapping return types"));
          continue;
        }
        let mut rust = std::format!("{}_{width}", base.trim_end_matches('_'));
        if distinct {
          let types = tuple
            .iter()
            .map(|p| crate::render_type::render_type(&canonical(&p.ty)))
            .collect::<std::vec::Vec<_>>();
          let label =
            crate::overload_label::overload_label(owner, name, &types).ok_or_else(|| {
              crate::dom_gen_error::DomGenError::Members {
                reason: std::format!(
                  "missing overload label for {owner}.{name}({}) at line {line}",
                  types.join(", ")
                ),
              }
            })?;
          rust.push('_');
          rust.push_str(label);
        }
        let identity = (
          prefix
            .iter()
            .map(|(_, ty)| ty.clone())
            .collect::<std::vec::Vec<_>>(),
          returns.clone(),
        );
        if let Some(previous) = seen.get(&rust) {
          if previous != &identity {
            return Err(crate::dom_gen_error::DomGenError::Members {
              reason: std::format!("inequivalent overloads named {owner}.{rust} at line {line}"),
            });
          }
          result.refused.push((line, Some(width), "coalesced tuple"));
          continue;
        }
        seen.insert(rust.clone(), identity);
        result
          .calls
          .push(crate::generated_member::GeneratedMember::Call {
            rust,
            dom: name.to_owned(),
            parameters: prefix.to_vec(),
            returns: returns.clone(),
            line,
            trailing: Default::default(),
          });
      }
    }
    Ok(result)
  }
}

#[cfg(test)]
mod tests {
  fn select(
    source: &str,
    owner: &str,
    name: &str,
    places: &[&str],
    excluded: bool,
  ) -> Result<super::OverloadSelection, crate::dom_gen_error::DomGenError> {
    let dom = crate::parse_declarations::parse_declarations(source).unwrap();
    let (_, declared) = crate::find_member::find_member(&dom, owner, name).unwrap();
    let places = places
      .iter()
      .map(|s| (s.to_string(), (s.to_string(), Some(s.to_lowercase()))))
      .collect();
    super::OverloadSelection::select(
      &dom,
      &source.lines().collect::<std::vec::Vec<_>>(),
      &places,
      owner,
      name,
      &declared,
      excluded,
    )
  }

  #[test]
  fn reordered_and_area_restricted_declarations_keep_their_calls() {
    // Test: reverse two merged declarations, then withdraw the options type from the available areas.
    // Justification: the string branch keeps its name, return and JS expression in all three projections.
    let a = "interface CookieStore { delete(name: string): boolean; }";
    let b = "interface CookieStore { delete(options: CookieStoreDeleteOptions): boolean; }";
    let calls = |source: &str, places: &[&str]| {
      select(source, "CookieStore", "delete", places, false)
        .unwrap()
        .calls
        .into_iter()
        .map(|call| {
          (
            call.rust().to_owned(),
            (call.signature(), call.body(), call.areas()),
          )
        })
        .collect::<std::collections::BTreeMap<_, _>>()
    };
    let first = std::format!("{a}\n{b}\n");
    let all = calls(&first, &["CookieStoreDeleteOptions"]);
    assert_eq!(
      all,
      calls(&std::format!("{b}\n{a}\n"), &["CookieStoreDeleteOptions"])
    );
    assert_eq!(
      all.keys().map(String::as_str).collect::<std::vec::Vec<_>>(),
      ["delete_1_options", "delete_1_string"]
    );
    let (sig, body, areas) = &all["delete_1_string"];
    assert_eq!(
      body,
      "self.call_method(\"delete\", std::vec![name.expr().clone()], name.refs())"
    );
    assert!(
      sig.contains("ts_string::TsString")
        && sig.contains("ts_boolean::TsBoolean")
        && areas.is_empty()
    );
    assert!(
      all["delete_1_options"]
        .2
        .contains("cookiestoredeleteoptions")
    );
    assert_eq!(
      calls(&first, &[]),
      std::collections::BTreeMap::from([(
        "delete_1_string".to_owned(),
        all["delete_1_string"].clone()
      )])
    );
  }

  #[test]
  fn each_declared_prefix_keeps_its_line_types_and_order() {
    // Test: duplicate an alias-equivalent tuple, skip a deprecated and a variadic branch, stop at an unmapped tail and refuse seven formals.
    // Justification: source provenance and ordered required operands distinguish omissions from holes and recover live siblings.
    let source = "type Count = number;\ninterface Probe {\n call(x: Count): void;\n call(y: number): void;\n call(x: string, y: number, z?: boolean, later?: any): void;\n /** @deprecated */\n call(): void;\n call(...items: string[]): void;\n call(a: number,b:number,c:number,d:number,e:number,f:number,g?:number): void;\n}\n";
    // The rest sibling accepts any width; it has no finite entry point and no competing result.
    // A distinct rest input still participates in resolution, but never in the finite naming table.
    let result = select(source, "Probe", "call", &[], false).unwrap();
    let names = result
      .calls
      .iter()
      .map(|c| c.rust())
      .collect::<std::vec::Vec<_>>();
    assert_eq!(names, ["call_1", "call_2", "call_3"]);
    assert_eq!(
      result.calls[2].body(),
      "self.call_method(\"call\", std::vec![x.expr().clone(), y.expr().clone(), z.expr().clone()], &[x.refs(), y.refs(), z.refs()].concat())"
    );
    assert_eq!(
      result.refused,
      [
        (4, Some(1), "coalesced tuple"),
        (5, Some(4), "unmapped trailing argument"),
        (7, None, "deprecated declaration"),
        (8, None, "variadic declaration"),
        (9, None, "more than six formals")
      ]
    );
  }

  #[test]
  fn an_unemittable_competitor_can_change_the_result() {
    // Test: the second quoted declaration accepts any string with an unmapped optional tail. A literal branch claims its entire family.
    // Justification: filtering siblings before resolution would promise a result the printed call can miss.
    let source = "interface Probe {\n /** @deprecated */\n \"over\"(s:string, tail?:Missing): number;\n over(s:string): boolean;\n over(n:number): boolean;\n}\n";
    let result = select(source, "Probe", "over", &[], false).unwrap();
    assert_eq!(
      result
        .calls
        .iter()
        .map(|c| c.rust())
        .collect::<std::vec::Vec<_>>(),
      ["over_1_number"]
    );
    assert_eq!(
      result.refused,
      [
        (3, None, "deprecated declaration"),
        (4, Some(1), "overlapping return types")
      ]
    );
    let literal = select(
      "interface Probe { over(v:'a'): number; over(v:string): boolean; }",
      "Probe",
      "over",
      &[],
      false,
    )
    .unwrap();
    assert!(literal.calls.is_empty() && literal.refused.iter().all(|r| r.2 == "literal key"));
  }

  #[test]
  fn a_subclass_can_satisfy_both_structural_destinations() {
    // Test: the narrow class adds the competing class's required property under a quoted key.
    // Justification: distinct class names alone cannot establish the result of connect on a subtype.
    let source = "interface AudioNode { readonly numberOfInputs:number; connect(n: AudioNode):AudioNode; connect(p: AudioParam):void; }\ninterface AudioParam { automationRate:string; }\ninterface Joint extends AudioNode { 'automationRate':string; }\ndeclare var AudioNode: {prototype:AudioNode;};\ndeclare var AudioParam: {prototype:AudioParam;};";
    let result = select(
      source,
      "AudioNode",
      "connect",
      &["AudioNode", "AudioParam"],
      false,
    )
    .unwrap();
    assert_eq!(
      result
        .calls
        .iter()
        .map(|c| c.rust())
        .collect::<std::vec::Vec<_>>(),
      ["connect_1_param"]
    );
    assert_eq!(result.refused, [(1, Some(1), "overlapping return types")]);
  }

  #[test]
  fn policy_exclusions_and_unreviewed_tuple_names_fail_closed() {
    // Test: both Document.open rows are excluded; two mapped but unnamed colliding tuples fail generation.
    // Justification: a declaration reorder must never bypass the sink or manufacture an unreviewed public name.
    let source = "interface Document {\n open(): void;\n open(url:string):void;\n}";
    let result = select(source, "Document", "open", &[], true).unwrap();
    assert!(result.calls.is_empty());
    assert_eq!(
      result.refused,
      [(2, None, "excluded call"), (3, None, "excluded call")]
    );
    assert!(
      select(
        "interface Probe { newName(n:number):void; newName(s:string):void; }",
        "Probe",
        "newName",
        &[],
        false
      )
      .is_err()
    );
  }
  #[test]
  fn deferred_families_and_unmappable_shapes_have_a_source_disposition() {
    // Test: listeners, literal/keyed/Iterable families, optional/generic/explicit-this methods and unmapped results.
    // Justification: a refusal belongs to a source declaration even when its sibling maps independently.
    for (name, declarations, expected) in [
      (
        "addEventListener",
        "addEventListener(n:number): void;\n addEventListener(): void;",
        "listener protocol",
      ),
      (
        "removeEventListener",
        "removeEventListener(n:number): void;\n removeEventListener(): void;",
        "listener protocol",
      ),
      (
        "take",
        "take<K extends keyof Map>(key:K):void;\n take(s:string):void;",
        "keyed lookup",
      ),
      (
        "each",
        "each(xs: Iterable<string>):void;\n each(xs:string[]):void;",
        "Iterable family",
      ),
      (
        "opt",
        "opt?(n:number):void;\n opt?():void;",
        "optional method",
      ),
      (
        "typed",
        "typed<T>(n:T):T;\n typed(this:Probe): number;",
        "generic or explicit receiver",
      ),
      (
        "lost",
        "lost(n:Missing):number;\n lost():Missing;",
        "unmapped required tuple or result",
      ),
    ] {
      let source = std::format!("interface Probe {{\n {declarations}\n}}");
      let result = select(&source, "Probe", name, &[], false).unwrap();
      assert!(result.calls.is_empty(), "{name}");
      assert_eq!(result.refused, [(2, None, expected), (3, None, expected)]);
    }
    let source = "type A = 'x'; type B = 'x'; interface Probe { same(a:A):void; same(b:B):void; }";
    assert!(
      select(source, "Probe", "same", &["A", "B"], false)
        .is_err_and(|e| e.to_string().contains("inequivalent overloads"))
    );
  }
  #[test]
  fn an_optional_discriminator_or_an_unknown_parent_gives_no_separation() {
    // Test: an optional property and unmodelled heritage each leave the AudioParam destination unproved.
    // Justification: either could make the destination structurally compatible with the node overload.
    let declarations = "interface AudioNode { readonly numberOfInputs:number; connect(n:AudioNode):AudioNode; connect(p:AudioParam):void; }\ninterface AudioParam { automationRate:string; }\ndeclare var AudioNode:{prototype:AudioNode;};\ndeclare var AudioParam:{prototype:AudioParam;};";
    for source in [
      declarations.replace("numberOfInputs:", "numberOfInputs?:"),
      declarations.replace(
        "interface AudioParam {",
        "interface AudioParam extends Outside {",
      ),
    ] {
      let result = select(
        &source,
        "AudioNode",
        "connect",
        &["AudioNode", "AudioParam"],
        false,
      )
      .unwrap();
      assert_eq!(
        result
          .calls
          .iter()
          .map(|m| m.rust())
          .collect::<std::vec::Vec<_>>(),
        ["connect_1_node"]
      );
    }
  }
  #[test]
  fn an_alias_and_its_underlying_tuple_share_the_reviewed_label() {
    // Test: the alias occurs before its spelling, with a second domain at the same width.
    // Justification: equal complete inputs keep one stable name even when a declaration uses an alias.
    let source = "type Count = number;\ninterface Probe { over(x:Count):void; over(y:string):void; over(z:number):void; }";
    let result = select(source, "Probe", "over", &[], false).unwrap();
    assert_eq!(
      result
        .calls
        .iter()
        .map(|m| m.rust())
        .collect::<std::vec::Vec<_>>(),
      ["over_1_number", "over_1_string"]
    );
    assert_eq!(result.refused, [(2, Some(1), "coalesced tuple")]);
  }
}
