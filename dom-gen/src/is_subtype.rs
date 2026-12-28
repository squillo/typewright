//! `is_subtype`: whether one type may be used where the file wants another, by the rules the agreement check needs.
//!
//! Identity after `normalize_type`; a union on the left when every member is a subtype; a union on the right when the
//! left is a subtype of one member; and a named type with no type arguments whose `ancestors` include the other. Anything
//! is a subtype of `any` and `unknown`. A function without type parameters, `this` or a rest parameter is a subtype of
//! another when it requires no more parameters than the other gives, each parameter the other gives is a subtype of its
//! own at that place (compared the other way, as TypeScript's strict function types compare parameters), and its result
//! is a subtype of the other's, or the other's is `void`. Each rule is one TypeScript also holds, so a `true` here is a `true` for `tsc`; TypeScript accepts more (it is
//! structural), and anything else is `false`, which can only refuse, never pass, a narrowing.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-11-21T00:41:59Z @AI(typewright-v1 TW-7 step (a), mutation review): a test that an argument on the wanted side stops the walk and that both sides are compared order-free (kills DG167 and DG170).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-28T15:58:54Z @AI(typewright-v1 0.2.0 overlay promise, on the owner's rulings "resolve + Error reject (Recommended)" and "Keep what lowers (Recommended)"): anything is a subtype of `any` and `unknown`, and a function of another by its parameters (contravariant) and result; a test appended last.

fn subtype(
  declarations: &crate::declarations::Declarations,
  sub: &crate::lib_type::LibType,
  sup: &crate::lib_type::LibType,
) -> bool {
  if sub == sup {
    return true;
  }
  match (sub, sup) {
    (
      _,
      crate::lib_type::LibType::Keyword(
        crate::keyword::Keyword::Any | crate::keyword::Keyword::Unknown,
      ),
    ) => true,
    (crate::lib_type::LibType::Union(members), _) => members
      .iter()
      .all(|member| subtype(declarations, member, sup)),
    (_, crate::lib_type::LibType::Union(members)) => members
      .iter()
      .any(|member| subtype(declarations, sub, member)),
    (
      crate::lib_type::LibType::Reference {
        name: below,
        arguments: none_below,
      },
      crate::lib_type::LibType::Reference {
        name: above,
        arguments: none_above,
      },
    ) if none_below.is_empty() && none_above.is_empty() => {
      crate::ancestors::ancestors(declarations, below).contains(above)
    }
    (crate::lib_type::LibType::Function(below), crate::lib_type::LibType::Function(above)) => {
      let plain = |signature: &crate::signature::Signature| {
        signature.type_parameters.is_empty()
          && signature.this.is_none()
          && signature.parameters.iter().all(|parameter| !parameter.rest)
      };
      plain(below)
        && plain(above)
        && below
          .parameters
          .iter()
          .filter(|parameter| !parameter.optional)
          .count()
          <= above.parameters.len()
        && below
          .parameters
          .iter()
          .zip(&above.parameters)
          .all(|(taken, given)| subtype(declarations, &given.ty, &taken.ty))
        && (above.returns == crate::lib_type::LibType::Keyword(crate::keyword::Keyword::Void)
          || subtype(declarations, &below.returns, &above.returns))
    }
    _ => false,
  }
}

/// Whether `sub` is assignable to `sup` in `declarations`.
pub fn is_subtype(
  declarations: &crate::declarations::Declarations,
  sub: &crate::lib_type::LibType,
  sup: &crate::lib_type::LibType,
) -> bool {
  subtype(
    declarations,
    &crate::normalize_type::normalize_type(sub),
    &crate::normalize_type::normalize_type(sup),
  )
}

#[cfg(test)]
mod tests {
  fn named(name: &str) -> crate::lib_type::LibType {
    crate::lib_type::LibType::Reference {
      name: std::string::String::from(name),
      arguments: std::vec::Vec::new(),
    }
  }

  #[test]
  fn each_rule_holds_and_nothing_else_does() {
    // Test: with Element extends Node extends EventTarget: `Element | null` is a subtype of `null | Node`; Element of
    // EventTarget; `Element | null` of `Node` is false (null is not a Node); Node of Element is false; an argument on
    // either side stops the walk; a type is a subtype of itself.
    // Justification: `contains(Element | null)` is ledgered as narrowing the file's `Node | null`; the check must
    // prove that, and must refuse the widenings that would be unsound.
    match crate::parse_declarations::parse_declarations(
      "interface EventTarget {}\ninterface Node extends EventTarget {}\ninterface Element extends Node {}\n",
    ) {
      std::result::Result::Ok(declarations) => {
        let null = crate::lib_type::LibType::Keyword(crate::keyword::Keyword::Null);
        let element_or_null =
          crate::lib_type::LibType::Union(std::vec![named("Element"), null.clone()]);
        std::assert!(super::is_subtype(
          &declarations,
          &element_or_null,
          &crate::lib_type::LibType::Union(std::vec![null, named("Node")])
        ));
        std::assert!(super::is_subtype(
          &declarations,
          &named("Element"),
          &named("EventTarget")
        ));
        std::assert!(!super::is_subtype(
          &declarations,
          &element_or_null,
          &named("Node")
        ));
        std::assert!(!super::is_subtype(
          &declarations,
          &named("Node"),
          &named("Element")
        ));
        let generic = crate::lib_type::LibType::Reference {
          name: std::string::String::from("Element"),
          arguments: std::vec![named("X")],
        };
        std::assert!(!super::is_subtype(&declarations, &generic, &named("Node")));
        std::assert!(super::is_subtype(&declarations, &generic, &generic));
      }
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }

  #[test]
  fn an_argument_on_the_wanted_side_stops_the_walk_and_both_sides_are_order_free() {
    // Test: with Element extends Node: Element is not a subtype of `Node<X>` (the argument is on the wanted side
    // only); and `Promise<Element | null>` is a subtype of `Promise<null | Element>` whichever order either union is
    // written in.
    // Justification: an interface's heritage carries no arguments here, so a walk that reached `Node<X>` would agree a
    // narrowing the file never declared; and the hand's `Promise<Nullable<Element>>` must match the file's
    // `Promise<Element | null>` however each spells the union, on both sides of the comparison.
    match crate::parse_declarations::parse_declarations(
      "interface Node {}\ninterface Element extends Node {}\n",
    ) {
      std::result::Result::Ok(declarations) => {
        let applied = crate::lib_type::LibType::Reference {
          name: std::string::String::from("Node"),
          arguments: std::vec![named("X")],
        };
        std::assert!(!super::is_subtype(
          &declarations,
          &named("Element"),
          &applied
        ));
        let null = crate::lib_type::LibType::Keyword(crate::keyword::Keyword::Null);
        let promise =
          |members: std::vec::Vec<crate::lib_type::LibType>| crate::lib_type::LibType::Reference {
            name: std::string::String::from("Promise"),
            arguments: std::vec![crate::lib_type::LibType::Union(members)],
          };
        let orders = [
          std::vec![named("Element"), null.clone()],
          std::vec![null.clone(), named("Element")],
        ];
        for sub in &orders {
          for sup in &orders {
            std::assert!(
              super::is_subtype(&declarations, &promise(sub.clone()), &promise(sup.clone())),
              "{sub:?} {sup:?}"
            );
          }
        }
      }
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }

  #[test]
  fn anything_is_a_subtype_of_any_and_a_function_of_one_whose_parameters_it_takes() {
    // Test: a string is a subtype of `any` and `unknown`; a promise executor taking a `(a: T) => void` resolve and an
    // `(a: Error) => void` reject is a subtype of lib's executor, whose resolve takes `T | PromiseLike<T>` and whose
    // reject takes an optional `any`; an executor whose reject takes a string is not, nor one requiring a third
    // parameter, nor one whose result is a string where a number is wanted, nor a generic function; a function with
    // any result is a subtype of one with a `void` result; a function whose target is generic, either of which declares
    // `this`, or either of which has a rest parameter, is not; a parameter is compared the other way, a result the same
    // way, and an optional parameter need not be given.
    // Justification: these are TypeScript's rules under strict function types; the hand `new_promise` narrows lib's
    // executor this way, and a rule that passed a reject of strings, or a third required parameter, would agree an
    // executor TypeScript refuses.
    let declarations = crate::declarations::Declarations::default();
    let alias = |source: &str| match crate::parse_declarations::parse_declarations(&std::format!(
      "type X<T> = {source};\n"
    )) {
      std::result::Result::Ok(declarations) => declarations.type_aliases["X"].ty.clone(),
      std::result::Result::Err(error) => std::panic!("{source}: {error}"),
    };
    let holds = |sub: &str, sup: &str| super::is_subtype(&declarations, &alias(sub), &alias(sup));
    std::assert!(holds("string", "any") && holds("string", "unknown"));
    let lib =
      "(resolve: (value: T | PromiseLike<T>) => void, reject: (reason?: any) => void) => void";
    std::assert!(holds(
      "(a: (a: T) => void, b: (a: Error) => void) => void",
      lib
    ));
    std::assert!(!holds(
      "(a: (a: T) => void, b: (a: string) => void) => void",
      "(a: (a: T) => void, b: (a: Error) => void) => void"
    ));
    std::assert!(!holds(
      "(a: (a: T) => void, b: (a: Error) => void, c: number) => void",
      lib
    ));
    std::assert!(holds("(a: (a: T) => void) => void", lib));
    std::assert!(!holds("(a: number) => string", "(a: number) => number"));
    std::assert!(holds("(a: number) => string", "(a: number) => void"));
    std::assert!(!holds("<U>(a: U) => void", "(a: number) => void"));
    std::assert!(!holds("(a: T) => T", "<T>(a: T) => T"));
    std::assert!(!holds("(this: Window) => void", "(this: Document) => void"));
    std::assert!(!holds("(...a: number[]) => void", "(a: number[]) => void"));
    std::assert!(holds("(a: string | number) => void", "(a: string) => void"));
    std::assert!(!holds(
      "(a: string) => void",
      "(a: string | number) => void"
    ));
    std::assert!(holds("() => string", "() => string | number"));
    std::assert!(holds(
      "(a: number, b?: string) => void",
      "(a: number) => void"
    ));
  }
}
