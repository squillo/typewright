//! `GeneratedMember`: one member a generated member trait offers, as a read, a write, a call, an index read or a
//! keyed call.
//!
//! Each renders its own doc line, signature and body. The body is the same primitive a hand member's ends in
//! (`read_member`, `assign_member`, `call_method`), so a generated member prints exactly what a hand one would.
//! A write's value and each argument of a call is generic over `Assignable` to its type, so a subtype, or a
//! non-null value where `T | null` is wanted, passes as it does in TypeScript.
//!
//! A call's optional parameters each take an `OptionalArg` (`&value`, `Assignable` as a required argument is, or
//! `None`), and its rest parameter a slice of its element type; such a call ends in `call_trailing`, which prints the
//! arguments given and `undefined` for one left out before a later one. A call's doc names the trailing parameters it
//! does not take yet. An index read is `index(&i)`, ending in `read_index`, typed `T | undefined` as `TsArray::index`
//! is.
//!
//! A keyed call takes a tag key by value and passes its `NAME`, and its return type is the key's element in one map
//! (`TagIn`) or in the lookup (`TagKey`), so the element is derived from the key, as an event is from an event key.
//!
//! A member that names `StringOrUrlPatternInit` has an earlier form, the one the mechanisms before that union
//! generated (`before_url_pattern_input`): none when the union is a required parameter, its result or its type, and
//! the same call stopped before its first optional or rest parameter of the union otherwise (the owner's ruling "Stop at
//! first unmapped").
//!
//! Revision History
//! - 2026-11-21T14:33:06Z @AI(typewright-v1 TW-7 (c)-2, on the owner's rulings "Traits + prelude", "Exclude them too" and "Generated pub use file"): NEW.
//! - 2026-11-22T00:32:26Z @AI(typewright-v1 TW-7 (c)-3, the plan's "`Assignable` and `T <: T|null`" mechanism, on the owner's ruling "Re-pin the two"): a write's value and a call's arguments are `Assignable` to their types; the write's and the two-argument call's pinned signatures are re-pinned by that ruling, and no other expected value changed.
//! - 2026-11-25T03:53:57Z @AI(typewright-v1 TW-7 (c) optional and rest arguments, on the owner's rulings "Given or None", "Stop at first unmapped" and "Exact rest slice"): a call's `trailing` parameters, a field appended LAST, render as `OptionalArg` bounds and a rest slice, and its body as `call_trailing`; its doc names the trailing parameters it does not take yet; a call with none renders as before, byte for byte. The existing test gives its calls no trailing parameters, and no expected value changed; the trailing call's test, appended LAST.
//! - 2026-11-25T03:53:57Z @AI(typewright-v1 TW-7 (c) index reads, on the owner's ruling "Plain Ex, like TsArray"): `Index`, a variant appended LAST: `index(&self, &i)`, ending in `read_index` and typed `OrUndefined`; its test, appended LAST.
//! - 2026-11-25T03:53:57Z @AI(typewright-v1 TW-7 (c) optional and rest arguments and index reads, on the owner's ruling "Earlier lines on earlier text"): `earlier`, appended LAST: whether an earlier mechanism already generated the member; its test, appended LAST.
//! - 2026-11-25T17:47:18Z @AI(typewright-v1 TW-7 (c) Promise spelling and `then`, on the owner's ruling "Out of every earlier line"): `before_promise`, appended LAST: whether a mechanism before Promise spelling generated the member (no type in its signature names `Promise`); `earlier` asks it too, so a member that names a promise is not earlier; the existing test's members name no promise and no expected value changed; the promise members' test, appended LAST.
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) TagKey, on the owner's rulings "`TagIn<M>` + first-wins TagKey", "Checked ledger" and "Required-parameter shapes"): `Keyed`, appended LAST: a call keyed by a tag; its arms in each method, and its test, appended LAST. A keyed member is neither `before_promise` nor `earlier`, a later mechanism's, so no earlier line is derived from it (the owner's ruling "Earlier lines on earlier text").
//! - 2026-11-26T14:27:20Z @AI(typewright-v1 TW-7 arrays, on the owner's rulings "Make it NonNull", "New `TsReadonlyArray<T>`" and "Exact element only"): `before_arrays`, appended LAST: whether a mechanism before arrays generated the member (its signature names no array marker and no dictionary only arrays made buildable); its test, appended LAST.
//! - 2026-11-27T23:05:48Z @AI(typewright-v1, the arrays ruling name in rustdoc): docs only: `TsReadonlyArray<T>` is in backticks wherever a doc comment names it, as in the ruling name "New `TsReadonlyArray<T>`", since rustdoc reads a bare `<T>` as an unclosed HTML tag and step 5 of verify.sh denies that warning; no other word changed.
//! - 2026-11-29T03:08:18Z @AI(typewright-v1 TW-7 general unions, on the owner's ruling "Structural name (Recommended)"): keep members introduced by primitive and DOM unions out of the first member revision.
//! - 2026-11-29T19:27:07Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): carry the checked DOM collection facts through generated member.
//! - 2026-11-29T20:11:35Z @AI(typewright-v1 TW-7 string or Algorithm, on the owner's ruling "Structural name (Recommended)"): keep the new algorithm signatures out of pre-array class history.
//! - 2026-11-29T20:12:31Z @AI(typewright-v1 TW-7 overloads, on the owner's ruling "Supplied JS arguments (Recommended)"): distinguish supplied-width calls in documentation and historical views.
//! - 2026-11-29T21:33:12Z @AI(typewright-v1 TW-7 string or URLPatternInit, on the owner's ruling "Structural name (Recommended)"): `before_url_pattern_input`, appended LAST: the member as the mechanisms before that union generated it, for the views every earlier revision line reads; its test, appended LAST.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A read, a write, a call, an index read or a keyed call of one member, with the 1-based line that declares it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GeneratedMember {
  /// `self.name`, typed `ty`.
  Read {
    /// The method's name.
    rust: std::string::String,
    /// The member's name in the file.
    dom: std::string::String,
    /// Its type.
    ty: crate::mapped_type::MappedType,
    /// Where it is declared.
    line: u32,
  },
  /// `self.name = value;`, with `value` typed `ty`.
  Write {
    /// The method's name (`set_` and the member's).
    rust: std::string::String,
    /// The member's name in the file.
    dom: std::string::String,
    /// The type it accepts.
    ty: crate::mapped_type::MappedType,
    /// Where it is declared.
    line: u32,
  },
  /// `self.name(args)`.
  Call {
    /// The method's name.
    rust: std::string::String,
    /// The member's name in the file.
    dom: std::string::String,
    /// Each required parameter's Rust name and type.
    parameters: std::vec::Vec<(std::string::String, crate::mapped_type::MappedType)>,
    /// The type it returns (`TsVoid` for `void`).
    returns: crate::mapped_type::MappedType,
    /// Where it is declared.
    line: u32,
    /// The optional and rest parameters it takes after `parameters`.
    trailing: crate::trailing::Trailing,
  },
  /// `self[index]`, typed `value | undefined`.
  Index {
    /// The type of the value at an index.
    value: crate::mapped_type::MappedType,
    /// Where its index signature is declared.
    line: u32,
  },
  /// `self.name('tag')`, its one argument a tag key's `NAME`.
  Keyed {
    /// The method's name.
    rust: std::string::String,
    /// The member's name in the file.
    dom: std::string::String,
    /// The keyed parameter's Rust name, for the doc line.
    parameter: std::string::String,
    /// The path of the one tag map the key must be in (`TagIn`), or none for a lookup over every map (`TagKey`).
    map: std::option::Option<std::string::String>,
    /// Whether it returns `T | null`.
    nullable: bool,
    /// The areas its map needs.
    areas: std::collections::BTreeSet<std::string::String>,
    /// Where its first keyed overload is declared.
    line: u32,
  },
}

impl GeneratedMember {
  /// The Rust method's name.
  pub fn rust(&self) -> &str {
    match self {
      GeneratedMember::Read { rust, .. }
      | GeneratedMember::Write { rust, .. }
      | GeneratedMember::Call { rust, .. } => rust,
      GeneratedMember::Index { .. } => "index",
      GeneratedMember::Keyed { rust, .. } => rust,
    }
  }

  /// The member's name in the file (`[number]` for an index read, which has none).
  pub fn dom(&self) -> &str {
    match self {
      GeneratedMember::Read { dom, .. }
      | GeneratedMember::Write { dom, .. }
      | GeneratedMember::Call { dom, .. } => dom,
      GeneratedMember::Index { .. } => "[number]",
      GeneratedMember::Keyed { dom, .. } => dom,
    }
  }

  /// How it reaches the member, as a hand member's access is named.
  pub fn access(&self) -> crate::hand_access::HandAccess {
    match self {
      GeneratedMember::Read { .. } => crate::hand_access::HandAccess::Read,
      GeneratedMember::Write { .. } => crate::hand_access::HandAccess::Write,
      GeneratedMember::Call { .. } => crate::hand_access::HandAccess::Call,
      GeneratedMember::Index { .. } => crate::hand_access::HandAccess::Read,
      GeneratedMember::Keyed { .. } => crate::hand_access::HandAccess::Call,
    }
  }

  /// The areas every type it names needs.
  pub fn areas(&self) -> std::collections::BTreeSet<std::string::String> {
    match self {
      GeneratedMember::Read { ty, .. } | GeneratedMember::Write { ty, .. } => ty.areas.clone(),
      GeneratedMember::Call {
        parameters,
        returns,
        trailing,
        ..
      } => parameters
        .iter()
        .chain(&trailing.optional)
        .chain(&trailing.rest)
        .flat_map(|(_, ty)| ty.areas.iter())
        .chain(returns.areas.iter())
        .cloned()
        .collect(),
      GeneratedMember::Index { value, .. } => value.areas.clone(),
      GeneratedMember::Keyed { areas, .. } => areas.clone(),
    }
  }

  /// Its doc line, naming what it prints and where the file declares it.
  pub fn doc(&self) -> std::string::String {
    match self {
      GeneratedMember::Read { dom, line, .. } => {
        std::format!("/// `self.{dom}` (lib.dom.d.ts line {line}).\n")
      }
      GeneratedMember::Write { dom, line, .. } => {
        std::format!("/// `self.{dom} = value;` (lib.dom.d.ts line {line}).\n")
      }
      GeneratedMember::Call {
        dom,
        parameters,
        line,
        trailing,
        ..
      } => {
        let names: std::vec::Vec<std::string::String> = parameters
          .iter()
          .map(|(name, _)| name.clone())
          .chain(
            trailing
              .optional
              .iter()
              .map(|(name, _)| std::format!("{name}?")),
          )
          .chain(
            trailing
              .rest
              .iter()
              .map(|(name, _)| std::format!("...{name}")),
          )
          .collect();
        let waiting = match trailing.waiting.as_slice() {
          [] => std::string::String::new(),
          left => std::format!(
            "; it does not take {} yet",
            left
              .iter()
              .map(|name| std::format!("`{name}`"))
              .collect::<std::vec::Vec<_>>()
              .join(", ")
          ),
        };
        let overload = if self.is_overload() {
          " Supplied-width overload."
        } else {
          ""
        };
        std::format!(
          "/// `self.{dom}({})` (lib.dom.d.ts line {line}){waiting}.{overload}\n",
          names.join(", ")
        )
      }
      GeneratedMember::Index { line, .. } => std::format!(
        "/// `self[index]`, or `undefined` when there is none (lib.dom.d.ts line {line}).\n"
      ),
      GeneratedMember::Keyed {
        dom,
        parameter,
        line,
        ..
      } => {
        std::format!("/// `self.{dom}({parameter})`, keyed by a tag (lib.dom.d.ts line {line}).\n")
      }
    }
  }

  /// Its signature, without a visibility and without a body.
  pub fn signature(&self) -> std::string::String {
    let ex =
      |ty: &crate::mapped_type::MappedType| std::format!("crate::rust::ex::Ex<'s, {}>", ty.rust);
    match self {
      GeneratedMember::Read { rust, ty, .. } => std::format!(
        "fn {rust}(&self) -> std::result::Result<{}, crate::error::build_error::BuildError>",
        ex(ty)
      ),
      GeneratedMember::Write { rust, ty, .. } => std::format!(
        "fn {rust}<R: crate::rust::ty::Ty, At: crate::rust::place::Place, V: crate::rust::assignable::Assignable<{}>>(&self, block: &mut crate::rust::block::Block<'s, '_, R, At>, value: &crate::rust::ex::Ex<'s, V>) -> std::result::Result<(), crate::error::build_error::BuildError>",
        ty.rust
      ),
      GeneratedMember::Call {
        rust,
        parameters,
        returns,
        trailing,
        ..
      } => {
        let bounds: std::vec::Vec<std::string::String> = parameters
          .iter()
          .enumerate()
          .map(|(index, (_, ty))| {
            std::format!("A{index}: crate::rust::assignable::Assignable<{}>", ty.rust)
          })
          .chain(
            trailing
              .optional
              .iter()
              .enumerate()
              .map(|(index, (_, ty))| {
                std::format!(
                  "O{index}: crate::rust::optional_arg::OptionalArg<'s, {}>",
                  ty.rust
                )
              }),
          )
          .collect();
        let generics = match bounds.as_slice() {
          [] => std::string::String::new(),
          _ => std::format!("<{}>", bounds.join(", ")),
        };
        let parameters: std::vec::Vec<std::string::String> = parameters
          .iter()
          .enumerate()
          .map(|(index, (name, _))| std::format!(", {name}: &crate::rust::ex::Ex<'s, A{index}>"))
          .chain(
            trailing
              .optional
              .iter()
              .enumerate()
              .map(|(index, (name, _))| std::format!(", {name}: O{index}")),
          )
          .chain(
            trailing
              .rest
              .iter()
              .map(|(name, ty)| std::format!(", {name}: &[&crate::rust::ex::Ex<'s, {}>]", ty.rust)),
          )
          .collect();
        std::format!(
          "fn {rust}{generics}(&self{}) -> std::result::Result<{}, crate::error::build_error::BuildError>",
          parameters.concat(),
          ex(returns)
        )
      }
      GeneratedMember::Index { value, .. } => std::format!(
        "fn index(&self, index: &crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>) -> crate::rust::ex::Ex<'s, crate::rust::or_undefined::OrUndefined<{}>>",
        value.rust
      ),
      GeneratedMember::Keyed {
        rust,
        map,
        nullable,
        ..
      } => {
        let (bound, element) = match map {
          std::option::Option::Some(map) => (
            std::format!("crate::rust::tag_in::TagIn<{map}>"),
            std::format!("<K as crate::rust::tag_in::TagIn<{map}>>::Element"),
          ),
          std::option::Option::None => (
            std::string::String::from("crate::rust::tag_key::TagKey"),
            std::string::String::from("<K as crate::rust::tag_key::TagKey>::Element"),
          ),
        };
        let returns = if *nullable {
          std::format!("crate::rust::nullable::Nullable<{element}>")
        } else {
          element
        };
        std::format!(
          "fn {rust}<K: {bound}>(&self, _key: K) -> std::result::Result<crate::rust::ex::Ex<'s, {returns}>, crate::error::build_error::BuildError>"
        )
      }
    }
  }

  /// Its body: the one primitive call it is.
  pub fn body(&self) -> std::string::String {
    match self {
      GeneratedMember::Read { dom, .. } => std::format!("self.read_member(\"{dom}\")"),
      GeneratedMember::Write { dom, .. } => {
        std::format!("block.assign_member(self, \"{dom}\", value)")
      }
      GeneratedMember::Call {
        dom,
        parameters,
        trailing,
        ..
      } => {
        let arguments: std::vec::Vec<std::string::String> = parameters
          .iter()
          .map(|(name, _)| std::format!("{name}.expr().clone()"))
          .collect();
        let refs: std::vec::Vec<std::string::String> = parameters
          .iter()
          .map(|(name, _)| std::format!("{name}.refs()"))
          .collect();
        let (arguments, refs) = match refs.as_slice() {
          [] => (
            std::string::String::from("std::vec::Vec::new()"),
            std::string::String::from("&[]"),
          ),
          [one] => (
            std::format!("std::vec![{}]", arguments.join(", ")),
            one.clone(),
          ),
          _ => (
            std::format!("std::vec![{}]", arguments.join(", ")),
            std::format!("&[{}].concat()", refs.join(", ")),
          ),
        };
        let given: std::vec::Vec<std::string::String> = trailing
          .optional
          .iter()
          .map(|(name, _)| {
            std::format!("crate::rust::optional_parts::OptionalParts::parts({name})")
          })
          .collect();
        let spread = trailing.rest.as_ref().map(|(name, _)| {
          std::format!(
            "{name}.iter().map(|item| crate::rust::optional_parts::OptionalParts::parts(*item))"
          )
        });
        match (given.as_slice(), spread) {
          ([], std::option::Option::None) => {
            std::format!("self.call_method(\"{dom}\", {arguments}, {refs})")
          }
          ([], std::option::Option::Some(spread)) => {
            std::format!("self.call_trailing(\"{dom}\", {arguments}, {refs}, {spread})")
          }
          (_, std::option::Option::None) => std::format!(
            "self.call_trailing(\"{dom}\", {arguments}, {refs}, [{}])",
            given.join(", ")
          ),
          (_, std::option::Option::Some(spread)) => std::format!(
            "self.call_trailing(\"{dom}\", {arguments}, {refs}, [{}].into_iter().chain({spread}))",
            given.join(", ")
          ),
        }
      }
      GeneratedMember::Index { .. } => std::string::String::from("self.read_index(index)"),
      GeneratedMember::Keyed { dom, .. } => std::format!(
        "self.call_method(\"{dom}\", std::vec![crate::domain::ts_module::expr::Expr::string(<K as crate::rust::tag_name::TagName>::NAME)], &[])"
      ),
    }
  }

  /// Whether a mechanism before optional and rest arguments and index reads already generated it: a read, a write,
  /// or a call with no trailing parameter, taken or left out, that names no `Promise` and is not keyed by a tag. A
  /// file's earlier revision lines read only these (the owner's rulings "Earlier lines on earlier text" and "Out of every
  /// earlier line").
  pub fn earlier(&self) -> bool {
    self.before_promise()
      && crate::named_union_line::named_union_line(&self.signature()).is_empty()
      && match self {
        GeneratedMember::Read { .. } | GeneratedMember::Write { .. } => true,
        GeneratedMember::Call { trailing, .. } => *trailing == crate::trailing::Trailing::default(),
        GeneratedMember::Index { .. } | GeneratedMember::Keyed { .. } => false,
      }
  }

  /// Whether a mechanism before Promise spelling already generated it: it is not keyed by a tag, which TagKey, a
  /// later mechanism, generates, and no type in its signature names `Promise`, which only that mechanism maps. The
  /// optional-and-rest and index lines read only these, as the earlier lines read only the earlier ones (the owner's
  /// rulings "Out of every earlier line" and "Earlier lines on earlier text").
  pub fn before_promise(&self) -> bool {
    self.before_collections()
      && !std::matches!(self, GeneratedMember::Keyed { .. })
      && !self.signature().contains("crate::rust::promise::Promise<")
  }

  /// Whether a mechanism before arrays already generated it: its signature names no array marker (`names_array`) and
  /// none of the paths `born` of the dictionaries only arrays made buildable (`array_born_dictionaries`), which only
  /// that mechanism maps. Every view an earlier revision line is derived from reads only these (the arrays extension
  /// of the owner's rulings "Earlier lines on earlier text" and "Out of every earlier line").
  pub fn before_arrays(&self, born: &[std::string::String]) -> bool {
    let signature = self.signature();
    self.before_collections()
      && !signature.contains("crate::rust::string_or_algorithm::StringOrAlgorithm")
      && !crate::names_array::names_array(&signature)
      && !born.iter().any(|path| signature.contains(path.as_str()))
  }
  /// Whether the signature was available before collection markers.
  pub fn before_collections(&self) -> bool {
    !self.is_overload()
      && crate::collection_line::collection_line(&self.signature(), false).is_empty()
  }
  /// Only finite instance calls have a generated name derived from the JS name and supplied width.
  pub fn is_overload(&self) -> bool {
    matches!(self, Self::Call {rust, dom, parameters, ..} if {
      let base = crate::fold_member_name::fold_member_name(dom);
      let width = std::format!("{}_{}",base.trim_end_matches('_'),parameters.len());
      rust == &width || rust.strip_prefix(&width).is_some_and(|suffix| suffix.starts_with('_'))
    })
  }
  /// Parameter names document the source. Two finite descriptors forward the same call when
  /// their member, ordered parameter types and result agree.
  pub fn same_overload(&self, other: &Self) -> bool {
    let (
      Self::Call {
        dom,
        parameters,
        returns,
        ..
      },
      Self::Call {
        dom: next,
        parameters: args,
        returns: value,
        ..
      },
    ) = (self, other)
    else {
      return false;
    };
    self.is_overload()
      && other.is_overload()
      && dom == next
      && returns == value
      && parameters
        .iter()
        .map(|(_, ty)| ty)
        .eq(args.iter().map(|(_, ty)| ty))
  }

  /// The member as the mechanisms before `string | URLPatternInit` generated it, which every view an earlier revision
  /// line reads holds in its place. Only that union maps to `StringOrUrlPatternInit`, so a member that names it as a
  /// read or written type, an index value, a required parameter or a result had no earlier form: none. A call that
  /// takes it at an optional or rest parameter stopped before that one (the owner's ruling "Stop at first unmapped"), and
  /// its doc names that parameter and every later one as not taken yet. Any other member is unchanged.
  pub fn before_url_pattern_input(&self) -> std::option::Option<Self> {
    let union = "crate::rust::string_or_url_pattern_init::StringOrUrlPatternInit";
    let names = |ty: &crate::mapped_type::MappedType| ty.rust.contains(union);
    match self {
      GeneratedMember::Call {
        rust,
        dom,
        parameters,
        returns,
        line,
        trailing,
      } if !parameters.iter().any(|(_, ty)| names(ty)) && !names(returns) => {
        let std::option::Option::Some(cut) = trailing
          .optional
          .iter()
          .chain(&trailing.rest)
          .position(|(_, ty)| names(ty))
        else {
          return std::option::Option::Some(self.clone());
        };
        let left: std::vec::Vec<std::string::String> = trailing
          .optional
          .iter()
          .map(|(name, _)| std::format!("{name}?"))
          .chain(
            trailing
              .rest
              .iter()
              .map(|(name, _)| std::format!("...{name}")),
          )
          .skip(cut)
          .chain(trailing.waiting.iter().cloned())
          .collect();
        std::option::Option::Some(GeneratedMember::Call {
          rust: rust.clone(),
          dom: dom.clone(),
          parameters: parameters.clone(),
          returns: returns.clone(),
          line: *line,
          trailing: crate::trailing::Trailing {
            optional: trailing.optional.iter().take(cut).cloned().collect(),
            rest: std::option::Option::None,
            waiting: left,
          },
        })
      }
      member => (!member.signature().contains(union)).then(|| member.clone()),
    }
  }
}

#[cfg(test)]
mod tests {
  fn ty(rust: &str, areas: &[&str]) -> crate::mapped_type::MappedType {
    crate::mapped_type::MappedType {
      rust: std::string::String::from(rust),
      areas: areas
        .iter()
        .map(|area| std::string::String::from(*area))
        .collect(),
      nullable: false,
    }
  }

  #[test]
  fn each_kind_renders_the_primitive_a_hand_member_ends_in() {
    // Test: a read, a write, a call of no, one and two parameters each give their doc line, signature and body,
    // and their names, access and areas.
    // Justification: these strings are the generated Rust; a call's refs spelt as a hand member's are what keeps a
    // generated member's printed program identical to a hand one's, and each argument's own `Assignable` bound is
    // what lets two arguments be two different subtypes.
    let string = ty("S", &[]);
    let read = super::GeneratedMember::Read {
      rust: std::string::String::from("node_name"),
      dom: std::string::String::from("nodeName"),
      ty: ty("N", &["core"]),
      line: 7,
    };
    std::assert_eq!(read.doc(), "/// `self.nodeName` (lib.dom.d.ts line 7).\n");
    std::assert_eq!(
      read.signature(),
      "fn node_name(&self) -> std::result::Result<crate::rust::ex::Ex<'s, N>, crate::error::build_error::BuildError>"
    );
    std::assert_eq!(read.body(), "self.read_member(\"nodeName\")");
    std::assert_eq!(
      (read.rust(), read.dom(), read.access()),
      (
        "node_name",
        "nodeName",
        crate::hand_access::HandAccess::Read
      )
    );
    std::assert_eq!(
      read.areas(),
      ["core"]
        .map(std::string::String::from)
        .into_iter()
        .collect()
    );
    let write = super::GeneratedMember::Write {
      rust: std::string::String::from("set_title"),
      dom: std::string::String::from("title"),
      ty: string.clone(),
      line: 8,
    };
    std::assert_eq!(
      write.doc(),
      "/// `self.title = value;` (lib.dom.d.ts line 8).\n"
    );
    std::assert_eq!(
      write.signature(),
      "fn set_title<R: crate::rust::ty::Ty, At: crate::rust::place::Place, V: crate::rust::assignable::Assignable<S>>(&self, block: &mut crate::rust::block::Block<'s, '_, R, At>, value: &crate::rust::ex::Ex<'s, V>) -> std::result::Result<(), crate::error::build_error::BuildError>"
    );
    std::assert_eq!(write.body(), "block.assign_member(self, \"title\", value)");
    std::assert_eq!(write.access(), crate::hand_access::HandAccess::Write);
    let call = |parameters: &[&str]| super::GeneratedMember::Call {
      rust: std::string::String::from("has"),
      dom: std::string::String::from("has"),
      parameters: parameters
        .iter()
        .map(|name| (std::string::String::from(*name), string.clone()))
        .collect(),
      returns: ty("B", &["html"]),
      line: 9,
      trailing: crate::trailing::Trailing::default(),
    };
    std::assert_eq!(call(&[]).doc(), "/// `self.has()` (lib.dom.d.ts line 9).\n");
    std::assert_eq!(
      call(&[]).signature(),
      "fn has(&self) -> std::result::Result<crate::rust::ex::Ex<'s, B>, crate::error::build_error::BuildError>"
    );
    std::assert_eq!(
      call(&[]).body(),
      "self.call_method(\"has\", std::vec::Vec::new(), &[])"
    );
    std::assert_eq!(
      call(&["a"]).body(),
      "self.call_method(\"has\", std::vec![a.expr().clone()], a.refs())"
    );
    std::assert_eq!(
      call(&["a", "b"]).doc(),
      "/// `self.has(a, b)` (lib.dom.d.ts line 9).\n"
    );
    std::assert_eq!(
      call(&["a", "b"]).signature(),
      "fn has<A0: crate::rust::assignable::Assignable<S>, A1: crate::rust::assignable::Assignable<S>>(&self, a: &crate::rust::ex::Ex<'s, A0>, b: &crate::rust::ex::Ex<'s, A1>) -> std::result::Result<crate::rust::ex::Ex<'s, B>, crate::error::build_error::BuildError>"
    );
    std::assert_eq!(
      call(&["a", "b"]).body(),
      "self.call_method(\"has\", std::vec![a.expr().clone(), b.expr().clone()], &[a.refs(), b.refs()].concat())"
    );
    std::assert_eq!(call(&["a"]).access(), crate::hand_access::HandAccess::Call);
    std::assert_eq!(
      call(&["a"]).areas(),
      ["html"]
        .map(std::string::String::from)
        .into_iter()
        .collect()
    );
  }

  #[test]
  fn a_call_takes_optional_args_and_a_rest_slice_after_its_required_arguments() {
    // Test: `toDataURL(a, b?, c?, ...d)` documents `b` and `c` as optional and `d` as a rest; its signature bounds `a`
    // by `Assignable`, `b` and `c` by `OptionalArg` at their own types, and takes `d` as a slice of `R`; its body
    // passes `a` and then the parts of `b`, `c` and each item of `d` to `call_trailing`; and it needs the areas of
    // every type, `media` from `b` and `net` from `d`. A call with only an optional parameter passes an array of its
    // parts, and its doc names the parameters it does not take yet; one with only a rest parameter passes its items;
    // and one that takes none of its trailing parameters is a plain `call_method`, its doc naming them.
    // Justification: these strings are the generated Rust; an optional argument bound at another type, or a rest
    // passed before the optional ones, compiles a call TypeScript refuses or prints its arguments out of place, and
    // a member gated without a trailing type's area breaks the build without that area. A doc that did not name the
    // parameters left out would present a shortened call as the whole member.
    let s = std::string::String::from;
    let call =
      |parameters: std::vec::Vec<(std::string::String, crate::mapped_type::MappedType)>,
       trailing: crate::trailing::Trailing| super::GeneratedMember::Call {
        rust: s("to_data_url"),
        dom: s("toDataURL"),
        parameters,
        returns: ty("B", &[]),
        line: 9,
        trailing,
      };
    let full = call(
      std::vec![(s("a"), ty("S", &[]))],
      crate::trailing::Trailing {
        optional: std::vec![(s("b"), ty("N", &["media"])), (s("c"), ty("S", &[]))],
        rest: std::option::Option::Some((s("d"), ty("R", &["net"]))),
        waiting: std::vec::Vec::new(),
      },
    );
    std::assert_eq!(
      full.doc(),
      "/// `self.toDataURL(a, b?, c?, ...d)` (lib.dom.d.ts line 9).\n"
    );
    std::assert_eq!(
      full.signature(),
      "fn to_data_url<A0: crate::rust::assignable::Assignable<S>, O0: crate::rust::optional_arg::OptionalArg<'s, N>, O1: crate::rust::optional_arg::OptionalArg<'s, S>>(&self, a: &crate::rust::ex::Ex<'s, A0>, b: O0, c: O1, d: &[&crate::rust::ex::Ex<'s, R>]) -> std::result::Result<crate::rust::ex::Ex<'s, B>, crate::error::build_error::BuildError>"
    );
    std::assert_eq!(
      full.body(),
      "self.call_trailing(\"toDataURL\", std::vec![a.expr().clone()], a.refs(), [crate::rust::optional_parts::OptionalParts::parts(b), crate::rust::optional_parts::OptionalParts::parts(c)].into_iter().chain(d.iter().map(|item| crate::rust::optional_parts::OptionalParts::parts(*item))))"
    );
    std::assert_eq!(
      full.areas(),
      ["media", "net"]
        .map(std::string::String::from)
        .into_iter()
        .collect()
    );
    let optional = call(
      std::vec::Vec::new(),
      crate::trailing::Trailing {
        optional: std::vec![(s("b"), ty("N", &[]))],
        rest: std::option::Option::None,
        waiting: std::vec![s("c?"), s("...d")],
      },
    );
    std::assert_eq!(
      optional.doc(),
      "/// `self.toDataURL(b?)` (lib.dom.d.ts line 9); it does not take `c?`, `...d` yet.\n"
    );
    std::assert_eq!(
      optional.signature(),
      "fn to_data_url<O0: crate::rust::optional_arg::OptionalArg<'s, N>>(&self, b: O0) -> std::result::Result<crate::rust::ex::Ex<'s, B>, crate::error::build_error::BuildError>"
    );
    std::assert_eq!(
      optional.body(),
      "self.call_trailing(\"toDataURL\", std::vec::Vec::new(), &[], [crate::rust::optional_parts::OptionalParts::parts(b)])"
    );
    let rest = call(
      std::vec::Vec::new(),
      crate::trailing::Trailing {
        optional: std::vec::Vec::new(),
        rest: std::option::Option::Some((s("d"), ty("R", &[]))),
        waiting: std::vec::Vec::new(),
      },
    );
    std::assert_eq!(
      rest.doc(),
      "/// `self.toDataURL(...d)` (lib.dom.d.ts line 9).\n"
    );
    std::assert_eq!(
      rest.signature(),
      "fn to_data_url(&self, d: &[&crate::rust::ex::Ex<'s, R>]) -> std::result::Result<crate::rust::ex::Ex<'s, B>, crate::error::build_error::BuildError>"
    );
    std::assert_eq!(
      rest.body(),
      "self.call_trailing(\"toDataURL\", std::vec::Vec::new(), &[], d.iter().map(|item| crate::rust::optional_parts::OptionalParts::parts(*item)))"
    );
    let shortened = call(
      std::vec::Vec::new(),
      crate::trailing::Trailing {
        optional: std::vec::Vec::new(),
        rest: std::option::Option::None,
        waiting: std::vec![s("arg?")],
      },
    );
    std::assert_eq!(
      shortened.doc(),
      "/// `self.toDataURL()` (lib.dom.d.ts line 9); it does not take `arg?` yet.\n"
    );
    std::assert_eq!(
      shortened.body(),
      "self.call_method(\"toDataURL\", std::vec::Vec::new(), &[])"
    );
  }

  #[test]
  fn an_index_read_is_self_at_a_number_typed_maybe_undefined() {
    // Test: an index read of `E` (area `html`, line 5) is `index`, named `[number]` in the file's terms, a read; its
    // doc, signature and body are `self[index]` taking a `TsNumber` and giving `OrUndefined<E>` through `read_index`;
    // and it needs `html`.
    // Justification: an index may be past the end, so a read typed `E` would claim a value that may be absent; and
    // the body is the one primitive every index read ends in, so a generated one prints what `TsArray::index` does.
    let index = super::GeneratedMember::Index {
      value: ty("E", &["html"]),
      line: 5,
    };
    std::assert_eq!(
      (index.rust(), index.dom(), index.access()),
      ("index", "[number]", crate::hand_access::HandAccess::Read)
    );
    std::assert_eq!(
      index.doc(),
      "/// `self[index]`, or `undefined` when there is none (lib.dom.d.ts line 5).\n"
    );
    std::assert_eq!(
      index.signature(),
      "fn index(&self, index: &crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>) -> crate::rust::ex::Ex<'s, crate::rust::or_undefined::OrUndefined<E>>"
    );
    std::assert_eq!(index.body(), "self.read_index(index)");
    std::assert_eq!(
      index.areas(),
      ["html"]
        .map(std::string::String::from)
        .into_iter()
        .collect()
    );
  }

  #[test]
  fn only_a_read_a_write_and_a_call_without_trailing_parameters_are_earlier() {
    // Test: a read, a write and a call with no trailing parameter are earlier; a call that takes an optional
    // parameter, one that takes a rest parameter, one that only leaves a parameter out (`waiting`), and an index read
    // are not.
    // Justification: the earlier mechanisms' revision lines are derived from the earlier members only, so a member
    // this mechanism added that counted as earlier would stamp a line those mechanisms never earned, and an earlier
    // one that did not would drop a line they did.
    let s = std::string::String::from;
    let call = |trailing: crate::trailing::Trailing| super::GeneratedMember::Call {
      rust: s("f"),
      dom: s("f"),
      parameters: std::vec::Vec::new(),
      returns: ty("V", &[]),
      line: 1,
      trailing,
    };
    let trailing = |optional: bool, rest: bool, waiting: bool| crate::trailing::Trailing {
      optional: if optional {
        std::vec![(s("a"), ty("S", &[]))]
      } else {
        std::vec::Vec::new()
      },
      rest: rest.then(|| (s("b"), ty("S", &[]))),
      waiting: if waiting {
        std::vec![s("c?")]
      } else {
        std::vec::Vec::new()
      },
    };
    let read = super::GeneratedMember::Read {
      rust: s("a"),
      dom: s("a"),
      ty: ty("S", &[]),
      line: 1,
    };
    let write = super::GeneratedMember::Write {
      rust: s("set_a"),
      dom: s("a"),
      ty: ty("S", &[]),
      line: 1,
    };
    std::assert_eq!(
      [
        read.earlier(),
        write.earlier(),
        call(crate::trailing::Trailing::default()).earlier(),
        call(trailing(true, false, false)).earlier(),
        call(trailing(false, true, false)).earlier(),
        call(trailing(false, false, true)).earlier(),
        super::GeneratedMember::Index {
          value: ty("S", &[]),
          line: 1
        }
        .earlier(),
      ],
      [true, true, true, false, false, false, false]
    );
  }

  #[test]
  fn a_member_that_names_a_promise_is_neither_before_promise_nor_earlier() {
    // Test: a read typed by a promise, a call that returns one, a call that takes one as an optional argument and an
    // index read of one are not `before_promise`, and none of them is `earlier`, though the read and the call that
    // returns one would be by their shape; a read of a plain type and an optional call of plain types are
    // `before_promise`, and only the read is `earlier`.
    // Justification: the optional-and-rest and index lines are derived from the members a mechanism before Promise
    // spelling generated, and the earlier lines from the earlier ones among them, so a member that names a promise
    // counted there would stamp a line those mechanisms never earned (the owner's ruling "Out of every earlier line").
    let s = std::string::String::from;
    let promise = || ty("crate::rust::promise::Promise<S>", &[]);
    let read = |value: crate::mapped_type::MappedType| super::GeneratedMember::Read {
      rust: s("a"),
      dom: s("a"),
      ty: value,
      line: 1,
    };
    let call = |returns: crate::mapped_type::MappedType,
                optional: crate::mapped_type::MappedType| {
      super::GeneratedMember::Call {
        rust: s("f"),
        dom: s("f"),
        parameters: std::vec::Vec::new(),
        returns,
        line: 1,
        trailing: crate::trailing::Trailing {
          optional: std::vec![(s("o"), optional)],
          rest: std::option::Option::None,
          waiting: std::vec::Vec::new(),
        },
      }
    };
    let returning = super::GeneratedMember::Call {
      rust: s("g"),
      dom: s("g"),
      parameters: std::vec::Vec::new(),
      returns: promise(),
      line: 1,
      trailing: crate::trailing::Trailing::default(),
    };
    let members = [
      read(promise()),
      returning,
      call(ty("V", &[]), promise()),
      super::GeneratedMember::Index {
        value: promise(),
        line: 1,
      },
      read(ty("S", &[])),
      call(ty("V", &[]), ty("S", &[])),
    ];
    std::assert_eq!(
      members
        .iter()
        .map(|member| (member.before_promise(), member.earlier()))
        .collect::<std::vec::Vec<_>>(),
      std::vec![
        (false, false),
        (false, false),
        (false, false),
        (false, false),
        (true, true),
        (true, false),
      ]
    );
  }

  #[test]
  fn a_keyed_member_takes_a_tag_key_and_calls_with_its_name() {
    // Test: a keyed member of one map is bounded `TagIn<M>` and returns its `Element`; one of the lookup is bounded
    // `TagKey` and returns `Nullable` of its `Element`; each passes the key's `NAME` as its one argument and reads
    // nothing else, is a call, and needs its map's areas; and, a later mechanism's, it is neither `before_promise`
    // nor `earlier`.
    // Justification: these strings are the generated Rust; a keyed member that took a string, returned another
    // element or passed another name would compile and print another script, and one counted in either view would
    // stamp an earlier mechanism's revision line on a file it never changed (the owner's ruling "Earlier lines on earlier
    // text").
    let s = std::string::String::from;
    let made = super::GeneratedMember::Keyed {
      rust: s("create_element"),
      dom: s("createElement"),
      parameter: s("tag_name"),
      map: std::option::Option::Some(s("m::HtmlMap")),
      nullable: false,
      areas: [s("core")].into_iter().collect(),
      line: 12,
    };
    std::assert_eq!(
      made.doc(),
      "/// `self.createElement(tag_name)`, keyed by a tag (lib.dom.d.ts line 12).\n"
    );
    std::assert_eq!(
      made.signature(),
      "fn create_element<K: crate::rust::tag_in::TagIn<m::HtmlMap>>(&self, _key: K) -> std::result::Result<crate::rust::ex::Ex<'s, <K as crate::rust::tag_in::TagIn<m::HtmlMap>>::Element>, crate::error::build_error::BuildError>"
    );
    std::assert_eq!(
      made.body(),
      "self.call_method(\"createElement\", std::vec![crate::domain::ts_module::expr::Expr::string(<K as crate::rust::tag_name::TagName>::NAME)], &[])"
    );
    std::assert_eq!(
      (made.rust(), made.dom(), made.access()),
      (
        "create_element",
        "createElement",
        crate::hand_access::HandAccess::Call
      )
    );
    std::assert_eq!(made.areas(), [s("core")].into_iter().collect());
    std::assert_eq!((made.before_promise(), made.earlier()), (false, false));
    let found = super::GeneratedMember::Keyed {
      rust: s("query_selector"),
      dom: s("querySelector"),
      parameter: s("selectors"),
      map: std::option::Option::None,
      nullable: true,
      areas: std::collections::BTreeSet::new(),
      line: 27,
    };
    std::assert_eq!(
      found.signature(),
      "fn query_selector<K: crate::rust::tag_key::TagKey>(&self, _key: K) -> std::result::Result<crate::rust::ex::Ex<'s, crate::rust::nullable::Nullable<<K as crate::rust::tag_key::TagKey>::Element>>, crate::error::build_error::BuildError>"
    );
  }

  #[test]
  fn a_member_that_names_an_array_or_a_born_dictionary_is_not_before_arrays() {
    // Test: of the paths born of arrays `[Born]`, a read of `TsArray<S>`, a write of `Nullable<TsReadonlyArray<S>>`, a
    // call returning `Promise<TsReadonlyArray<S>>`, a call taking `Born`, and an index read of `TsArray<S>` are not
    // `before_arrays`; a read of `S`, a call taking `Older` and returning `Promise<S>`, and an index read of `S` are.
    // Justification: an earlier mechanism's line is derived only from members that are `before_arrays`, so a member
    // the arrays mechanism generated, by an array it names or by a dictionary only arrays made buildable, which names
    // no array itself, must not count, and one an earlier mechanism generated must (the arrays extension of the owner's
    // rulings "Earlier lines on earlier text" and "Out of every earlier line").
    let s = std::string::String::from;
    let born = [s("crate::rust::dom::core::born::Born")];
    let read = |rust: &str| super::GeneratedMember::Read {
      rust: s("r"),
      dom: s("r"),
      ty: ty(rust, &[]),
      line: 1,
    };
    let call = |parameter: &str, returns: &str| super::GeneratedMember::Call {
      rust: s("c"),
      dom: s("c"),
      parameters: std::vec![(s("a"), ty(parameter, &[]))],
      returns: ty(returns, &[]),
      line: 1,
      trailing: crate::trailing::Trailing::default(),
    };
    let index = |rust: &str| super::GeneratedMember::Index {
      value: ty(rust, &[]),
      line: 1,
    };
    let members = [
      read("crate::rust::ts_array::TsArray<S>"),
      super::GeneratedMember::Write {
        rust: s("set_w"),
        dom: s("w"),
        ty: ty(
          "crate::rust::nullable::Nullable<crate::rust::ts_readonly_array::TsReadonlyArray<S>>",
          &[],
        ),
        line: 1,
      },
      call(
        "S",
        "crate::rust::promise::Promise<crate::rust::ts_readonly_array::TsReadonlyArray<S>>",
      ),
      call("crate::rust::dom::core::born::Born", "S"),
      index("crate::rust::ts_array::TsArray<S>"),
      read("S"),
      call(
        "crate::rust::dom::core::older::Older",
        "crate::rust::promise::Promise<S>",
      ),
      index("S"),
    ];
    std::assert_eq!(
      members
        .iter()
        .map(|member| member.before_arrays(&born))
        .collect::<std::vec::Vec<_>>(),
      std::vec![false, false, false, false, false, true, true, true]
    );
  }

  #[test]
  fn a_collection_signature_is_absent_from_all_earlier_views() {
    // Test: the only new member on an owner is a collection read.
    // Justification: none of the old views may claim a trait or an array introduced through a collection.
    let member = super::GeneratedMember::Read {
      rust: "children".into(),
      dom: "children".into(),
      line: 1,
      ty: crate::mapped_type::MappedType {
        rust: "crate::rust::dom::core::node_list_of::NodeListOf<X>".into(),
        areas: Default::default(),
        nullable: false,
      },
    };
    assert!(!member.before_collections());
    assert!(!member.earlier());
    assert!(!member.before_promise());
    assert!(!member.before_arrays(&[]));
  }

  #[test]
  fn a_member_of_the_url_pattern_input_has_its_earlier_form_or_none() {
    // Test: a call taking the union at its first optional parameter, before a rest parameter, stops before it, its doc
    // naming both; one taking it at its second optional parameter keeps the first; one taking it at its rest parameter
    // keeps its optional one; a call that already waited keeps its waiting tail after the cut; a call taking the union
    // as a required parameter or giving it, a read of it and an index read of it have no earlier form; a call and a
    // read that do not name it are unchanged.
    // Justification: every earlier revision line is derived from these forms, so the earlier views must hold each
    // member exactly as the mechanisms before the union generated it (the owner's ruling "Stop at first unmapped").
    let s = std::string::String::from;
    let union = "crate::rust::string_or_url_pattern_init::StringOrUrlPatternInit";
    let text = ty("S", &[]);
    let input = ty(union, &["core"]);
    let call =
      |parameters: std::vec::Vec<(std::string::String, crate::mapped_type::MappedType)>,
       returns: crate::mapped_type::MappedType,
       trailing: crate::trailing::Trailing| super::GeneratedMember::Call {
        rust: s("test"),
        dom: s("test"),
        parameters,
        returns,
        line: 3,
        trailing,
      };
    let trailing = |optional: &[(&str, &crate::mapped_type::MappedType)],
                    rest: std::option::Option<(&str, &crate::mapped_type::MappedType)>,
                    waiting: &[&str]| crate::trailing::Trailing {
      optional: optional
        .iter()
        .map(|(name, ty)| (std::string::String::from(*name), (*ty).clone()))
        .collect(),
      rest: rest.map(|(name, ty)| (std::string::String::from(name), ty.clone())),
      waiting: waiting
        .iter()
        .map(|name| std::string::String::from(*name))
        .collect(),
    };
    let first = call(
      std::vec![(s("key"), text.clone())],
      ty("B", &[]),
      trailing(
        &[("input", &input), ("base_url", &text)],
        Some(("more", &text)),
        &[],
      ),
    );
    let earlier = first.before_url_pattern_input().unwrap();
    std::assert_eq!(
      earlier,
      call(
        std::vec![(s("key"), text.clone())],
        ty("B", &[]),
        trailing(&[], None, &["input?", "base_url?", "...more"]),
      )
    );
    std::assert_eq!(
      earlier.doc(),
      "/// `self.test(key)` (lib.dom.d.ts line 3); it does not take `input?`, `base_url?`, `...more` yet.\n"
    );
    std::assert!(!earlier.signature().contains(union));
    std::assert_eq!(
      call(
        std::vec::Vec::new(),
        ty("B", &[]),
        trailing(&[("flag", &text), ("input", &input)], None, &[]),
      )
      .before_url_pattern_input(),
      Some(call(
        std::vec::Vec::new(),
        ty("B", &[]),
        trailing(&[("flag", &text)], None, &["input?"]),
      ))
    );
    std::assert_eq!(
      call(
        std::vec::Vec::new(),
        ty("B", &[]),
        trailing(&[("flag", &text)], Some(("inputs", &input)), &[]),
      )
      .before_url_pattern_input(),
      Some(call(
        std::vec::Vec::new(),
        ty("B", &[]),
        trailing(&[("flag", &text)], None, &["...inputs"]),
      ))
    );
    std::assert_eq!(
      call(
        std::vec::Vec::new(),
        ty("B", &[]),
        trailing(&[("input", &input)], None, &["later?"]),
      )
      .before_url_pattern_input(),
      Some(call(
        std::vec::Vec::new(),
        ty("B", &[]),
        trailing(&[], None, &["input?", "later?"]),
      ))
    );
    let nullable = ty(
      &std::format!("crate::rust::nullable::Nullable<{union}>"),
      &["core"],
    );
    for member in [
      call(
        std::vec![(s("input"), input.clone())],
        ty("B", &[]),
        crate::trailing::Trailing::default(),
      ),
      call(
        std::vec::Vec::new(),
        ty(
          &std::format!("crate::rust::ts_array::TsArray<{union}>"),
          &["core"],
        ),
        crate::trailing::Trailing::default(),
      ),
      super::GeneratedMember::Read {
        rust: s("inputs"),
        dom: s("inputs"),
        ty: nullable.clone(),
        line: 4,
      },
      super::GeneratedMember::Index {
        value: input.clone(),
        line: 5,
      },
    ] {
      std::assert_eq!(member.before_url_pattern_input(), None, "{member:?}");
    }
    for member in [
      call(
        std::vec![(s("key"), text.clone())],
        ty("B", &[]),
        trailing(&[("base_url", &text)], None, &["later?"]),
      ),
      super::GeneratedMember::Read {
        rust: s("label"),
        dom: s("label"),
        ty: text.clone(),
        line: 6,
      },
    ] {
      std::assert_eq!(member.before_url_pattern_input(), Some(member.clone()));
    }
  }
}
