//! `Spelling`: a type's annotation as the script that writes it spells it: its TypeScript type, with every declaration
//! of the script's own that the type names (a decoded record's interface), which the annotating door registers.
//!
//! Every marker is spelled (the owner's ruling "Spell all (Recommended)"): `Ty::spelling` is the one item every
//! marker must give (the owner's ruling "Make it total (Recommended)"), so no door refuses a type for having no
//! spelling. A type that names nothing the script declares is spelled by its type alone (`plain`); a decoded record
//! (`Data<R>`, behind `serde-trace`), and every type that holds one, is spelled by the record's interface's name
//! together with the declarations it names (`local`), and a composite joins its parts' spellings and their
//! declarations (`map`, `try_map`, `function`).
//!
//! Revision History
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): NEW. `Ty::spelling`'s value, which replaces `local_spelling`'s pair and exists in every build, with its tests: a plain spelling and a function's parameter names, and (with `serde-trace`) that every type holding a decoded record is `LOCAL` and spelled with its declaration.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `plain_type` removed, with the invariant it stated: every marker gives its spelling, so no `ts_type` is read for one; the doc says so; a test, appended last: a DOM collection is spelled as the model's checked collection of its element, under its own head.

/// A type's annotation, with the script-local declarations it names.
#[derive(Debug, Clone, PartialEq)]
pub struct Spelling {
  ty: crate::domain::ts_module::types::TsType,
  #[cfg(feature = "serde-trace")]
  needs: std::vec::Vec<crate::rust::serde_trace::local_data::LocalData>,
}

impl Spelling {
  /// `ty`, which names nothing the script declares.
  pub(crate) fn plain(ty: crate::domain::ts_module::types::TsType) -> Spelling {
    Spelling {
      ty,
      #[cfg(feature = "serde-trace")]
      needs: std::vec::Vec::new(),
    }
  }

  /// `ty`, which names the script-local declarations `needs` (a decoded record's interface, with every declaration
  /// it reaches).
  #[cfg(feature = "serde-trace")]
  pub(crate) fn local(
    ty: crate::domain::ts_module::types::TsType,
    needs: std::vec::Vec<crate::rust::serde_trace::local_data::LocalData>,
  ) -> Spelling {
    Spelling { ty, needs }
  }

  /// The type `wrap` makes of this one (`T[]` of `T`), naming the same declarations.
  pub(crate) fn map(
    self,
    wrap: impl FnOnce(
      crate::domain::ts_module::types::TsType,
    ) -> crate::domain::ts_module::types::TsType,
  ) -> Spelling {
    Spelling {
      ty: wrap(self.ty),
      #[cfg(feature = "serde-trace")]
      needs: self.needs,
    }
  }

  /// The type `wrap` makes of this one, or its refusal (`Map<string, T>` of `T`, whose name is checked).
  ///
  /// # Errors
  ///
  /// Whatever `wrap` refuses.
  pub(crate) fn try_map(
    self,
    wrap: impl FnOnce(
      crate::domain::ts_module::types::TsType,
    ) -> std::result::Result<
      crate::domain::ts_module::types::TsType,
      crate::error::build_error::BuildError,
    >,
  ) -> std::result::Result<Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(Spelling {
      ty: wrap(self.ty)?,
      #[cfg(feature = "serde-trace")]
      needs: self.needs,
    })
  }

  /// `(a: A, b: B, …) => R`: the function type of `params` (at most five, each named by its place, `a` to `e`, as an
  /// export's signature names them) returning `returns`, naming every declaration any part names.
  pub(crate) fn function(params: std::vec::Vec<Spelling>, returns: Spelling) -> Spelling {
    let mut named = std::vec::Vec::with_capacity(params.len());
    #[cfg(feature = "serde-trace")]
    let mut needs = returns.needs;
    for (name, param) in ["a", "b", "c", "d", "e"].into_iter().zip(params) {
      named.push((
        crate::domain::js_literal::js_ident::JsIdent::fixed(name),
        param.ty,
      ));
      #[cfg(feature = "serde-trace")]
      needs.extend(param.needs);
    }
    Spelling {
      ty: crate::domain::ts_module::types::TsType::function(named, returns.ty),
      #[cfg(feature = "serde-trace")]
      needs,
    }
  }

  /// The annotation.
  pub(crate) fn ty(&self) -> &crate::domain::ts_module::types::TsType {
    &self.ty
  }

  /// The script-local declarations the annotation names, each a root and every declaration it reaches.
  #[cfg(feature = "serde-trace")]
  pub(crate) fn needs(&self) -> &[crate::rust::serde_trace::local_data::LocalData] {
    &self.needs
  }

  /// The annotation, once the door has registered what it names.
  pub(crate) fn into_type(self) -> crate::domain::ts_module::types::TsType {
    self.ty
  }

  /// The annotation, when it names nothing the script declares (`Ty::ts_type`, made from every marker's `spelling`);
  /// `None` when it names a script-local declaration.
  pub(crate) fn into_plain(self) -> std::option::Option<crate::domain::ts_module::types::TsType> {
    #[cfg(feature = "serde-trace")]
    if !self.needs.is_empty() {
      return std::option::Option::None;
    }
    std::option::Option::Some(self.ty)
  }
}

#[cfg(test)]
mod tests {
  type Number = crate::rust::ts_number::TsNumber;
  type Void = crate::rust::ts_void::TsVoid;

  #[test]
  fn a_plain_spelling_is_its_type_and_a_function_names_its_parameters_by_place() {
    // Test: `plain(number)` is `number` with nothing to register, and `into_plain` gives it back; a function of two
    // plain parameters is `(a: number, b: string) => void`.
    // Justification: every marker's `ts_type` is made from `into_plain`, so a plain spelling that lost its type would
    // leave every type unannotated; a parameter named by anything but its place would differ from the name an
    // export's signature gives it.
    let number = super::Spelling::plain(crate::domain::ts_module::types::TsType::Number);
    std::assert_eq!(
      number.ty(),
      &crate::domain::ts_module::types::TsType::Number
    );
    std::assert_eq!(
      number.clone().into_plain(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::Number)
    );
    std::assert_eq!(
      super::Spelling::function(
        std::vec![
          number,
          super::Spelling::plain(crate::domain::ts_module::types::TsType::String)
        ],
        super::Spelling::plain(crate::domain::ts_module::types::TsType::Void),
      )
      .into_type(),
      crate::domain::ts_module::types::TsType::function(
        std::vec![
          (
            crate::domain::js_literal::js_ident::JsIdent::fixed("a"),
            crate::domain::ts_module::types::TsType::Number
          ),
          (
            crate::domain::js_literal::js_ident::JsIdent::fixed("b"),
            crate::domain::ts_module::types::TsType::String
          ),
        ],
        crate::domain::ts_module::types::TsType::Void,
      )
    );
  }

  #[cfg(feature = "serde-trace")]
  crate::data_record! {
    #[derive(serde::Deserialize, serde::Serialize)]
    pub struct Sheet {
      pub title: String,
    }
  }

  #[cfg(feature = "serde-trace")]
  crate::state_record! {
    pub struct Desk {
      pub sheet: crate::rust::nullable::Nullable<crate::rust::serde_trace::data::Data<Sheet>>,
    }
  }

  #[cfg(feature = "serde-trace")]
  crate::state_record! {
    pub struct Count {
      pub count: crate::rust::ts_number::TsNumber,
    }
  }

  #[cfg(feature = "serde-trace")]
  #[test]
  fn a_decoded_record_is_local_and_so_is_every_type_that_holds_one()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `Data<Sheet>` and each composite, function and state record that holds one is `LOCAL`, has no plain
    // `ts_type`, and is spelled by `Sheet` with `Sheet`'s declaration to register; a number, a function of numbers and
    // a record of numbers are not `LOCAL`.
    // Justification: `module_export!` refuses a signature by `LOCAL`, so a holder that lost it would let a declaration
    // file name an interface it never declares; a composite whose spelling dropped the declaration would print a name
    // the script never declares.
    type Sheets = crate::rust::serde_trace::data::Data<Sheet>;
    fn local<T: crate::rust::ty::Ty>() -> bool {
      T::LOCAL
    }
    let holders = [
      local::<Sheets>(),
      local::<crate::rust::fn0::Fn0<Sheets>>(),
      local::<crate::rust::fn1::Fn1<Sheets, Void>>(),
      local::<crate::rust::fn2::Fn2<Number, Sheets, Void>>(),
      local::<crate::rust::fn3::Fn3<Number, Number, Sheets, Void>>(),
      local::<crate::rust::fn4::Fn4<Number, Number, Number, Sheets, Void>>(),
      local::<crate::rust::fn5::Fn5<Number, Number, Number, Number, Sheets, Void>>(),
      local::<crate::rust::ts_array::TsArray<Sheets>>(),
      local::<crate::rust::ts_readonly_array::TsReadonlyArray<Sheets>>(),
      local::<crate::rust::nullable::Nullable<Sheets>>(),
      local::<crate::rust::or_undefined::OrUndefined<Sheets>>(),
      local::<crate::rust::promise::Promise<Sheets>>(),
      local::<crate::rust::ts_record::TsRecord<Sheets>>(),
      local::<crate::rust::ts_map::TsMap<Sheets>>(),
      local::<crate::rust::ts_set::TsSet<Sheets>>(),
      local::<crate::rust::value_or_array::ValueOrArray<Sheets>>(),
      local::<crate::rust::made::Made<Sheets>>(),
      local::<crate::rust::state::State<Desk>>(),
    ];
    std::assert_eq!(holders, [true; 18]);
    std::assert_eq!(
      [
        local::<Number>(),
        local::<crate::rust::fn1::Fn1<Number, Void>>(),
        local::<crate::rust::state::State<Count>>(),
      ],
      [false; 3]
    );
    let sheet = crate::domain::ts_module::types::TsType::Named(
      crate::rust::serde_trace::data::Data::<Sheet>::type_name()?,
    );
    let declared = |spelling: &super::Spelling| {
      spelling
        .needs()
        .iter()
        .map(|(root, _)| root.clone())
        .collect::<std::vec::Vec<_>>()
    };
    let name = crate::rust::serde_trace::data::Data::<Sheet>::type_name()?;
    for (spelling, ty, plain) in [
      (
        <crate::rust::ts_array::TsArray<Sheets> as crate::rust::ty::Ty>::spelling()?,
        crate::domain::ts_module::types::TsType::array(sheet.clone()),
        <crate::rust::ts_array::TsArray<Sheets> as crate::rust::ty::Ty>::ts_type(),
      ),
      (
        <crate::rust::ts_readonly_array::TsReadonlyArray<Sheets> as crate::rust::ty::Ty>::spelling(
        )?,
        crate::domain::ts_module::types::TsType::readonly_array(sheet.clone()),
        <crate::rust::ts_readonly_array::TsReadonlyArray<Sheets> as crate::rust::ty::Ty>::ts_type(),
      ),
      (
        <crate::rust::nullable::Nullable<Sheets> as crate::rust::ty::Ty>::spelling()?,
        sheet.clone().or_null(),
        <crate::rust::nullable::Nullable<Sheets> as crate::rust::ty::Ty>::ts_type(),
      ),
      (
        <crate::rust::or_undefined::OrUndefined<Sheets> as crate::rust::ty::Ty>::spelling()?,
        crate::domain::ts_module::types::TsType::union(
          sheet.clone(),
          crate::domain::ts_module::types::TsType::Undefined,
        ),
        <crate::rust::or_undefined::OrUndefined<Sheets> as crate::rust::ty::Ty>::ts_type(),
      ),
      (
        <crate::rust::promise::Promise<Sheets> as crate::rust::ty::Ty>::spelling()?,
        crate::domain::ts_module::types::TsType::promise(sheet.clone()),
        <crate::rust::promise::Promise<Sheets> as crate::rust::ty::Ty>::ts_type(),
      ),
      (
        <crate::rust::ts_record::TsRecord<Sheets> as crate::rust::ty::Ty>::spelling()?,
        crate::domain::ts_module::types::TsType::record(sheet.clone()),
        <crate::rust::ts_record::TsRecord<Sheets> as crate::rust::ty::Ty>::ts_type(),
      ),
      (
        <crate::rust::value_or_array::ValueOrArray<Sheets> as crate::rust::ty::Ty>::spelling()?,
        crate::domain::ts_module::types::TsType::union(
          sheet.clone(),
          crate::domain::ts_module::types::TsType::array(sheet.clone()),
        ),
        <crate::rust::value_or_array::ValueOrArray<Sheets> as crate::rust::ty::Ty>::ts_type(),
      ),
      (
        <crate::rust::made::Made<Sheets> as crate::rust::ty::Ty>::spelling()?,
        sheet.clone(),
        <crate::rust::made::Made<Sheets> as crate::rust::ty::Ty>::ts_type(),
      ),
      (
        <crate::rust::fn1::Fn1<Sheets, Void> as crate::rust::ty::Ty>::spelling()?,
        crate::domain::ts_module::types::TsType::function(
          std::vec![(
            crate::domain::js_literal::js_ident::JsIdent::fixed("a"),
            sheet.clone()
          )],
          crate::domain::ts_module::types::TsType::Void,
        ),
        <crate::rust::fn1::Fn1<Sheets, Void> as crate::rust::ty::Ty>::ts_type(),
      ),
      (
        <crate::rust::fn0::Fn0<Sheets> as crate::rust::ty::Ty>::spelling()?,
        crate::domain::ts_module::types::TsType::function(std::vec::Vec::new(), sheet.clone()),
        <crate::rust::fn0::Fn0<Sheets> as crate::rust::ty::Ty>::ts_type(),
      ),
    ] {
      std::assert_eq!(spelling.ty(), &ty);
      std::assert_eq!(declared(&spelling), std::vec![name.clone()]);
      std::assert_eq!(plain, std::option::Option::None);
      std::assert_eq!(spelling.into_plain(), std::option::Option::None);
    }
    for spelling in [
      <crate::rust::ts_map::TsMap<Sheets> as crate::rust::ty::Ty>::spelling()?,
      <crate::rust::ts_set::TsSet<Sheets> as crate::rust::ty::Ty>::spelling()?,
      <crate::rust::state::State<Desk> as crate::rust::ty::Ty>::spelling()?,
    ] {
      std::assert_eq!(declared(&spelling), std::vec![name.clone()]);
    }
    std::assert_eq!(
      <crate::rust::ts_map::TsMap<Sheets> as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::None
    );
    std::assert_eq!(
      <crate::rust::ts_set::TsSet<Sheets> as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::None
    );
    std::result::Result::Ok(())
  }

  #[cfg(feature = "dom-html")]
  #[test]
  fn a_dom_collection_is_spelled_as_the_models_checked_collection_of_its_element()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `HtmlCollectionOf<HtmlTableDataCellElement>`, whose element is type-only, and `NodeListOf` of the same
    // element are each spelled as the model's checked collection (`TsType::dom_of`) of the element's spelling, under
    // its own head.
    // Justification: a generic collection gives its spelling through the model's check, whose refusal would be the
    // spelling's; a head read from the other collection would spell a collection lib.dom does not declare.
    type Cell = crate::rust::dom::html::html_table_data_cell_element::HtmlTableDataCellElement;
    type Head = crate::domain::ts_module::lib_generic::LibGeneric;
    let element = <Cell as crate::rust::ty::Ty>::spelling()?.into_type();
    for (spelled, head) in [
      (
        <crate::rust::dom::core::html_collection_of::HtmlCollectionOf<Cell> as crate::rust::ty::Ty>::spelling()?,
        Head::HtmlCollectionOf,
      ),
      (
        <crate::rust::dom::core::node_list_of::NodeListOf<Cell> as crate::rust::ty::Ty>::spelling()?,
        Head::NodeListOf,
      ),
    ] {
      std::assert_eq!(
        spelled.into_type(),
        crate::domain::ts_module::types::TsType::dom_of(head, std::vec![element.clone()])?
      );
    }
    std::result::Result::Ok(())
  }
}
