//! `read_hand_surface`: the hand markers, members, event keys and `DomInterface` table, read with `syn`.
//!
//! Only each file's top-level items are read, so a fixture in a `mod tests` (`block.rs`'s `Unspelled` key) is not
//! part of the surface. A marker is a type whose name is the naming rule's name for a lib type (`lib_names`); the
//! language markers (`TsString`, `Nullable`, `Promise`, ..) name no lib.dom type and are not read as markers.
//! What is read:
//! - `impl Ty for M`: the marker `M` and the spelling its `spelling` returns;
//! - `impl Extends<A> for M`: an edge of `M` (the reflexive blanket `impl<T> Extends<T> for T` is for `T`, which
//!   names no lib type);
//! - `impl Ambient for M`: `M`'s reach, the last segment of its `type Reach` (`Everywhere`, `DomOnly`), or a type
//!   parameter's reach written whole (`<T as Ambient>::Reach`, `reach_text`);
//! - `impl .. Ex<'s, M>` and `impl<I: Extends<M>> Ex<'s, I>`: `M`'s members, each by `read_member_fn`;
//!   when `M` is generic there (`impl<'s, T: Ty> Ex<'s, TsMap<T>>`), its type arguments and the block's type
//!   parameters (`generic_owner`), which every such block must give alike;
//! - `impl EventKey for K`: the key, its `NAME` and its `Event`;
//! - `impl .. Block<..>`: the names of its methods, and the marker `add_event_listener` takes its `target` as;
//! - `enum DomInterface` and `impl DomInterface`: each variant with its `text`, `is_node`, `has_class` and
//!   `in_worker`.
//! - `impl .. Ex<'s, T>` and `impl .. Var<'s, T>` with no inline trait bound narrower than `Ty`, trait impls included: the names of
//!   the methods every value has.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-11-21T01:08:15Z @AI(typewright-v1 TW-7 step (b), on the owner's rulings "Refuse every lib name" and "Two tables"): only a unit variant of `DomInterface` is a hand interface; `Lib(LibClass)` holds the generated table.
//! - 2026-11-21T14:33:06Z @AI(typewright-v1 TW-7 (c)-2, on the owner's ruling "Traits + prelude"): the methods every `Ex` or `Var` has, read into `every_value`.
//! - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) gated globals): the names of the `Block` methods, read into `block_methods`; their test, appended LAST.
//! - 2026-11-25T23:24:18Z @AI(typewright-v1 TW-7 step (e), on the owner's rulings "Admit in_worker names" and "Re-pin both"): each variant's `in_worker` is read when `impl DomInterface` has the fn, as `has_class` is; the test literals gain `in_worker: None`, and a test, appended last, reads it and refuses a variant missing from it.
//! - 2026-11-28T20:57:53Z @AI(typewright-v1 iteration landing I3, on the owner's ruling "Full combinator set"): keep methods restricted to an array out of the methods every value has.
//! - 2026-11-29T19:27:07Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): carry the checked DOM collection facts through read hand surface.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): a marker's spelling is read from `spelling`, the one required `Ty` item, and an impl without one is refused naming it; the test's markers give `spelling`, `EventTarget`'s through `LibClass`.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `impl Ambient for M` of a lib type's name gives `M`'s reach (`HandSurface::reaches`), the last segment of its `type Reach`; its test, appended last.
//! - 2026-12-30T06:00:13Z @AI(typewright-v1 0.2.0 Phase D step (b), Map and Set under the ES check, on the owner's ruling "Check in place (Recommended)"): a generic owner's type arguments and its blocks' type parameters are recorded in `generic_owners` (`generic_owner`, before the tests), and blocks that give one owner different arguments are refused. A type parameter's reach is read whole (`reach_text`, appended last). A test of both.

fn functions(block: &syn::ItemImpl) -> impl Iterator<Item = &syn::ImplItemFn> {
  block.items.iter().filter_map(|item| match item {
    syn::ImplItem::Fn(function) => std::option::Option::Some(function),
    _ => std::option::Option::None,
  })
}

fn trait_name(block: &syn::ItemImpl) -> std::option::Option<crate::hand_type::HandType> {
  let (_, path, _) = block.trait_.as_ref()?;
  crate::syn_segment_type::syn_segment_type(path.segments.last()?)
}

fn for_every_value(block: &syn::ItemImpl, subject: &crate::hand_type::HandType) -> bool {
  let [argument] = subject.arguments.as_slice() else {
    return false;
  };
  (subject.name == "Ex" || subject.name == "Var")
    && block
      .generics
      .params
      .iter()
      .any(|parameter| match parameter {
        syn::GenericParam::Type(ty) => {
          ty.ident == argument.name
            && !ty.bounds.iter().any(|bound| match bound {
              syn::TypeParamBound::Trait(bound) => bound
                .path
                .segments
                .last()
                .is_some_and(|segment| segment.ident != "Ty"),
              _ => false,
            })
        }
        _ => false,
      })
}

fn listener_target(function: &syn::ImplItemFn) -> std::option::Option<std::string::String> {
  function.sig.inputs.iter().find_map(|input| match input {
    syn::FnArg::Typed(typed) => match (typed.pat.as_ref(), typed.ty.as_ref()) {
      (syn::Pat::Ident(name), syn::Type::Reference(reference)) if name.ident == "target" => {
        match crate::syn_hand_type::syn_hand_type(&reference.elem)? {
          crate::hand_type::HandType { name, arguments } if name == "Var" => {
            arguments.into_iter().next().map(|marker| marker.name)
          }
          _ => std::option::Option::None,
        }
      }
      _ => std::option::Option::None,
    },
    syn::FnArg::Receiver(_) => std::option::Option::None,
  })
}

/// The hand surface of `sources` (each a crate-relative path and its text), with `lib_names` mapping each Rust
/// type name the naming rule gives a lib type to that lib type.
pub fn read_hand_surface(
  sources: &[(std::string::String, std::string::String)],
  lib_names: &std::collections::BTreeMap<std::string::String, std::string::String>,
) -> std::result::Result<crate::hand_surface::HandSurface, crate::dom_gen_error::DomGenError> {
  let mut surface = crate::hand_surface::HandSurface::default();
  let mut edges: std::collections::BTreeMap<
    std::string::String,
    std::vec::Vec<std::string::String>,
  > = std::collections::BTreeMap::new();
  let mut variants: std::vec::Vec<(std::string::String, std::string::String)> =
    std::vec::Vec::new();
  let mut tables = crate::dom_interface_tables::DomInterfaceTables::default();
  for (file, text) in sources {
    let refused = |reason: std::string::String| crate::dom_gen_error::DomGenError::HandSource {
      file: file.clone(),
      reason,
    };
    let parsed =
      syn::parse_file(text).map_err(|error| refused(std::format!("does not parse: {error}")))?;
    for item in &parsed.items {
      let block = match item {
        syn::Item::Impl(block) => block,
        syn::Item::Enum(enumeration) if enumeration.ident == "DomInterface" => {
          variants.extend(
            enumeration
              .variants
              .iter()
              .filter(|variant| std::matches!(variant.fields, syn::Fields::Unit))
              .map(|variant| (variant.ident.to_string(), file.clone())),
          );
          continue;
        }
        _ => continue,
      };
      let std::option::Option::Some(subject) = crate::syn_hand_type::syn_hand_type(&block.self_ty)
      else {
        continue;
      };
      if for_every_value(block, &subject) {
        surface
          .every_value
          .extend(functions(block).map(|function| function.sig.ident.to_string()));
      }
      let lib = lib_names.get(&subject.name);
      match (trait_name(block), lib) {
        (std::option::Option::Some(implemented), std::option::Option::Some(lib))
          if implemented.name == "Ty" =>
        {
          let spelling = functions(block)
            .find(|function| function.sig.ident == "spelling")
            .ok_or_else(|| {
              refused(std::format!(
                "`impl Ty for {}` has no `spelling`",
                subject.name
              ))
            })?;
          surface.markers.push(crate::hand_marker::HandMarker {
            name: subject.name.clone(),
            lib: lib.clone(),
            spelling: crate::read_spelling::read_spelling(spelling),
            extends: std::vec::Vec::new(),
            file: file.clone(),
          });
        }
        (std::option::Option::Some(implemented), std::option::Option::Some(_))
          if implemented.name == "Extends" =>
        {
          let ancestor = implemented.arguments.into_iter().next().ok_or_else(|| {
            refused(std::format!(
              "`impl Extends for {}` names no ancestor",
              subject.name
            ))
          })?;
          edges
            .entry(subject.name.clone())
            .or_default()
            .push(ancestor.name);
        }
        (std::option::Option::Some(implemented), std::option::Option::Some(_))
          if implemented.name == "Ambient" =>
        {
          for item in &block.items {
            if let syn::ImplItem::Type(ty) = item
              && ty.ident == "Reach"
              && let std::option::Option::Some(reach) = reach_text(&ty.ty)
            {
              surface.reaches.insert(subject.name.clone(), reach);
            }
          }
        }
        (std::option::Option::Some(implemented), _) if implemented.name == "EventKey" => {
          let mut event = std::option::Option::None;
          let mut name = std::option::Option::None;
          for item in &block.items {
            match item {
              syn::ImplItem::Type(ty) if ty.ident == "Event" => {
                event = crate::syn_hand_type::syn_hand_type(&ty.ty)
              }
              syn::ImplItem::Const(constant) if constant.ident == "NAME" => {
                name = crate::syn_string_literal::syn_string_literal(&constant.expr)
              }
              _ => {}
            }
          }
          match (event, name) {
            (std::option::Option::Some(event), std::option::Option::Some(dom_name)) => surface
              .event_keys
              .push(crate::hand_event_key::HandEventKey {
                name: subject.name.clone(),
                dom_name,
                delivers: event.name,
                file: file.clone(),
              }),
            _ => {
              return std::result::Result::Err(refused(std::format!(
                "`impl EventKey for {}` has no `type Event` path or no `NAME` string",
                subject.name
              )));
            }
          }
        }
        (std::option::Option::None, _) if subject.name == "DomInterface" => {
          for function in functions(block) {
            crate::read_dom_interface_fn::read_dom_interface_fn(function, file, &mut tables)?;
          }
        }
        (std::option::Option::None, _) if subject.name == "Block" => {
          surface
            .block_methods
            .extend(functions(block).map(|function| function.sig.ident.to_string()));
          for target in functions(block)
            .filter(|function| function.sig.ident == "add_event_listener")
            .map(listener_target)
          {
            let target = target.ok_or_else(|| {
              refused(std::string::String::from(
                "`add_event_listener` has no `target: &Var<'s, Marker>`",
              ))
            })?;
            if surface.listener_target.replace(target).is_some() {
              return std::result::Result::Err(refused(std::string::String::from(
                "`add_event_listener` is defined twice",
              )));
            }
          }
        }
        (std::option::Option::None, _) => {
          let owner = crate::read_ex_owner::read_ex_owner(block);
          if let std::option::Option::Some((owner, receiver)) =
            owner.and_then(|owner| lib_names.get(&owner).map(|receiver| (owner, receiver)))
          {
            if let std::option::Option::Some(generic) = generic_owner(block) {
              if surface
                .generic_owners
                .get(&owner)
                .is_some_and(|known| known != &generic)
              {
                return std::result::Result::Err(refused(std::format!(
                  "`{owner}` is given other type arguments by another `impl Ex` block"
                )));
              }
              surface.generic_owners.insert(owner.clone(), generic);
            }
            for function in functions(block) {
              surface.members.push(crate::read_member_fn::read_member_fn(
                &owner, receiver, function, file,
              )?);
            }
          }
        }
        _ => {}
      }
    }
  }
  for marker in &mut surface.markers {
    marker.extends = edges.remove(&marker.name).unwrap_or_default();
  }
  if let std::option::Option::Some((marker, _)) = edges.into_iter().next() {
    return std::result::Result::Err(crate::dom_gen_error::DomGenError::HandSource {
      file: std::string::String::from("src/rust"),
      reason: std::format!("`{marker}` implements `Extends` but not `Ty`"),
    });
  }
  for (variant, file) in variants {
    let missing = |table: &str| crate::dom_gen_error::DomGenError::HandSource {
      file: file.clone(),
      reason: std::format!("`DomInterface::{variant}` has no `{table}` arm"),
    };
    let has_class = match &tables.has_class {
      std::option::Option::None => std::option::Option::None,
      std::option::Option::Some(table) => {
        std::option::Option::Some(*table.get(&variant).ok_or_else(|| missing("has_class"))?)
      }
    };
    let in_worker = match &tables.in_worker {
      std::option::Option::None => std::option::Option::None,
      std::option::Option::Some(table) => {
        std::option::Option::Some(*table.get(&variant).ok_or_else(|| missing("in_worker"))?)
      }
    };
    surface
      .dom_interfaces
      .push(crate::hand_dom_interface::HandDomInterface {
        text: tables
          .text
          .get(&variant)
          .cloned()
          .ok_or_else(|| missing("text"))?,
        is_node: *tables
          .is_node
          .get(&variant)
          .ok_or_else(|| missing("is_node"))?,
        has_class,
        in_worker,
        is_element: tables
          .is_element
          .as_ref()
          .map(|table| {
            table
              .get(&variant)
              .copied()
              .ok_or_else(|| missing("is_element"))
          })
          .transpose()?,
        variant,
      });
  }
  std::result::Result::Ok(surface)
}

/// The type arguments `block`'s self type `Ex<'s, Owner<..>>` gives its owner, and the block's type parameters, if the
/// owner is generic there. `read_ex_owner` has read `block` as an `Ex` block of one owner, so the one argument with type
/// arguments of its own is the owner applied; a block for the owner itself (`Ex<'s, Owner>`) or through `Extends`
/// (`Ex<'s, I>`, a type parameter) gives nothing.
fn generic_owner(block: &syn::ItemImpl) -> std::option::Option<crate::generic_owner::GenericOwner> {
  let crate::hand_type::HandType { arguments, .. } =
    crate::syn_hand_type::syn_hand_type(&block.self_ty)?;
  let [subject] = <[crate::hand_type::HandType; 1]>::try_from(arguments).ok()?;
  if subject.arguments.is_empty() {
    return std::option::Option::None;
  }
  std::option::Option::Some(crate::generic_owner::GenericOwner {
    arguments: subject.arguments,
    parameters: block
      .generics
      .type_params()
      .map(|parameter| parameter.ident.to_string())
      .collect(),
  })
}

/// The reach a `type Reach` names: the last segment of its path (`Everywhere`, `DomOnly`), or a type parameter's reach
/// written whole (`<T as Ambient>::Reach`).
fn reach_text(ty: &syn::Type) -> std::option::Option<std::string::String> {
  if let syn::Type::Path(path) = ty
    && let std::option::Option::Some(qself) = &path.qself
  {
    return std::option::Option::Some(std::format!(
      "<{} as {}>::{}",
      crate::syn_hand_type::syn_hand_type(&qself.ty)?.name,
      path
        .path
        .segments
        .iter()
        .nth(qself.position.checked_sub(1)?)?
        .ident,
      path.path.segments.last()?.ident
    ));
  }
  crate::syn_hand_type::syn_hand_type(ty).map(|reach| reach.name)
}

#[cfg(test)]
mod tests {
  fn lib_names() -> std::collections::BTreeMap<std::string::String, std::string::String> {
    [
      ("Element", "Element"),
      ("HtmlElement", "HTMLElement"),
      ("EventTarget", "EventTarget"),
      ("Event", "Event"),
    ]
    .into_iter()
    .map(|(rust, lib)| {
      (
        std::string::String::from(rust),
        std::string::String::from(lib),
      )
    })
    .collect()
  }

  fn read(
    files: &[(&str, &str)],
  ) -> std::result::Result<crate::hand_surface::HandSurface, std::string::String> {
    let sources: std::vec::Vec<(std::string::String, std::string::String)> = files
      .iter()
      .map(|(path, text)| {
        (
          std::string::String::from(*path),
          std::string::String::from(*text),
        )
      })
      .collect();
    super::read_hand_surface(&sources, &lib_names()).map_err(|error| error.to_string())
  }

  const ELEMENT: &str = "
    pub enum Element {}
    impl crate::rust::ty::Ty for Element { fn spelling() -> Result<Spelling, E> { Ok(Spelling::plain(TsType::Dom(DomInterface::Element))) } }
    impl crate::rust::seal::Seal for Element {}
    impl crate::rust::extends::Extends<crate::rust::event_target::EventTarget> for Element {}
    impl<'s, I: crate::rust::extends::Extends<Element>> crate::rust::ex::Ex<'s, I> {
      pub fn get_attribute(&self, name: &Ex<'s, TsString>) -> Result<Ex<'s, Nullable<TsString>>, E> { self.call_method(\"getAttribute\", v, r) }
    }
    impl<'s> crate::rust::ex::Ex<'s, TsMap<T>> { pub fn odd(&self) -> u8 { 1 } }
    impl<'s, T: Ty> crate::rust::ex::Ex<'s, T> { pub fn expr(&self) -> &Expr { &self.expr } }
    impl<'s, T: Ty> std::clone::Clone for crate::rust::ex::Ex<'s, T> { fn clone(&self) -> Self { todo() } }
    impl<'s, T: Ty> crate::rust::var::Var<'s, T> { pub fn name(&self) -> &JsIdent { &self.name } }
    impl<'s, T> crate::rust::var::Var<'s, T, U> { pub fn two(&self) {} }
    impl crate::rust::ty::Ty for TsString { fn spelling() -> Result<Spelling, E> { Ok(Spelling::plain(TsType::String)) } }
    impl<T: NonNull> Extends<T> for T {}
    #[cfg(test)]
    mod tests { impl crate::rust::event_key::EventKey for Unspelled { type Event = Event; const NAME: &'static str = \"x\"; } }
  ";
  const TARGET: &str = "
    pub enum EventTarget {}
    impl crate::rust::ty::Ty for EventTarget { fn spelling() -> Result<Spelling, E> { Ok(Spelling::plain(TsType::Dom(DomInterface::Lib(LibClass::EventTarget)))) } }
    impl crate::rust::ex::Ex<'s, EventTarget> { const N: u8 = 1; }
  ";
  const KEYS: &str = "
    pub struct Ended;
    impl crate::rust::event_key::EventKey for Ended { type Event = crate::rust::event::Event; const NAME: &'static str = \"ended\"; }
  ";
  const BLOCK: &str = "
    impl<'s, 'b, R> Block<'s, 'b, R> {
      pub fn other(&self) {}
      pub fn add_event_listener<E>(&mut self, target: &crate::rust::var::Var<'s, crate::rust::document::Document>, _key: E) {}
    }
  ";
  const TABLE: &str = "
    pub enum DomInterface { Element, Event }
    impl DomInterface {
      pub const ALL: [DomInterface; 2] = [DomInterface::Element, DomInterface::Event];
      pub const fn text(self) -> &'static str { match self { DomInterface::Element => \"Element\", DomInterface::Event => \"Event\" } }
      pub const fn is_node(self) -> bool { match self { DomInterface::Element => true, DomInterface::Event => false } }
    }
  ";

  #[test]
  fn each_kind_of_item_is_read_into_its_place() {
    // Test: two markers (one spelled by a table variant, one through `LibClass`) with the edge attached to its marker, one member of an
    // `Extends`-bounded impl, a key, the listener target, a two-variant table, and the methods of the impls for every
    // `Ex` and every `Var` (a trait impl's included) are read; a language marker, its impls, the reflexive blanket,
    // a consts-only impl, a `Seal` impl, an `Extends`-bounded impl's method as an every-value one, a two-argument
    // `Var` and a key inside `mod tests` are not.
    // Justification: this is the whole hand surface the check sees; an item in the wrong place, or a test fixture
    // read as a marker, would check a fact that does not exist or miss one that does.
    match read(&[
      ("src/rust/element.rs", ELEMENT),
      ("src/rust/event_target.rs", TARGET),
      ("src/rust/ended.rs", KEYS),
      ("src/rust/block.rs", BLOCK),
      ("d.rs", TABLE),
    ]) {
      std::result::Result::Ok(surface) => {
        let markers: std::vec::Vec<(
          &str,
          &str,
          &crate::hand_spelling::HandSpelling,
          std::vec::Vec<std::string::String>,
          &str,
        )> = surface
          .markers
          .iter()
          .map(|marker| {
            (
              marker.name.as_str(),
              marker.lib.as_str(),
              &marker.spelling,
              marker.extends.clone(),
              marker.file.as_str(),
            )
          })
          .collect();
        std::assert_eq!(
          markers,
          [
            (
              "Element",
              "Element",
              &crate::hand_spelling::HandSpelling::Dom(std::string::String::from("Element")),
              std::vec![std::string::String::from("EventTarget")],
              "src/rust/element.rs"
            ),
            (
              "EventTarget",
              "EventTarget",
              &crate::hand_spelling::HandSpelling::Lib(std::string::String::from("EventTarget")),
              std::vec::Vec::new(),
              "src/rust/event_target.rs"
            ),
          ]
        );
        let members: std::vec::Vec<(&str, &str, &str)> = surface
          .members
          .iter()
          .map(|member| {
            (
              member.owner.as_str(),
              member.receiver.as_str(),
              member.rust_name.as_str(),
            )
          })
          .collect();
        std::assert_eq!(members, [("Element", "Element", "get_attribute")]);
        std::assert_eq!(
          surface.every_value,
          ["clone", "expr", "name"]
            .map(std::string::String::from)
            .into_iter()
            .collect()
        );
        std::assert_eq!(
          surface.event_keys,
          [crate::hand_event_key::HandEventKey {
            name: std::string::String::from("Ended"),
            dom_name: std::string::String::from("ended"),
            delivers: std::string::String::from("Event"),
            file: std::string::String::from("src/rust/ended.rs"),
          }]
        );
        std::assert_eq!(
          surface.listener_target.as_deref(),
          std::option::Option::Some("Document")
        );
        std::assert_eq!(
          surface.dom_interfaces,
          [
            crate::hand_dom_interface::HandDomInterface {
              variant: std::string::String::from("Element"),
              text: std::string::String::from("Element"),
              is_node: true,
              has_class: std::option::Option::None,
              in_worker: std::option::Option::None,
              is_element: std::option::Option::None
            },
            crate::hand_dom_interface::HandDomInterface {
              variant: std::string::String::from("Event"),
              text: std::string::String::from("Event"),
              is_node: false,
              has_class: std::option::Option::None,
              in_worker: std::option::Option::None,
              is_element: std::option::Option::None
            },
          ]
        );
      }
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }

  #[test]
  fn has_class_is_read_for_every_variant_when_present() {
    // Test: a table with `has_class` gives each variant its answer.
    // Justification: plan §4 adds `has_class` in step (b); its answers are checked against the file's constructors.
    let table = TABLE.replace("pub const fn is_node", "pub const fn has_class(self) -> bool { match self { DomInterface::Element => true, DomInterface::Event => false } }\n      pub const fn is_node");
    match read(&[("d.rs", &table)]) {
      std::result::Result::Ok(surface) => {
        let answers: std::vec::Vec<std::option::Option<bool>> = surface
          .dom_interfaces
          .iter()
          .map(|interface| interface.has_class)
          .collect();
        std::assert_eq!(
          answers,
          [
            std::option::Option::Some(true),
            std::option::Option::Some(false)
          ]
        );
      }
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }

  #[test]
  fn a_shape_the_reader_cannot_read_is_refused_naming_its_file() {
    // Test: a file that does not parse, a `Ty` impl with no `spelling`, an `Extends` with no argument, a key with no
    // `NAME` or no `Event`, a listener with no `target` and a second listener, an `Extends` for a marker with no `Ty`,
    // a member the member reader refuses, and a table variant missing from `text`, `is_node` or `has_class` are each
    // refused with their file.
    // Justification: an item skipped instead of refused is a fact the check never sees, which it would then report
    // as agreeing by its absence.
    let without_is_node = TABLE.replace("DomInterface::Event => false } }", "} }");
    let without_text = TABLE.replace("DomInterface::Event => \"Event\" ", "");
    let without_class = TABLE.replace("pub const fn is_node", "pub const fn has_class(self) -> bool { match self { DomInterface::Element => true } }\n      pub const fn is_node");
    for (files, expected) in [
      (std::vec![("a.rs", "fn")], "a.rs: does not parse"),
      (
        std::vec![("a.rs", "impl Ty for Element { fn other() {} }")],
        "a.rs: `impl Ty for Element` has no `spelling`",
      ),
      (
        std::vec![("a.rs", "impl Extends for Element {}")],
        "a.rs: `impl Extends for Element` names no ancestor",
      ),
      (
        std::vec![("a.rs", "impl EventKey for Ended { type Event = Event; }")],
        "a.rs: `impl EventKey for Ended` has no `type Event` path or no `NAME` string",
      ),
      (
        std::vec![(
          "a.rs",
          "impl EventKey for Ended { type Event = (A, B); const NAME: &str = \"ended\"; }"
        )],
        "a.rs: `impl EventKey for Ended` has no `type Event` path or no `NAME` string",
      ),
      (
        std::vec![(
          "a.rs",
          "impl EventKey for Ended { type Event = Event; const NAME: &str = N; }"
        )],
        "a.rs: `impl EventKey for Ended` has no `type Event` path or no `NAME` string",
      ),
      (
        std::vec![(
          "a.rs",
          "impl Block { fn add_event_listener(&self, target: &Document) {} }"
        )],
        "a.rs: `add_event_listener` has no `target: &Var<'s, Marker>`",
      ),
      (
        std::vec![(
          "a.rs",
          "impl Block { fn add_event_listener(&self, other: &Var<'s, Document>) {} }"
        )],
        "a.rs: `add_event_listener` has no `target: &Var<'s, Marker>`",
      ),
      (
        std::vec![(
          "a.rs",
          "impl Block { fn add_event_listener(&self, target: Var<'s, Document>) {} }"
        )],
        "a.rs: `add_event_listener` has no `target: &Var<'s, Marker>`",
      ),
      (
        std::vec![("a.rs", BLOCK), ("b.rs", BLOCK)],
        "b.rs: `add_event_listener` is defined twice",
      ),
      (
        std::vec![("a.rs", "impl Extends<EventTarget> for Element {}")],
        "src/rust: `Element` implements `Extends` but not `Ty`",
      ),
      (
        std::vec![("a.rs", "impl<'s> Ex<'s, Element> { fn a(&self) {} }")],
        "a.rs: `Element::a` does not end in a member call, read or write",
      ),
      (
        std::vec![("d.rs", without_is_node.as_str())],
        "d.rs: `DomInterface::Event` has no `is_node` arm",
      ),
      (
        std::vec![("d.rs", without_text.as_str())],
        "d.rs: `DomInterface::Event` has no `text` arm",
      ),
      (
        std::vec![("d.rs", without_class.as_str())],
        "d.rs: `DomInterface::Event` has no `has_class` arm",
      ),
    ] {
      match read(&files) {
        std::result::Result::Err(error) => std::assert!(error.starts_with(expected), "{error}"),
        std::result::Result::Ok(surface) => std::panic!("{expected}: read {surface:?}"),
      }
    }
  }

  #[test]
  fn a_variant_holding_a_generated_table_is_not_a_hand_interface() {
    // Test: a table whose enum also has `Lib(LibClass)`, answered in `text` and `is_node` by `Lib(class) => …` arms,
    // reads as the two unit variants only.
    // Justification: the generated names are checked by the freshness test; read as hand interfaces they would each
    // need a literal arm, and the agreement check would refuse the real table.
    let table = TABLE
      .replace("{ Element, Event }", "{ Element, Event, Lib(LibClass) }")
      .replace(
        "DomInterface::Event => \"Event\" }",
        "DomInterface::Event => \"Event\", DomInterface::Lib(class) => class.text() }",
      )
      .replace(
        "DomInterface::Event => false }",
        "DomInterface::Event => false, DomInterface::Lib(class) => class.is_node() }",
      );
    std::assert!(table.contains("Lib(class) => class.text()"), "{table}");
    std::assert!(table.contains("Lib(class) => class.is_node()"), "{table}");
    match read(&[("d.rs", &table)]) {
      std::result::Result::Ok(surface) => std::assert_eq!(
        surface
          .dom_interfaces
          .iter()
          .map(|interface| interface.variant.as_str())
          .collect::<std::vec::Vec<_>>(),
        ["Element", "Event"]
      ),
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }

  #[test]
  fn the_names_of_every_block_method_are_read() {
    // Test: the `Block` impl's two methods, `add_event_listener` and `other`, are read as the block methods.
    // Justification: a generated global of a hand method's name would be a second method of that name on `Block`,
    // which does not compile, so a name missed here is a build failure and a name misread lets one through.
    match read(&[("src/rust/block.rs", BLOCK)]) {
      std::result::Result::Ok(surface) => std::assert_eq!(
        surface.block_methods,
        ["add_event_listener", "other"]
          .map(std::string::String::from)
          .into_iter()
          .collect()
      ),
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }

  #[test]
  fn in_worker_is_read_for_every_variant_when_present_and_a_missing_arm_is_refused() {
    // Test: a table with `in_worker` gives each variant its answer, and one that leaves `Event` out is refused
    // naming the variant and the fn.
    // Justification: the owner's ruling "Admit in_worker names": the audit admits a hand interface in a worker by this
    // answer, so every variant's answer must reach the check against lib.webworker.d.ts.
    let table = TABLE.replace("pub const fn is_node", "pub const fn in_worker(self) -> bool { match self { DomInterface::Element => false, DomInterface::Event => true } }\n      pub const fn is_node");
    match read(&[("d.rs", &table)]) {
      std::result::Result::Ok(surface) => std::assert_eq!(
        surface
          .dom_interfaces
          .iter()
          .map(|interface| interface.in_worker)
          .collect::<std::vec::Vec<_>>(),
        [
          std::option::Option::Some(false),
          std::option::Option::Some(true)
        ]
      ),
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
    let without = TABLE.replace("pub const fn is_node", "pub const fn in_worker(self) -> bool { match self { DomInterface::Element => false } }\n      pub const fn is_node");
    std::assert_eq!(
      read(&[("d.rs", &without)]).map(|_| ()),
      std::result::Result::Err(std::string::String::from(
        "d.rs: `DomInterface::Event` has no `in_worker` arm"
      ))
    );
  }

  #[test]
  fn array_methods_do_not_shadow_dom_members() -> std::result::Result<(), std::string::String> {
    // Test: an array-only for_each leaves the DOM member name available.
    // Justification: DOMTokenList has its own forEach, and only a method on every receiver can shadow it everywhere.
    let surface = read(&[(
      "array_of.rs",
      "impl<'s, A: crate::rust::array_of::ArrayOf> Ex<'s, A> { pub fn for_each(&self) {} }",
    )])?;
    std::assert!(!surface.every_value.contains("for_each"));
    std::result::Result::Ok(())
  }

  #[test]
  fn element_facts_are_read_by_variant_and_a_missing_arm_is_refused() {
    // Test: two different hand answers survive reading, and a missing arm identifies the variant.
    // Justification: the model's class bound must agree with lib.dom for every hand class.
    let table = |arms: &str| {
      TABLE.replace("pub const fn is_node",&std::format!("pub const fn is_element(self) -> bool {{ match self {{ {arms} }} }}\n      pub const fn is_node"))
    };
    let source = table("DomInterface::Element => true, DomInterface::Event => false");
    let hand = read(&[("d.rs", &source)]).unwrap();
    assert_eq!(
      hand
        .dom_interfaces
        .iter()
        .map(|i| i.is_element)
        .collect::<std::vec::Vec<_>>(),
      [Some(true), Some(false)]
    );
    let source = table("DomInterface::Element => true");
    assert_eq!(
      read(&[("d.rs", &source)]).unwrap_err(),
      "d.rs: `DomInterface::Event` has no `is_element` arm"
    );
  }

  #[test]
  fn a_markers_reach_is_the_last_segment_of_its_ambient_reach() {
    // Test: `Element`'s `impl Ambient` with `type Reach = crate::rust::dom_only::DomOnly` reads as `DomOnly`, and
    // `Event`'s with `Everywhere` as `Everywhere`; an `Ambient` impl for a type that names no lib type is not read.
    // Justification: the reach fact holds each hand marker's reach to lib.webworker.d.ts; a reach read from the wrong
    // item, or none, would let a page-only marker into a worker unchecked.
    let surface = read(&[(
      "r.rs",
      "impl crate::rust::ambient::Ambient for Element { type Reach = crate::rust::dom_only::DomOnly; }\nimpl crate::rust::ambient::Ambient for Event { type Reach = crate::rust::everywhere::Everywhere; }\nimpl crate::rust::ambient::Ambient for TsString { type Reach = crate::rust::everywhere::Everywhere; }\n",
    )]);
    std::assert_eq!(
      surface.map(|surface| surface.reaches),
      std::result::Result::Ok(std::collections::BTreeMap::from([
        (
          std::string::String::from("Element"),
          std::string::String::from("DomOnly")
        ),
        (
          std::string::String::from("Event"),
          std::string::String::from("Everywhere")
        ),
      ]))
    );
  }
  #[test]
  fn a_generic_owner_and_a_type_parameters_reach_are_read() {
    // Test: two blocks giving `Element` the argument `T` (`impl<'s, T: Ty> Ex<'s, Element<T>>`) record it once, with the
    // parameter `T`; a block for `Event` itself records nothing; a third block giving `Element` the argument `U` is
    // refused, naming the owner; and `Element`'s reach of `<T as crate::rust::ambient::Ambient>::Reach` reads whole as
    // `<T as Ambient>::Reach`.
    // Justification: the member check reads a generic owner's members on the type these arguments make; two blocks
    // giving one owner different arguments would leave it reading one block's members on the other's type.
    let has = "pub fn has(&self, value: &crate::rust::ex::Ex<'s, T>) -> Result<Ex<'s, TsBoolean>, E> { self.call_method(\"has\", v, r) }";
    let block = |parameter: &str| {
      std::format!(
        "impl<'s, {parameter}: Ty> crate::rust::ex::Ex<'s, Element<{parameter}>> {{ {} }}\n",
        has.replace("'s, T>", &std::format!("'s, {parameter}>"))
      )
    };
    let reach = "impl<T: crate::rust::ambient::Ambient> crate::rust::ambient::Ambient for Element<T> { type Reach = <T as crate::rust::ambient::Ambient>::Reach; }\n";
    let event = "impl<'s> crate::rust::ex::Ex<'s, Event> { pub fn kind(&self) -> Result<Ex<'s, TsString>, E> { self.read_member(\"type\") } }\n";
    let read_two = read(&[(
      "g.rs",
      &std::format!("{}{}{event}{reach}", block("T"), block("T")),
    )]);
    std::assert_eq!(
      read_two
        .as_ref()
        .map(|surface| (&surface.generic_owners, &surface.reaches)),
      std::result::Result::Ok((
        &std::collections::BTreeMap::from([(
          std::string::String::from("Element"),
          crate::generic_owner::GenericOwner {
            arguments: std::vec![crate::hand_type::HandType {
              name: std::string::String::from("T"),
              arguments: std::vec::Vec::new(),
            }],
            parameters: std::vec![std::string::String::from("T")],
          }
        )]),
        &std::collections::BTreeMap::from([(
          std::string::String::from("Element"),
          std::string::String::from("<T as Ambient>::Reach")
        )])
      ))
    );
    std::assert_eq!(
      read(&[("g.rs", &std::format!("{}{}", block("T"), block("U")))])
        .map(|surface| surface.generic_owners),
      std::result::Result::Err(std::string::String::from(
        "g.rs: `Element` is given other type arguments by another `impl Ex` block"
      ))
    );
  }
}
