# Contributing to FvalNum

First of all, thank you for considering contributing to **FvalNum**! By contributing, you help make phone number validation more reliable for everyone across Africa.

---

## License Agreement

By contributing to this repository, you agree that:

1. Your contributions will be licensed under the **Fordima Public License (FPL) v1.0**.
2. Fordima Inc. retains full authority over the project.
3. Independent or permanent forks created to bypass the official project are strictly prohibited.

---

## How Can I Contribute?

### 1. Reporting Bugs

- Check the **Issues** tab to see if the bug has already been reported.
- If not, open a new issue.
- Describe the problem clearly, including the input used (e.g., the phone number) and the expected vs. actual result.

### 2. Suggesting Enhancements

- We are always looking to improve the UX and logic.
- If you want to add support for a new country (e.g., Mali, Ethiopia), please provide the official numbering plan: number length, trunk prefix, and the operator of each prefix, with a source (regulator or ITU document).
- If an operator received a new prefix or changed its name, open an issue with the prefix and a source.

### 3. Pull Requests (The Process)

Forks are authorized **ONLY** for the purpose of submitting a Pull Request to the official FomaDev repository.

1. **Fork** the repository to your own account.
2. **Clone** the project locally: `git clone https://github.com/fomadev/fvalnum.git`
3. **Create a branch** for your feature: `git checkout -b feature/amazing-feature`
4. **Commit your changes**: `git commit -m 'feat: add support for new operator'`
5. **Run tests**: Ensure that `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --all --check` pass.
6. **Push to the branch**: `git push origin feature/amazing-feature`
7. **Open a Pull Request** against the `main` branch of the official FomaDev repository.

---

## Development Setup

You need [Rust](https://rustup.rs) 1.82 or later.

1. **Run the tests** (unit tests and the 11,241 parity cases):

```bash
   cargo test --workspace
```

2. **Lint and format**:

```bash
   cargo clippy --workspace --all-targets -- -D warnings
   cargo fmt --all --check
```

3. **Build the C library and the WebAssembly module**:

```bash
   cargo build --release -p fvalnum-ffi
   rustup target add wasm32-unknown-unknown
   cargo build --profile wasm --target wasm32-unknown-unknown -p fvalnum-wasm
```

---

## Coding Standards

- Write the logic in **Rust**, in `crates/fvalnum-core`; numbering plans go in `crates/fvalnum-data`. `fvalnum-core` stays `no_std` and free of dependencies.
- Add or update **tests** for every change. The expected results in `fixtures/parity.json` are the contract shared with every SDK: a change that alters one of them is a breaking change.
- Add your change to **`CHANGELOG.md`**.
- Keep the JSON result (`valid`, `country`, `operator`, `number`, `lineType`, `error`) and the C ABI in `fvalnum.h` stable, to avoid breaking the SDKs.
- A new country must not change the result for numbers that are already recognized: add it to a new group in `DETECTION_TIERS`.
- Changes to an SDK go to its own repository in [github.com/fvalnum](https://github.com/fvalnum), under the MIT License.

Adding a country step by step is explained in [The FvalNum Course, Chapter 17.2](DOCUMENTATION.md#172-adding-a-country), and how the code is organized in [Chapter 14](DOCUMENTATION.md#chapter-14-how-fvalnum-works-inside).

---

## Questions?

If you have questions about the logic or the FPL license, please reach out to the maintainers via GitHub Issues.

**Thank you for building the future of digital tools with us!**