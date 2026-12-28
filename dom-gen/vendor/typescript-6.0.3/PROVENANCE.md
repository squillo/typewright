# Provenance of the vendored TypeScript 6.0.3 files

These four files are copied byte for byte from the npm release of TypeScript 6.0.3. They supply the DOM declarations and their licences:
the model is built from `lib.dom.d.ts` and `lib.webworker.d.ts`, and the two licence texts come with them.
The 57 files of the ES2022 library come from the same tarball; they are listed under "The ES2022 library" below.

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

## The ES2022 library

The 57 files below are copied byte for byte from the same tarball. They are the closure of `--lib es2022`, the
library `scripts/ts-check.sh` compiles every typed program with: `lib.es2022.d.ts` and every file it names in a
`/// <reference lib="…" />`, recursively. The hand-typed ES built-ins (`src/rust/es/` in the root crate) are checked
against them by `check_es_agreement`. Nothing is generated from them. Together they are 469,926 bytes.

| File | Path in the tarball | Bytes | SHA-256 |
|---|---|---|---|
| `lib.decorators.d.ts` | `package/lib/lib.decorators.d.ts` | 13,153 | `1ce14b81c5cc821994aa8ec1d42b220dd41b27fcc06373bce3958af7421b77d4` |
| `lib.decorators.legacy.d.ts` | `package/lib/lib.decorators.legacy.d.ts` | 1,287 | `b3a048b3e9302ef9a34ef4ebb9aecfb28b66abb3bce577206a79fee559c230da` |
| `lib.es2015.d.ts` | `package/lib/lib.es2015.d.ts` | 1,202 | `3f88bedbeb09c6f5a6645cb24c7c55f1aa22d19ae96c8e6959cbd8b85a707bc6` |
| `lib.es2015.collection.d.ts` | `package/lib/lib.es2015.collection.d.ts` | 5,305 | `105ba8ff7ba746404fe1a2e189d1d3d2e0eb29a08c18dded791af02f29fb4711` |
| `lib.es2015.core.d.ts` | `package/lib/lib.es2015.core.d.ts` | 22,824 | `eadcffda2aa84802c73938e589b9e58248d74c59cb7fcbca6474e3435ac15504` |
| `lib.es2015.generator.d.ts` | `package/lib/lib.es2015.generator.d.ts` | 2,518 | `00343ca5b2e3d48fa5df1db6e32ea2a59afab09590274a6cccb1dbae82e60c7c` |
| `lib.es2015.iterable.d.ts` | `package/lib/lib.es2015.iterable.d.ts` | 18,185 | `ebd9f816d4002697cb2864bea1f0b70a103124e18a8cd9645eeccc09bdf80ab4` |
| `lib.es2015.promise.d.ts` | `package/lib/lib.es2015.promise.d.ts` | 3,161 | `2c1afac30a01772cd2a9a298a7ce7706b5892e447bb46bdbeef720f7b5da77ad` |
| `lib.es2015.proxy.d.ts` | `package/lib/lib.es2015.proxy.d.ts` | 5,212 | `7b0225f483e4fa685625ebe43dd584bb7973bbd84e66a6ba7bbe175ee1048b4f` |
| `lib.es2015.reflect.d.ts` | `package/lib/lib.es2015.reflect.d.ts` | 6,454 | `c0a4b8ac6ce74679c1da2b3795296f5896e31c38e888469a8e0f99dc3305de60` |
| `lib.es2015.symbol.d.ts` | `package/lib/lib.es2015.symbol.d.ts` | 1,610 | `3084a7b5f569088e0146533a00830e206565de65cae2239509168b11434cd84f` |
| `lib.es2015.symbol.wellknown.d.ts` | `package/lib/lib.es2015.symbol.wellknown.d.ts` | 10,971 | `c5079c53f0f141a0698faa903e76cb41cd664e3efb01cc17a5c46ec2eb0bef42` |
| `lib.es2016.d.ts` | `package/lib/lib.es2016.d.ts` | 926 | `7fe93b39b810eadd916be8db880dd7f0f7012a5cc6ffb62de8f62a2117fa6f1f` |
| `lib.es2016.array.include.d.ts` | `package/lib/lib.es2016.array.include.d.ts` | 5,165 | `32cafbc484dea6b0ab62cf8473182bbcb23020d70845b406f80b7526f38ae862` |
| `lib.es2016.intl.d.ts` | `package/lib/lib.es2016.intl.d.ts` | 1,445 | `fca4cdcb6d6c5ef18a869003d02c9f0fd95df8cfaf6eb431cd3376bc034cad36` |
| `lib.es2017.d.ts` | `package/lib/lib.es2017.d.ts` | 1,123 | `bb0074cc08b84a2374af33d8bf044b80851ccc9e719a5e202eacf40db2c31600` |
| `lib.es2017.arraybuffer.d.ts` | `package/lib/lib.es2017.arraybuffer.d.ts` | 876 | `b93ec88115de9a9dc1b602291b85baf825c85666bf25985cc5f698073892b467` |
| `lib.es2017.date.d.ts` | `package/lib/lib.es2017.date.d.ts` | 1,877 | `f5c06dcc3fe849fcb297c247865a161f995cc29de7aa823afdd75aaaddc1419b` |
| `lib.es2017.intl.d.ts` | `package/lib/lib.es2017.intl.d.ts` | 1,410 | `c7b3542146734342e440a84b213384bfa188835537ddbda50d30766f0593aff9` |
| `lib.es2017.object.d.ts` | `package/lib/lib.es2017.object.d.ts` | 2,434 | `b77e16112127a4b169ef0b8c3a4d730edf459c5f25fe52d5e436a6919206c4d7` |
| `lib.es2017.sharedmemory.d.ts` | `package/lib/lib.es2017.sharedmemory.d.ts` | 7,170 | `fbffd9337146eff822c7c00acbb78b01ea7ea23987f6c961eba689349e744f8c` |
| `lib.es2017.string.d.ts` | `package/lib/lib.es2017.string.d.ts` | 2,339 | `a995c0e49b721312f74fdfb89e4ba29bd9824c770bbb4021d74d2bf560e4c6bd` |
| `lib.es2017.typedarrays.d.ts` | `package/lib/lib.es2017.typedarrays.d.ts` | 1,503 | `ce6180fa19b1cccd07ee7f7dbb9a367ac19c0ed160573e4686425060b6df7f57` |
| `lib.es2018.d.ts` | `package/lib/lib.es2018.d.ts` | 1,049 | `1a7daebe4f45fb03d9ec53d60008fbf9ac45a697fdc89e4ce218bc94b94f94d6` |
| `lib.es2018.asyncgenerator.d.ts` | `package/lib/lib.es2018.asyncgenerator.d.ts` | 2,653 | `3f02e2476bccb9dbe21280d6090f0df17d2f66b74711489415a8aa4df73c9675` |
| `lib.es2018.asynciterable.d.ts` | `package/lib/lib.es2018.asynciterable.d.ts` | 2,218 | `45e3ab34c1c013c8ab2dc1ba4c80c780744b13b5676800ae2e3be27ae862c40c` |
| `lib.es2018.intl.d.ts` | `package/lib/lib.es2018.intl.d.ts` | 2,982 | `805c86f6cca8d7702a62a844856dbaa2a3fd2abef0536e65d48732441dde5b5b` |
| `lib.es2018.promise.d.ts` | `package/lib/lib.es2018.promise.d.ts` | 1,314 | `e42e397f1a5a77994f0185fd1466520691456c772d06bf843e5084ceb879a0ad` |
| `lib.es2018.regexp.d.ts` | `package/lib/lib.es2018.regexp.d.ts` | 1,193 | `f4c2b41f90c95b1c532ecc874bd3c111865793b23aebcc1c3cbbabcd5d76ffb0` |
| `lib.es2019.d.ts` | `package/lib/lib.es2019.d.ts` | 1,032 | `f94b133a3cb14a288803be545ac2683e0d0ff6661bcd37e31aaaec54fc382aed` |
| `lib.es2019.array.d.ts` | `package/lib/lib.es2019.array.d.ts` | 3,124 | `ab26191cfad5b66afa11b8bf935ef1cd88fabfcb28d30b2dfa6fad877d050332` |
| `lib.es2019.intl.d.ts` | `package/lib/lib.es2019.intl.d.ts` | 919 | `689da16f46e647cef0d64b0def88910e818a5877ca5379ede156ca3afb780ac3` |
| `lib.es2019.object.d.ts` | `package/lib/lib.es2019.object.d.ts` | 1,434 | `2088bc26531e38fb05eedac2951480db5309f6be3fa4a08d2221abb0f5b4200d` |
| `lib.es2019.string.d.ts` | `package/lib/lib.es2019.string.d.ts` | 1,489 | `cb9d366c425fea79716a8fb3af0d78e6b22ebbab3bd64d25063b42dc9f531c1e` |
| `lib.es2019.symbol.d.ts` | `package/lib/lib.es2019.symbol.d.ts` | 967 | `500934a8089c26d57ebdb688fc9757389bb6207a3c8f0674d68efa900d2abb34` |
| `lib.es2020.d.ts` | `package/lib/lib.es2020.d.ts` | 1,162 | `f59d0650799f8782fd74cf73c19223730c6d1b9198671b1c5b3a38e1188b5953` |
| `lib.es2020.bigint.d.ts` | `package/lib/lib.es2020.bigint.d.ts` | 38,258 | `bc21cc8b6fee4f4c2440d08035b7ea3c06b3511314c8bab6bef7a92de58a2593` |
| `lib.es2020.date.d.ts` | `package/lib/lib.es2020.date.d.ts` | 2,917 | `7ca53d13d2957003abb47922a71866ba7cb2068f8d154877c596d63c359fed25` |
| `lib.es2020.intl.d.ts` | `package/lib/lib.es2020.intl.d.ts` | 22,399 | `48915f327cd1dea4d7bd358d9dc7732f58f9e1626a29cc0c05c8c692419d9bb7` |
| `lib.es2020.number.d.ts` | `package/lib/lib.es2020.number.d.ts` | 1,548 | `b7bf9377723203b5a6a4b920164df22d56a43f593269ba6ae1fdc97774b68855` |
| `lib.es2020.promise.d.ts` | `package/lib/lib.es2020.promise.d.ts` | 1,764 | `54725f8c4df3d900cb4dac84b64689ce29548da0b4e9b7c2de61d41c79293611` |
| `lib.es2020.sharedmemory.d.ts` | `package/lib/lib.es2020.sharedmemory.d.ts` | 5,089 | `e5594bc3076ac29e6c1ebda77939bc4c8833de72f654b6e376862c0473199323` |
| `lib.es2020.string.d.ts` | `package/lib/lib.es2020.string.d.ts` | 2,451 | `2f3eb332c2d73e729f3364fcc0c2b375e72a121e8157d25a82d67a138c83a95c` |
| `lib.es2020.symbol.wellknown.d.ts` | `package/lib/lib.es2020.symbol.wellknown.d.ts` | 1,566 | `6f4427f9642ce8d500970e4e69d1397f64072ab73b97e476b4002a646ac743b1` |
| `lib.es2021.d.ts` | `package/lib/lib.es2021.d.ts` | 997 | `8a15b4607d9a499e2dbeed9ec0d3c0d7372c850b2d5f1fb259e8f6d41d468a84` |
| `lib.es2021.intl.d.ts` | `package/lib/lib.es2021.intl.d.ts` | 8,206 | `a917a49ac94cd26b754ab84e113369a75d1a47a710661d7cd25e961cc797065f` |
| `lib.es2021.promise.d.ts` | `package/lib/lib.es2021.promise.d.ts` | 2,223 | `db9709688f82c9e5f65a119c64d835f906efe5f559d08b11642d56eb85b79357` |
| `lib.es2021.string.d.ts` | `package/lib/lib.es2021.string.d.ts` | 1,553 | `4b25b8c874acd1a4cf8444c3617e037d444d19080ac9f634b405583fd10ce1f7` |
| `lib.es2021.weakref.d.ts` | `package/lib/lib.es2021.weakref.d.ts` | 3,132 | `37be57d7c90cf1f8112ee2636a068d8fd181289f82b744160ec56a7dc158a9f5` |
| `lib.es2022.d.ts` | `package/lib/lib.es2022.d.ts` | 1,069 | `26e0fe14baee4e127f4365d1ae0b276f400562e45e19e35fd2d4c296684715e6` |
| `lib.es2022.array.d.ts` | `package/lib/lib.es2022.array.d.ts` | 4,637 | `6d3261badeb7843d157ef3e6f5d1427d0eeb0af0cf9df84a62cfd29fd47ac86e` |
| `lib.es2022.error.d.ts` | `package/lib/lib.es2022.error.d.ts` | 2,340 | `195daca651dde22f2167ac0d0a05e215308119a3100f5e6268e8317d05a92526` |
| `lib.es2022.intl.d.ts` | `package/lib/lib.es2022.intl.d.ts` | 7,653 | `8b11e4285cd2bb164a4dc09248bdec69e9842517db4ca47c1ba913011e44ff2f` |
| `lib.es2022.object.d.ts` | `package/lib/lib.es2022.object.d.ts` | 1,046 | `0508571a52475e245b02bc50fa1394065a0a3d05277fbf5120c3784b85651799` |
| `lib.es2022.regexp.d.ts` | `package/lib/lib.es2022.regexp.d.ts` | 1,304 | `fc611fea8d30ea72c6bbfb599c9b4d393ce22e2f5bfef2172534781e7d138104` |
| `lib.es2022.string.d.ts` | `package/lib/lib.es2022.string.d.ts` | 1,116 | `8f9af488f510c3015af3cc8c267a9e9d96c4dd38a1fdff0e11dc5a544711415b` |
| `lib.es5.d.ts` | `package/lib/lib.es5.d.ts` | 218,972 | `bcd24271a113971ba9eb71ff8cb01bc6b0f872a85c23fdbe5d93065b375933cd` |

The same digests are pinned in `src/es_lib_files.rs`. `read_vendored` refuses a file whose bytes differ, and
`tests/vendored.rs` checks that the pins are exactly that closure and that each file has its pinned digest. On a
compiler update, replace these files with the update's closure of `--lib es2022` and update their pins here and in
`src/es_lib_files.rs`.
