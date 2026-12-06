//! `chrome.storage.local` in the typed layer, promise forms: what is read is JSON data, and what is written is a
//! `JsonText` value.
//!
//! Revision History
//! - 2026-12-05T02:11:44Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-05T02:48:53Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `local` is the impl's own `LOCAL_AREA`, not a host member const, so a free `local` keeps its meaning in the environment audit.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `(chrome.storage.local.get(keys) as Promise<unknown>)`: a promise of the stored items, an object of JSON data by
  /// key.
  ///
  /// # Errors
  ///
  /// `Redeclared` while the script holds the name `chrome`.
  pub fn storage_get(
    &mut self,
    keys: &crate::rust::ex::Ex<
      's,
      crate::rust::ts_array::TsArray<crate::rust::ts_string::TsString>,
    >,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::json_value::JsonValue>>,
    crate::error::build_error::BuildError,
  > {
    let read: crate::rust::ex::Ex<'s, crate::rust::unknown::Unknown> = self.chrome_call(
      &[
        crate::domain::ts_module::host_member::STORAGE,
        Self::LOCAL_AREA,
        crate::domain::ts_module::host_member::GET,
      ],
      std::option::Option::Some(std::vec![keys.expr().clone()]),
      keys.refs(),
    )?;
    std::result::Result::Ok(crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::as_type(
        read.expr().clone(),
        crate::domain::ts_module::types::TsType::promise(
          crate::domain::ts_module::types::TsType::Unknown,
        ),
      ),
      keys.refs().to_vec(),
    ))
  }

  /// `chrome.storage.local.set((items as Record<string, unknown>))`: stores each property of `items`; rejects when
  /// it is not an object. TypeScript cannot know the shape of JSON data, so the TypeScript asserts the object the
  /// API takes; the Rust type is what holds `items` to JSON data.
  ///
  /// # Errors
  ///
  /// `Redeclared` while the script holds the name `chrome`.
  pub fn storage_set<T: crate::rust::json_text::JsonText>(
    &mut self,
    items: &crate::rust::ex::Ex<'s, T>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::ts_void::TsVoid>>,
    crate::error::build_error::BuildError,
  > {
    self.chrome_call(
      &[
        crate::domain::ts_module::host_member::STORAGE,
        Self::LOCAL_AREA,
        crate::domain::ts_module::host_member::SET,
      ],
      std::option::Option::Some(std::vec![crate::domain::ts_module::expr::Expr::as_type(
        items.expr().clone(),
        crate::domain::ts_module::types::TsType::record(
          crate::domain::ts_module::types::TsType::Unknown
        ),
      )]),
      items.refs(),
    )
  }

  /// `chrome.storage.local.remove(keys)`: removes the items at `keys`.
  ///
  /// # Errors
  ///
  /// `Redeclared` while the script holds the name `chrome`.
  pub fn storage_remove(
    &mut self,
    keys: &crate::rust::ex::Ex<
      's,
      crate::rust::ts_array::TsArray<crate::rust::ts_string::TsString>,
    >,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::ts_void::TsVoid>>,
    crate::error::build_error::BuildError,
  > {
    self.chrome_call(
      &[
        crate::domain::ts_module::host_member::STORAGE,
        Self::LOCAL_AREA,
        crate::domain::ts_module::host_member::REMOVE,
      ],
      std::option::Option::Some(std::vec![keys.expr().clone()]),
      keys.refs(),
    )
  }

  /// `local`, the storage area kept on this machine, read only as a member of `chrome.storage`. It is not a host
  /// member const: the environment audit judges every table spelling read as a free name, and a free `local` is an
  /// ordinary binding name in every environment.
  const LOCAL_AREA: &'static str = "local";
}
