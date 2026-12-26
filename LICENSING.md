# Licensing

| Part | Where | License |
| --- | --- | --- |
| FvalNum Core: the engine, the numbering tables of the 26 countries, the test fixtures, and their compiled forms (`fvalnum.wasm`, libfvalnum) | this repository and its GitHub releases, and the crates `fvalnum-data` and `fvalnum-core` | [Fordima Public License (FPL) v1.0](LICENSE) |
| The SDKs `fvalnum-js`, `fvalnum-ts` and `fvalnum-php` | [github.com/fvalnum](https://github.com/fvalnum) | MIT |

## In practice

- **Using FvalNum** in your applications, including commercial ones, is free (FPL, Section 1), whether you call the core through an SDK or directly.
- **The SDKs are thin layers.** Their code is MIT; they hold no rule, prefix table or fixture of the core. They download the compiled core from a release of this repository, check it by SHA-256, and load it. The JavaScript and TypeScript packages published on npm embed `fvalnum.wasm`: that file stays under the FPL.
- **Building a competing library** from the code or the numbering tables of this repository needs a paid license (FPL, Section 4).

Contributions to this repository are released under the FPL: see [CONTRIBUTING.md](CONTRIBUTING.md).
