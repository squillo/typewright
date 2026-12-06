//! `GlobalMember`: one global of lib.dom.d.ts a script reaches as a `Block` method, as a read or a call.
//!
//! Each renders its own method: a read is `self.global_read("name")` and a call `self.global_call("name", args,
//! refs)`, the two hand helpers that declare the global's name in the script's root frame on its first use. A call's
//! arguments are generic over `Assignable` to their types, as a member call's are. A global that is not everywhere
//! asks `At: Has<Dom>` (TW-10 E3: a builder that yields a DOM value without `document` asks it itself); one that is
//! everywhere, a DOM-free member of `WindowOrWorkerGlobalScope`, asks nothing (the owner's ruling "DOM unless shared").
//!
//! Revision History
//! - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) gated globals): NEW.
//! - 2026-11-26T14:27:47Z @AI(typewright-v1 TW-7 arrays, on the owner's rulings "Make it NonNull", "New `TsReadonlyArray<T>`" and "Exact element only"): `before_arrays`, appended LAST: whether a mechanism before arrays generated the global (its method names no array marker and no dictionary only arrays made buildable); its test, appended LAST.
//! - 2026-11-27T23:05:48Z @AI(typewright-v1, the arrays ruling name in rustdoc): docs only: `TsReadonlyArray<T>` is in backticks wherever a doc comment names it, as in the ruling name "New `TsReadonlyArray<T>`", since rustdoc reads a bare `<T>` as an unclosed HTML tag and step 5 of verify.sh denies that warning; no other word changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A read or a call of one global, with the 1-based line that declares it and whether every place has it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GlobalMember {
  /// `name`, typed `ty`.
  Read {
    /// The method's name.
    rust: std::string::String,
    /// The global's name in the file.
    dom: std::string::String,
    /// Its type.
    ty: crate::mapped_type::MappedType,
    /// Where it is declared.
    line: u32,
    /// Whether every place has it, so it asks no `Has<Dom>`.
    everywhere: bool,
  },
  /// `name(args)`.
  Call {
    /// The method's name.
    rust: std::string::String,
    /// The global's name in the file.
    dom: std::string::String,
    /// Each parameter's Rust name and type.
    parameters: std::vec::Vec<(std::string::String, crate::mapped_type::MappedType)>,
    /// The type it returns (`TsVoid` for `void`).
    returns: crate::mapped_type::MappedType,
    /// Where it is declared.
    line: u32,
    /// Whether every place has it, so it asks no `Has<Dom>`.
    everywhere: bool,
  },
}

impl GlobalMember {
  /// The Rust method's name.
  pub fn rust(&self) -> &str {
    match self {
      GlobalMember::Read { rust, .. } | GlobalMember::Call { rust, .. } => rust,
    }
  }

  /// The global's name in the file.
  pub fn dom(&self) -> &str {
    match self {
      GlobalMember::Read { dom, .. } | GlobalMember::Call { dom, .. } => dom,
    }
  }

  /// The areas every type it names needs.
  pub fn areas(&self) -> std::collections::BTreeSet<std::string::String> {
    match self {
      GlobalMember::Read { ty, .. } => ty.areas.clone(),
      GlobalMember::Call {
        parameters,
        returns,
        ..
      } => parameters
        .iter()
        .flat_map(|(_, ty)| ty.areas.iter())
        .chain(returns.areas.iter())
        .cloned()
        .collect(),
    }
  }

  /// Its method on `Block`, gated on `areas`: its doc line, naming what it prints, where the file declares it and
  /// where it runs; its signature, with the `Has<Dom>` bound unless it is everywhere; and its body.
  pub fn render(
    &self,
    areas: &std::collections::BTreeSet<std::string::String>,
  ) -> std::string::String {
    let ex =
      |ty: &crate::mapped_type::MappedType| std::format!("crate::rust::ex::Ex<'s, {}>", ty.rust);
    let cfg = crate::render_cfg::render_cfg(areas);
    match self {
      GlobalMember::Read {
        rust,
        dom,
        ty,
        line,
        everywhere,
      } => {
        let (place, bound) = place_and_bound(*everywhere);
        std::format!(
          "/// `{dom}`, the global (lib.dom.d.ts line {line}), {place}.\n{cfg}pub fn {rust}(&mut self) -> std::result::Result<{}, crate::error::build_error::BuildError>{bound} {{\nself.global_read(\"{dom}\")\n}}\n",
          ex(ty)
        )
      }
      GlobalMember::Call {
        rust,
        dom,
        parameters,
        returns,
        line,
        everywhere,
      } => {
        let (place, bound) = place_and_bound(*everywhere);
        let names: std::vec::Vec<&str> = parameters.iter().map(|(name, _)| name.as_str()).collect();
        let bounds: std::vec::Vec<std::string::String> = parameters
          .iter()
          .enumerate()
          .map(|(index, (_, ty))| {
            std::format!("A{index}: crate::rust::assignable::Assignable<{}>", ty.rust)
          })
          .collect();
        let generics = match bounds.as_slice() {
          [] => std::string::String::new(),
          _ => std::format!("<{}>", bounds.join(", ")),
        };
        let arguments: std::vec::Vec<std::string::String> = parameters
          .iter()
          .enumerate()
          .map(|(index, (name, _))| std::format!(", {name}: &crate::rust::ex::Ex<'s, A{index}>"))
          .collect();
        let expressions: std::vec::Vec<std::string::String> = names
          .iter()
          .map(|name| std::format!("{name}.expr().clone()"))
          .collect();
        let refs: std::vec::Vec<std::string::String> = names
          .iter()
          .map(|name| std::format!("{name}.refs()"))
          .collect();
        let (expressions, refs) = match refs.as_slice() {
          [] => (
            std::string::String::from("std::vec::Vec::new()"),
            std::string::String::from("&[]"),
          ),
          [one] => (
            std::format!("std::vec![{}]", expressions.join(", ")),
            one.clone(),
          ),
          _ => (
            std::format!("std::vec![{}]", expressions.join(", ")),
            std::format!("&[{}].concat()", refs.join(", ")),
          ),
        };
        std::format!(
          "/// `{dom}({})`, the global (lib.dom.d.ts line {line}), {place}.\n{cfg}pub fn {rust}{generics}(&mut self{}) -> std::result::Result<{}, crate::error::build_error::BuildError>{bound} {{\nself.global_call(\"{dom}\", {expressions}, {refs})\n}}\n",
          names.join(", "),
          arguments.concat(),
          ex(returns)
        )
      }
    }
  }

  /// Whether a mechanism before arrays already generated it: its method names no array marker (`names_array`) and
  /// none of the paths `born` of the dictionaries only arrays made buildable, as `GeneratedMember::before_arrays`
  /// asks of a member.
  pub fn before_arrays(&self, born: &[std::string::String]) -> bool {
    let method = self.render(&std::collections::BTreeSet::new());
    !crate::names_array::names_array(&method)
      && !born.iter().any(|path| method.contains(path.as_str()))
  }
}

/// The doc's words for where a global runs, and the bound its method asks there.
fn place_and_bound(everywhere: bool) -> (&'static str, &'static str) {
  if everywhere {
    ("in every place", "")
  } else {
    (
      "in a place that has the DOM",
      " where At: crate::rust::has::Has<crate::rust::dom::Dom>",
    )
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
  fn a_read_asks_the_dom_unless_it_is_everywhere() {
    // Test: the read `innerWidth`, not everywhere and gated on `dom-css`, renders a `&mut self` method of `TsNumber`
    // whose doc says where it runs and whose `where` asks `Has<Dom>`; the read `origin`, everywhere and ungated,
    // renders the same shape with no `cfg` line and no bound; their names, DOM names and areas are the fields'.
    // Justification: the bound is the whole guard that keeps a page's global out of a worker (a compile error, not a
    // `ReferenceError`), and a global every place has must not be refused where it runs.
    let wide = super::GlobalMember::Read {
      rust: std::string::String::from("inner_width"),
      dom: std::string::String::from("innerWidth"),
      ty: ty("crate::rust::ts_number::TsNumber", &["css"]),
      line: 9,
      everywhere: false,
    };
    std::assert_eq!(
      (wide.rust(), wide.dom(), wide.areas()),
      (
        "inner_width",
        "innerWidth",
        std::iter::once(std::string::String::from("css")).collect()
      )
    );
    std::assert_eq!(
      wide.render(&wide.areas()),
      "/// `innerWidth`, the global (lib.dom.d.ts line 9), in a place that has the DOM.\n#[cfg(feature = \"dom-css\")]\npub fn inner_width(&mut self) -> std::result::Result<crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>, crate::error::build_error::BuildError> where At: crate::rust::has::Has<crate::rust::dom::Dom> {\nself.global_read(\"innerWidth\")\n}\n"
    );
    let origin = super::GlobalMember::Read {
      rust: std::string::String::from("origin"),
      dom: std::string::String::from("origin"),
      ty: ty("crate::rust::ts_string::TsString", &[]),
      line: 11,
      everywhere: true,
    };
    std::assert_eq!(
      origin.render(&std::collections::BTreeSet::new()),
      "/// `origin`, the global (lib.dom.d.ts line 11), in every place.\npub fn origin(&mut self) -> std::result::Result<crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>, crate::error::build_error::BuildError> {\nself.global_read(\"origin\")\n}\n"
    );
  }

  #[test]
  fn a_call_takes_assignable_arguments_in_order_and_passes_their_reads() {
    // Test: `moveTo(x, y)`, not everywhere, renders a method generic over `Assignable` to each parameter's type, in
    // order, whose body passes both arguments and both reads; `atob(data)`, everywhere, passes its one argument and
    // its reads alone; `print()` passes none; the call's areas are its parameters' and its return's.
    // Justification: an argument out of order prints a different call, a read not passed lets an arrow that reads a
    // closed declaration escape into the call, and a global function is checked as a member call is.
    let number = || ty("crate::rust::ts_number::TsNumber", &[]);
    let void = || ty("crate::rust::ts_void::TsVoid", &[]);
    let move_to = super::GlobalMember::Call {
      rust: std::string::String::from("move_to"),
      dom: std::string::String::from("moveTo"),
      parameters: std::vec![
        (std::string::String::from("x"), number()),
        (std::string::String::from("y"), ty("Y", &["html"])),
      ],
      returns: ty("R", &["svg"]),
      line: 20,
      everywhere: false,
    };
    std::assert_eq!(
      move_to.areas(),
      ["html", "svg"]
        .map(std::string::String::from)
        .into_iter()
        .collect()
    );
    std::assert_eq!(
      move_to.render(&std::collections::BTreeSet::new()),
      "/// `moveTo(x, y)`, the global (lib.dom.d.ts line 20), in a place that has the DOM.\npub fn move_to<A0: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>, A1: crate::rust::assignable::Assignable<Y>>(&mut self, x: &crate::rust::ex::Ex<'s, A0>, y: &crate::rust::ex::Ex<'s, A1>) -> std::result::Result<crate::rust::ex::Ex<'s, R>, crate::error::build_error::BuildError> where At: crate::rust::has::Has<crate::rust::dom::Dom> {\nself.global_call(\"moveTo\", std::vec![x.expr().clone(), y.expr().clone()], &[x.refs(), y.refs()].concat())\n}\n"
    );
    let atob = super::GlobalMember::Call {
      rust: std::string::String::from("atob"),
      dom: std::string::String::from("atob"),
      parameters: std::vec![(
        std::string::String::from("data"),
        ty("crate::rust::ts_string::TsString", &[])
      )],
      returns: ty("crate::rust::ts_string::TsString", &[]),
      line: 21,
      everywhere: true,
    };
    std::assert_eq!(
      atob.render(&std::collections::BTreeSet::new()),
      "/// `atob(data)`, the global (lib.dom.d.ts line 21), in every place.\npub fn atob<A0: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>>(&mut self, data: &crate::rust::ex::Ex<'s, A0>) -> std::result::Result<crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>, crate::error::build_error::BuildError> {\nself.global_call(\"atob\", std::vec![data.expr().clone()], data.refs())\n}\n"
    );
    let print = super::GlobalMember::Call {
      rust: std::string::String::from("print"),
      dom: std::string::String::from("print"),
      parameters: std::vec::Vec::new(),
      returns: void(),
      line: 22,
      everywhere: false,
    };
    std::assert_eq!(
      print.render(&std::collections::BTreeSet::new()),
      "/// `print()`, the global (lib.dom.d.ts line 22), in a place that has the DOM.\npub fn print(&mut self) -> std::result::Result<crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>, crate::error::build_error::BuildError> where At: crate::rust::has::Has<crate::rust::dom::Dom> {\nself.global_call(\"print\", std::vec::Vec::new(), &[])\n}\n"
    );
  }

  #[test]
  fn a_global_that_names_an_array_or_a_born_dictionary_is_not_before_arrays() {
    // Test: of the paths born of arrays `[Born]`, a read of `TsReadonlyArray<S>` and a call taking `Born` are not
    // `before_arrays`; a read of `S` and a call taking `S` and returning `Promise<S>` are.
    // Justification: the global line of a file is derived from its globals before arrays, so a global the arrays
    // mechanism made mappable must not count for it, and one an earlier mechanism generated must.
    let s = std::string::String::from;
    let born = [s("crate::rust::dom::core::born::Born")];
    let read = |rust: &str| super::GlobalMember::Read {
      rust: s("r"),
      dom: s("r"),
      ty: ty(rust, &[]),
      line: 1,
      everywhere: false,
    };
    let call = |parameter: &str, returns: &str| super::GlobalMember::Call {
      rust: s("c"),
      dom: s("c"),
      parameters: std::vec![(s("a"), ty(parameter, &[]))],
      returns: ty(returns, &[]),
      line: 1,
      everywhere: true,
    };
    std::assert_eq!(
      [
        read("crate::rust::ts_readonly_array::TsReadonlyArray<S>"),
        call("crate::rust::dom::core::born::Born", "S"),
        read("S"),
        call("S", "crate::rust::promise::Promise<S>"),
      ]
      .iter()
      .map(|member| member.before_arrays(&born))
      .collect::<std::vec::Vec<_>>(),
      std::vec![false, false, true, true]
    );
  }
}
