# Provenance of the vendored TypeScript 6.0.3 files

These four files are copied byte for byte from the npm release of TypeScript 6.0.3. They supply the DOM declarations and their licences:
the model is built from `lib.dom.d.ts` and `lib.webworker.d.ts`, and the two licence texts come with them.

## Source

- **Release:** `typescript` 6.0.3, as published on npm (its `package.json` gives `"version": "6.0.3"` and
  `"license": "Apache-2.0"`).
- **Tarball:** https://registry.npmjs.org/typescript/-/typescript-6.0.3.tgz
- **npm integrity:** `sha512-y2TvuxSZPDyQakkFRPZHKFm+KKVqIisdg9/CZwm9ftvKXLP8NRWj38/ODjNbr43SsoXqNuAisEf1GdCxqWcdBw==`.
  The downloaded tarball's SHA-512 was checked against it before any file was copied.

## Files

| File | Path in the tarball | Bytes | SHA-256 |
|---|---|---|---|
| `lib.dom.d.ts` | `package/lib/lib.dom.d.ts` | 2,349,483 | `d6b1eba8496bdd0eed6fc8a685768fe01b2da4a0388b5fe7df558290bffcf32f` |
| `lib.webworker.d.ts` | `package/lib/lib.webworker.d.ts` | 787,076 | `d52ed68e7eb5881768a55713c9b5c7c443e6b46de15c04e348928b8efd20b110` |
| `LICENSE.txt` | `package/LICENSE.txt` | 9,197 | `a7d00bfd54525bc694b6e32f64c7ebcf5e6b7ae3657be5cc12767bce74654a47` |
| `ThirdPartyNoticeText.txt` | `package/ThirdPartyNoticeText.txt` | 37,824 | `1af3c68039c57e539422da82a4faada506ce6d0ea6f90e0b699d02dbcdb7a90c` |

The same digests are pinned in `src/vendored_files.rs`. `read_vendored` refuses a file whose bytes differ, and
`tests/vendored.rs` checks all four, so an edited or replaced file fails before anything is modelled from it.

## Licence

TypeScript is licensed under the Apache License 2.0 (`LICENSE.txt`), and `ThirdPartyNoticeText.txt` carries its
third-party notices. Both are vendored unchanged with the declaration files they cover. Apache-2.0 is also this
repository's licence.

## Why this release

6.0.3 is the release the repository already pins as its TypeScript. The crate states "The pinned TypeScript (6.0.3)"
in `src/domain/ts_module/trusted_types_policy_type.rs` and `src/domain/ts_module/trusted_types_declaration_printer.rs`,
and the book does the same in `2. Fundamentals/6. The Typed HTML Sink.md`. The hand markers are checked against the
same declarations that `tsc` would type-check their output against.

## Updating

To move to a new release, replace all four files from that release's tarball, record its URL, integrity, paths,
sizes and digests here, and update the pins in `src/vendored_files.rs`. The vendor directory is named after the
release, so a new release gets a new directory.

## Unicode identifier scanner excerpt

`src/domain/js_literal/typescript_identifier_ranges.txt` (in the root crate, beside the two tables generated from it, so the
root's tests hash what they read) contains the two complete declaration lines for
`unicodeESNextIdentifierStart` and `unicodeESNextIdentifierPart` from
`package/lib/typescript.js` in the same release, in source order, including their line feeds.
The excerpt is 19,269 bytes. Its SHA-256 is
`7990e5e600f98d0467bf304ef681ee89745ce8dd2c264a60a22392cda680e072`.
It is covered by the TypeScript licence above. Extract it from the unpacked tarball with
`rg '^var unicodeESNextIdentifier(Start|Part) = ' package/lib/typescript.js > typescript_identifier_ranges.txt`.
On a compiler update, replace the excerpt and its digest in this file and in `tests/vendored.rs`.
The root crate's `the_scanner_tables_are_fresh` test re-derives both Rust constants from the excerpt
and compares their source bytes.
