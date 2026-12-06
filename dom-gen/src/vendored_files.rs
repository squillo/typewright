//! `VENDORED_FILES`: the four vendored files of TypeScript 6.0.3 and their SHA-256 pins.
//!
//! The digests are the ones TW7-DOM-GENERATION-PLAN §9 records as verified on 2026-11-20 against the npm tarball
//! (`typescript-6.0.3.tgz`, integrity
//! `sha512-y2TvuxSZPDyQakkFRPZHKFm+KKVqIisdg9/CZwm9ftvKXLP8NRWj38/ODjNbr43SsoXqNuAisEf1GdCxqWcdBw==`). A file whose
//! bytes differ is refused by `read_vendored`, so nothing is ever modelled from an input that is not the pinned one.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The vendored files, with their pinned digests.
pub const VENDORED_FILES: [crate::vendored_file::VendoredFile; 4] = [
  crate::vendored_file::VendoredFile {
    name: "lib.dom.d.ts",
    sha256: "d6b1eba8496bdd0eed6fc8a685768fe01b2da4a0388b5fe7df558290bffcf32f",
  },
  crate::vendored_file::VendoredFile {
    name: "lib.webworker.d.ts",
    sha256: "d52ed68e7eb5881768a55713c9b5c7c443e6b46de15c04e348928b8efd20b110",
  },
  crate::vendored_file::VendoredFile {
    name: "LICENSE.txt",
    sha256: "a7d00bfd54525bc694b6e32f64c7ebcf5e6b7ae3657be5cc12767bce74654a47",
  },
  crate::vendored_file::VendoredFile {
    name: "ThirdPartyNoticeText.txt",
    sha256: "1af3c68039c57e539422da82a4faada506ce6d0ea6f90e0b699d02dbcdb7a90c",
  },
];
