# Contributing to xsd-rs

Thank you for helping improve `xsd-rs`. This guide explains how to report a problem, set up the project, and get a change merged.

By taking part you agree to follow the [Code of Conduct](CODE_OF_CONDUCT.md). To report a security issue, follow the [security policy](SECURITY.md) and do not open a public issue.

## Project Principles

Every review comes back to these, so read them before you write code.

- The crate implements XML Schema Definition Language (XSD) 1.1 Part 2: Datatypes. A change to how a literal is validated, mapped, compared or written cites the section that justifies it.
- Every public item is a SemVer commitment, and [tests/frozen](tests/frozen/) holds the behaviour that is one too.
- No input makes any function panic, and every operation of a built-in datatype takes time linear in the length of the literal.
- A limit is documented, and a literal beyond it is reported as unsupported. It is never called invalid and never changed.
- Unsafe code stands in `kernel` alone. The crate has no global state but the answer of the CPU to the question which instructions it has, and it is `no_std` with `alloc`.

## Where the Code Is

The crate root holds the concepts, and each public module holds one family of types. The file of a public module has its index and no logic, and the first line of each file says what it holds.

| Module | Owns |
| --- | --- |
| `datatype`, `simple_type`, `xsd_type` | `Datatype` with the table of the 49 datatypes, `SimpleType`, and the trait `XsdType` with `parse` and `parse_in` |
| `value`, `context`, `literal` | `Value`, `List` and `TypedValue`, `Context`, and `Lexical` and `LexicalBuf` |
| `numeric`, `text`, `name`, `uri`, `binary`, `temporal`, `boolean` | the Rust types of the datatypes, with their mappings |
| `facet` | the facets, with one file for the rules of each kind |
| `definition` | restriction, list and union |
| `error`, `key` | the parts of an error, and the keys for maps and databases |
| `assess` | the checks of literals and values, for every datatype |
| `scan`, `xml_chars` | the scanner that reads every literal, and the characters and names of XML |
| `kernel` | the search and the tests of many bytes at once with vector instructions, with a plain form of each |
| `canonical_text`, `list_literal`, `text_value` | the writing of canonical texts, the items of a list, and what every type that holds a text shares |
| `regular_expression` | the regular expressions of XSD and of XPath, with a small automaton for short patterns and texts of ASCII beside the crate `regex` |
| `xpath` | the XPath 2.0 of assertions |
| `interop` | the conversions with other crates, one file for each feature |

These limits on what a module knows hold for every change.

- `scan` and `xml_chars` know no datatype. They return where they stopped and what the grammar has there.
- `kernel` knows no datatype and no error. It never refuses a literal. The place of a fault comes from the scanner, and that of a duration also from a kernel without vectors, so no error and no position depends on the CPU. Only `kernel.rs` names a target.
- The Rust types of the datatypes know neither the facets nor the definition behind a `SimpleType`.
- `regular_expression` and `xpath` know no definition. `xpath` gets its limits from outside.
- The files of `facet` do not know how a literal reaches them, and `assess` does not know how a definition is made.
- No type of `bigdecimal`, `chrono`, `jiff` or `serde` is named outside `interop`.

`Error` is the one item whose path does not follow its file. It belongs to the crate root, and its file is `error/refusal.rs`.

## Reporting a Bug

Open an issue with:

- the crate version and the Cargo features you enabled
- the target, and any `RUSTFLAGS`, since the SIMD kernels differ by CPU
- a minimal code sample that reproduces the problem, with the datatype and the literal
- what you expected and what happened
- if the crate disagrees with the Recommendation, the section and the text that says so

If another processor answers differently, check the Recommendation first. The crate follows the text, not other implementations.

## Proposing a Change

Open a pull request directly for a bug fix or a documentation fix.

Open an issue first for new functionality, a new public item, a new dependency or a breaking change, so the design is agreed before the code is written.

## Setting Up

The stable toolchain is pinned in `rust-toolchain.toml`, and `rustup` installs it on first use. Formatting, Miri, the docs.rs build of the docs and the fuzz targets run on the nightly that `fuzz/rust-toolchain.toml` pins. The MSRV check needs Rust 1.96.0, the `rust-version` in `Cargo.toml`. The `no_std` check needs the `thumbv7em-none-eabi` target, and one of the Clippy checks needs `wasm32-unknown-unknown`. The other checks need the tools on the last line.

```sh
rustup toolchain install nightly-2026-09-25 --profile minimal --component rustfmt,clippy,miri,rust-src
rustup toolchain install 1.96.0 --profile minimal
rustup target add thumbv7em-none-eabi wasm32-unknown-unknown
cargo install --locked taplo-cli cargo-nextest cargo-deny cargo-machete cargo-hack cargo-semver-checks cargo-fuzz cargo-mutants
```

A newer nightly is a change of its own: it changes the channel of `fuzz/rust-toolchain.toml` and `NIGHTLY` in every workflow that names it.

## Before You Open a Pull Request

Each check below runs in CI and must pass with no warnings.

| Check | Command |
| --- | --- |
| Format | `cargo +nightly-2026-09-25 fmt --all --check`, and again with `--manifest-path fuzz/Cargo.toml` for the fuzz workspace |
| TOML format | `taplo fmt --check` |
| Clippy | `cargo clippy --all-features --all-targets --locked -- -D warnings` |
| Clippy per build | `cargo clippy --all-targets --locked -- -D warnings`; `cargo clippy --no-default-features --lib --tests --locked -- -D warnings`, and again with `--features patterns`, with `--features assertions` and with `--features serde`; and `cargo clippy --all-features --lib --target wasm32-unknown-unknown --locked -- -D warnings` |
| Fuzz targets | `cargo +nightly-2026-09-25 clippy --manifest-path fuzz/Cargo.toml --all-targets --locked -- -D warnings`, under a copy of the crate's lints |
| Tests | `cargo test --all-features --locked`, `cargo test --no-default-features --locked` and `cargo test --all-features --locked --bench cost` |
| Examples | `cargo run --all-features --locked --example NAME` for each file in `examples/` |
| `no_std` | `cargo build --lib --no-default-features --features assertions,serde --target thumbv7em-none-eabi --locked`, and again with no feature and with the five conversion features |
| MSRV | `cargo +1.96.0 check --lib --no-default-features --locked`, and again with `--all-features` |
| Pairs of features | `cargo hack check --feature-powerset --depth 2 --locked` |
| Miri on the kernels | `cargo +nightly-2026-09-25 miri nextest run --all-features --lib --target x86_64-unknown-linux-gnu --locked kernel:: -- --skip a_text_near_the_form_has_the_numbers_of_the_portable_form`, and again under `RUSTFLAGS="-C target-cpu=x86-64-v2"` for the kernels with SSSE3 and `-v3` for those with AVX2, which together take 3 minutes on an Apple M3 Max |
| Rustdoc | `RUSTDOCFLAGS="-D warnings --cfg docsrs" cargo +nightly-2026-09-25 doc --all-features --no-deps --locked -Zunstable-options -Zrustdoc-scrape-examples`, and `RUSTDOCFLAGS="-D warnings" cargo doc --no-default-features --no-deps --locked` |
| SemVer | `cargo semver-checks check-release --all-features` |
| Frozen behaviour | `git diff <tag of the last release> -- tests/frozen/`, which may show lines that came in, and none that went or changed except imports, until the next major version; and `cargo test --all-features --locked --test frozen` after `git restore --source <tag of the last release> -- tests/frozen` |
| W3C suites | `cargo test --release --all-features --locked --test suites`, and again with `--lib regular_expression::tests` and with `--lib xpath::tests::qt3` in place of `--test suites`, with the sources in `XSD_CORPUS` |
| Licences, advisories, bans and sources | `cargo deny check` |
| Unused dependencies | `cargo machete --with-metadata` |

CI also runs the tests on i686, on big-endian s390x, on AArch64, macOS and Windows, and runs each fuzz target for two minutes. Every week it runs the mutants, and every test with all the sources, the exhaustive ones included, and the floating-point tests on i586, whose x87 rounds twice.

The lint levels in `Cargo.toml`, `fuzz/Cargo.toml`, `clippy.toml`, `rustfmt.toml`, `.taplo.toml` and `deny.toml` are project policy. Fix the code, not the lint. Do not lower a level or add `#[allow(...)]` or `#[expect(...)]`. A kernel is the exception. It carries an `#[expect(unsafe_code)]` with its reason where it loads a vector or enters a function for more instructions, and each such block has one operation and a `SAFETY` comment. If you think a lint is wrong for one specific case, say why in the pull request.

## Tests

- [tests/rules/identifiers.txt](tests/rules/identifiers.txt) lists the rules of the crate. Every rule has a test whose name starts with the identifier of the rule, and a test fails for a rule without one. An ignored test and a file that no `mod` line declares do not count.
- An expected value comes from the Recommendation, a test suite or a calculation by hand, never from the output of the crate.
- `tests/exhaustive/` takes whole value spaces in a release build, and a sample of each in a debug build. `cargo test --release --all-features --locked --test exhaustive` runs it.
- Every refusal has a test that matches on the error kind and the position, never on the text of a message.
- Every operation on a literal has a test of its cost on two lengths.
- A kernel gives the same answers as its plain form in `kernel::portable`, at each level that the CPU has. The kernels for numbers are the same on every target, and their tests compare them with plain readers. `src/kernel/tests/inputs.rs` makes the texts for that test, and a release build takes all of them with `cargo test --release --all-features --locked --lib kernel::`.
- `XSD_SHARD=0/8` to `XSD_SHARD=7/8` divide the two release runs above among eight runs. CI divides them in the same way.
- `RUSTFLAGS='--cfg xsd_level="sse2"'` runs the whole crate at one level. The other values are `ssse3`, `avx2` and `portable`, which takes the vectors away from every target.
- The tests that read the W3C suites and the other sources need them in a directory that `XSD_CORPUS` names. Without it they say so and pass. `tests/corpus/fetch.sh DIRECTORY` downloads them, 726 MB of files, and `XSD_CORPUS=DIRECTORY cargo test --release --all-features --locked` runs everything. Such a run needs Python 3.10 or later as `python3`, because it imports the vectors again.
- The fuzz targets live in `fuzz/`: `cargo +nightly-2026-09-25 fuzz run <target>`. A change to a scanner, a parser or a mapping runs the targets it reaches for a few minutes.
- A change to a kernel also corrects the [design of the SIMD code](docs/simd.md) where that says something else.
- A change meant to make something faster shows a benchmark before and after it. The [published results](docs/benchmarks.md) come from a larger program that isn't in the repository. `cargo bench --bench cost -- WORD` prints the instructions of every call whose input or operation has the word in its name.

## Dependencies

- Before writing new functionality, look for a well-maintained crate that already does it.
- Every downstream build pays for a dependency. Set `default-features = false` and list only the features the crate needs.
- Declare full versions (`1.2.3`, never `1` or `1.2`) and no range operators. Keep every dependency table in alphabetical order.
- Enable optional dependencies with `dep:`. A feature that converts to the types of another crate carries its name and version, such as `chrono-0_4`, so a new version is a new feature.
- `Cargo.lock` and `fuzz/Cargo.lock` are committed, and CI builds with `--locked`.

## Commits

Commit messages follow [Conventional Commits](https://www.conventionalcommits.org), written in lowercase. The types are `feat`, `fix`, `perf`, `refactor`, `docs`, `test`, `style`, `build`, `ci` and `chore`. Mark a breaking change with `!`, as in `feat(temporal)!: return the offset as a type`.

The changelog is generated from commit messages with `git-cliff`, and a commit that does not follow the format is left out of it.

## Pull Requests

- Keep a pull request to one concern.
- A change to an API updates every caller in the same pull request, and nothing is kept around for compatibility.

## Licence

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed under the [Apache License, Version 2.0](LICENSE-APACHE.md) and the [MIT licence](LICENSE-MIT.md), without any additional terms or conditions.
