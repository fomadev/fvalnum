<p align="center">
  <img src="assets/logo.png" alt="FvalNum logo" width="440">
</p>

# FvalNum

[![CI](https://github.com/fomadev/fvalnum/actions/workflows/ci.yml/badge.svg)](https://github.com/fomadev/fvalnum/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/fomadev/fvalnum)](https://github.com/fomadev/fvalnum/releases)

FvalNum validates and formats phone numbers from 26 African countries. You pass it whatever the user typed; FvalNum works out the country, the operator, the line type and the standard formats. You never have to hard-code prefixes such as "82 is Vodacom" in your own code.

This repository holds **FvalNum Core**, the engine, written in Rust. It was ValiNum up to version 2.3.0, a TypeScript library; version 3.0.0 renames it FvalNum and moves the engine to Rust, with the same rules and the same results. Applications use it through an SDK:

| Language | Package | Repository |
| --- | --- | --- |
| JavaScript (Node.js, browsers, CDN) | [`fvalnum`](https://www.npmjs.com/package/fvalnum) on npm | [fvalnum/fvalnum-js](https://github.com/fvalnum/fvalnum-js) |
| TypeScript | [`fvalnum-ts`](https://www.npmjs.com/package/fvalnum-ts) on npm | [fvalnum/fvalnum-ts](https://github.com/fvalnum/fvalnum-ts) |
| PHP 8.2+ | [`fvalnum/fvalnum`](https://packagist.org/packages/fvalnum/fvalnum) on Packagist | [fvalnum/fvalnum-php](https://github.com/fvalnum/fvalnum-php) |
| Rust | [`fvalnum-core`](https://crates.io/crates/fvalnum-core) on crates.io | this repository |

New to FvalNum, or even to phone numbers? Read **[The FvalNum Course](DOCUMENTATION.md)**: it explains everything from Chapter 0 to the last chapter, with no prior knowledge needed. Release notes are in [CHANGELOG.md](CHANGELOG.md).

## Supported countries

![Map of Africa showing the 26 countries supported by FvalNum](assets/supported-countries.svg)

| Country | Code | Dial code | Operators |
| --- | --- | --- | --- |
| Angola | `AO` | `+244` | Unitel, Movicel, Africell |
| Benin | `BJ` | `+229` | MTN, Moov, Celtiis |
| Botswana | `BW` | `+267` | Mascom, Orange, BTC |
| Burkina Faso | `BF` | `+226` | Orange, Moov Africa, Telecel Faso |
| Burundi | `BI` | `+257` | Leo, Lumitel, Onatel |
| Cameroon | `CM` | `+237` | MTN, Orange, Nexttel, Camtel |
| Central African Republic | `CF` | `+236` | Orange, Telecel, Moov Africa, Socatel |
| Côte d'Ivoire | `CI` | `+225` | Orange, MTN, Moov |
| Democratic Republic of the Congo | `CD` | `+243` | Vodacom, Orange, Airtel, Africell |
| Equatorial Guinea | `GQ` | `+240` | GETESA, Muni |
| Gabon | `GA` | `+241` | Airtel, Moov Africa |
| Ghana | `GH` | `+233` | MTN, Telecel, AT |
| Kenya | `KE` | `+254` | Safaricom, Airtel, Telkom, Equitel… |
| Malawi | `MW` | `+265` | Airtel, TNM |
| Mozambique | `MZ` | `+258` | Tmcel, Vodacom, Movitel |
| Namibia | `NA` | `+264` | MTC, TN Mobile, Telecom Namibia |
| Nigeria | `NG` | `+234` | MTN, Airtel, Glo, 9mobile, Ntel, Smile, MAFAB… |
| Republic of the Congo (Congo-Brazzaville) | `CG` | `+242` | MTN, Airtel, Equateur Telecom, Congo Telecom |
| Rwanda | `RW` | `+250` | MTN, Airtel, KTRN |
| Senegal | `SN` | `+221` | Orange, Yas, Expresso, Promobile, Hayo, ADIE |
| South Sudan | `SS` | `+211` | Zain, MTN, Digitel |
| Tanzania | `TZ` | `+255` | Vodacom, Airtel, Yas, Halotel, TTCL |
| Togo | `TG` | `+228` | Yas, Moov Africa |
| Uganda | `UG` | `+256` | MTN, Airtel, UTL, Lycamobile, Talkio |
| Zambia | `ZM` | `+260` | Airtel, MTN, Zamtel, Zedmobile |
| Zimbabwe | `ZW` | `+263` | NetOne, Telecel, Econet |

## What FvalNum can do

- detect the country automatically, from `+237...`, `00221...`, `242...` or even a national number
- validate local and international numbers against each country's numbering plan
- normalize common formatting such as spaces, hyphens, dots, and parentheses
- detect the operator and whether the line is mobile or fixed
- return results in national, international, and E.164 formats, written the way each country writes them

## Quick example

With the JavaScript SDK (`npm install fvalnum`):

```js
import { validate } from "fvalnum";

validate("0824708027").operator?.name;          // "Vodacom"
validate("+237 671 23 45 67").country?.name;     // "Cameroon"
validate("07 07 12 34 56").number?.e164;          // "+2250707123456"
validate("77 123 45 67").number?.international;   // "+221 77 123 45 67"
validate("06 123 4567").lineType;                 // "mobile"
validate("+254 712 345 678").operator?.name;      // "Safaricom"
validate("0754 123 456", { defaultCountry: "TZ" }).operator?.name; // "Vodacom"
```

With PHP:

```php
use FvalNum\FvalNum;

FvalNum::validate('0824708027')->operator->name; // "Vodacom"
```

With Rust:

```rust
use fvalnum_core::{validate, Options};

let result = validate("+243 82 470 8027", &Options::default())?;
assert_eq!(result.operator.unwrap().name, "Vodacom");
```

> National numbers are matched against the countries supported since 2.1.0 first, then 2.2.0, then 2.3.0. Many East and Southern African numbers written without `+` look like Côte d'Ivoire or DR Congo numbers, so set `defaultCountry` (for example `"KE"`) or ask for the international format. See [Chapter 8.3](DOCUMENTATION.md#83-older-countries-keep-their-numbers).

## The contract

Every SDK exposes `validate(input, options?)`, `validateCountry(input, country, options?)`, `getSupportedCountries()` and one validator per country (`validateDRC`, `validateSenegal`…), and gives the same result for the same input.

### Options

| Option | Default | Effect |
| --- | --- | --- |
| `accept00Prefix` | `true` | Read a leading `00` as the international prefix. |
| `strict` | `false` | Only accept explicit international forms such as `+243...`, `243...` or `00243...`. |
| `country` | none | Validate against one country only, for example `"SN"`. Disables detection. |
| `defaultCountry` | `"CD"` | Country tried first for national numbers. |
| `countries` | all | Restrict detection to a list, for example `["CD", "CG"]`. |

### Result

```jsonc
{
  "valid": true,
  "country": { "iso2": "CD", "dialCode": "243", "name": "Democratic Republic of the Congo" },
  "operator": { "name": "Vodacom", "prefix": "82" },
  "number": { "national": "082 470 8027", "international": "+243 824 708 027", "e164": "+243824708027" },
  "lineType": "mobile",           // "mobile", "fixed" or null
  "error": null                   // or EMPTY_INPUT, INVALID_CHARACTERS, INVALID_COUNTRY_CODE,
                                  //    TOO_SHORT, TOO_LONG, INVALID_PREFIX, INVALID_LENGTH
}
```

An unsupported country (`{ "country": "FR" }`) is a programming error, not an invalid number: the SDKs throw (`RangeError` in JavaScript, `UnsupportedCountryException` in PHP) and the Rust API returns `Err(UnsupportedCountry)`.

[`fixtures/parity.json`](fixtures/parity.json) holds 11,241 inputs with their expected results, generated from ValiNum 2.3.0. The core and every SDK are tested against it.

## How it is built

```txt
crates/
├── fvalnum-data    the numbering plans of the 26 countries, and the detection tiers
├── fvalnum-core    the engine: normalization, detection, validation, formatting, JSON (no_std + alloc)
├── fvalnum-ffi     libfvalnum, the C library (cdylib + staticlib) used by the PHP SDK
└── fvalnum-wasm    fvalnum.wasm (about 80 KB, no imports) used by the JavaScript and TypeScript SDKs
fixtures/           parity.json and parity-sdk.json, the shared test set
tools/fixtures/     the generator of the fixtures, from the ValiNum 2.3.0 sources
```

Each release on GitHub ships `fvalnum.wasm`, libfvalnum for Linux (x86_64, aarch64), macOS (x86_64, Apple silicon) and Windows (x86_64), the header `fvalnum.h`, the fixtures and a `SHA256SUMS` file. The SDKs download these files and check them. The C ABI is described in [`fvalnum.h`](crates/fvalnum-ffi/include/fvalnum.h): every function takes and returns UTF-8 JSON, and every string it returns is released with `fvalnum_string_free`.

## Development

You need Rust 1.82 or later.

```bash
cargo test --workspace                                    # unit tests and the 11,241 parity cases
cargo clippy --workspace --all-targets -- -D warnings
cargo build --release -p fvalnum-ffi                      # libfvalnum
rustup target add wasm32-unknown-unknown
cargo build --profile wasm --target wasm32-unknown-unknown -p fvalnum-wasm
```

`node tools/fixtures/generate.mjs` rebuilds the fixtures from the ValiNum 2.3.0 tag. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Versioning

FvalNum follows [Semantic Versioning](https://semver.org/): a new country or option is a minor release, a data or bug fix is a patch, and only an incompatible change is a major release. The core and the SDKs have their own version numbers; each SDK names the core version it uses.

## License

FvalNum Core is distributed under the Fordima Public License (FPL) v1.0: see [LICENSE](LICENSE), [NOTICE](NOTICE) and [LICENSING.md](LICENSING.md). The SDKs are under the MIT License; the core they load stays under the FPL.
