# Build & Test

## Build

### Default Build

Build the workspace, each crate with its default features (see [Feature Flags](./feature_flags.md)):

```bash
cargo build
```

### Build with Training Support

Include CRF-based dictionary training functionality:

```bash
cargo build --features train
```

### Build CLI Only

```bash
cargo build -p lindera-cli
```

The CLI has the `train` feature enabled by default.

## Test

### Single Test

Run a specific test within a crate (recommended for development):

```bash
cargo test -p <crate> <test_name>
```

### Training Feature Tests

```bash
cargo test -p lindera-trainer
```

### All Features for a Crate

Run the full test suite for a single crate:

```bash
cargo test -p <crate> --all-features
```

> Note: CI does not use `--all-features` -- it runs each crate with a curated, crate-specific feature combination (see `.github/workflows/regression.yml`). The Makefile's per-crate pattern targets (`make test-<crate>`, `make lint-<crate>`) apply the same feature combinations CI uses and are the closest local equivalent. CI also tests `lindera-segmenter` and `lindera` once more with every dictionary embedded (on Linux only), which runs the tests gated on the other dictionaries; to do the same locally, run `cargo test -p lindera --features embed-ipadic,embed-ipadic-neologd,embed-unidic,embed-sudachidict,embed-jumandic,embed-ko-dic,embed-cc-cedict,embed-jieba` (and likewise for `lindera-segmenter`). UniDic CWJ and UniDic CSJ are left out of those runs, as embedding either takes 8 to 11 GiB to compile and puts 1.2 GB into every test binary; CI runs only the tests that read them: `cargo test -p lindera --features embed-unidic-cwj --test golden_tokenization --test embedded_zero_copy_matrix`, and the same with `embed-unidic-csj`.
>
> Note: The dictionary crates build their dictionaries in their build scripts, which takes from seconds to minutes per dictionary. CI keeps the built dictionaries between runs with `actions/cache`, one entry per dictionary (`.github/actions/dictionary-cache`), so a run whose `lindera-dictionary`, dictionary crates and `Cargo.lock` are unchanged does not build them again. Only the runs on `main` save them, and pull requests read what `main` saved. Locally, set `LINDERA_BUILD_DICTIONARY_CACHE_DIR` to share them across target directories and worktrees (see [Environment Variables](../getting_started/environment_variables.md#lindera_build_dictionary_cache_dir)).

### Workspace-Wide Tests

```bash
cargo test
```

## Quality Checks

### Format Check

Verify code formatting matches the project style:

```bash
cargo fmt --all -- --check
```

To auto-fix formatting:

```bash
cargo fmt --all
```

> Note: `cargo fmt` formats the Rust code only. For a language binding, `make format-lindera-<binding>` also formats the code in the language of the binding, with the tools and versions `make lint-lindera-<binding>` checks it with (see below). `make format-scripts` does the same for the files outside the crates that `make lint-scripts` checks.

### Lint

Run Clippy with warnings treated as errors:

```bash
cargo clippy -- -D warnings
```

> Note: CI runs `cargo clippy --all-targets -- -D warnings` for each crate, with the features it tests that crate with (see `.github/workflows/test-crate.yml`, and the language binding jobs in `.github/workflows/regression.yml`), so the test code is linted too. `make lint-<crate>` runs the same clippy command. Run clippy locally (e.g. via `make lint`) before opening a PR.
>
> For a language binding, `make lint-lindera-<binding>` then runs the binding's language-side linter, as the binding's CI job does: ruff for Python, Prettier for Node.js and WASM, RuboCop for Ruby, PHP CS Fixer for PHP, google-java-format (through Spotless) for Java, Spotless and Android lint for Android, `gofmt` for Go, and `dotnet format` for .NET. `gofmt` and `dotnet format` are those of the installed toolchain. The versions of the others are pinned (ruff and Prettier in the `Makefile`, RuboCop in `lindera-ruby/Gemfile`, PHP CS Fixer in `composer.json`, google-java-format in `lindera-java/pom.xml`, Spotless and the Android Gradle plugin in `lindera-android/build.gradle.kts`), so a new release of a tool cannot fail CI on unchanged code. The targets install the pinned versions themselves, which needs the language's toolchain (Python 3, Node.js with npx, Bundler, Composer, a JDK, and the Android SDK for Android) and network access.
>
> `make lint-scripts` lints the hand-written files that belong to no binding, as the `Lint scripts` CI job does: the benchmark harness in `scripts/benchmarks/`, which the bindings share, the Python scripts in `scripts/dependency/` and `scripts/version_mentions.py`, and the JavaScript the docs load (`docs/mermaid-init.js` and `docs/ja/mermaid-init.js`). It runs the same pinned tools, and checks each file with the rules of the binding written in its language, so it needs all four toolchains. `make lint` runs it after the crates.

### memmap2 Linkage

Check that `memmap2` is linked only into the builds with the `mmap` feature:

```bash
make check-memmap2
```

> Note: CI runs `make check-memmap2` in the `Check memmap2 linkage` job. It runs `cargo tree -i memmap2` for builds of `lindera`, `lindera-segmenter` and `lindera-trainer` with and without `mmap` (`scripts/check_memmap2.sh`). The workspace depends on `lindera-dictionary` without its default features; a dependency on it that kept them would link `memmap2` into every build (#1414).

## Documentation

### API Documentation

Generate and open Rust API documentation:

```bash
cargo doc --no-deps --open
```

Check the crates' API documentation for rustdoc warnings, such as a broken intra-doc link or a public item linking to a private one:

```bash
make check-docs
```

> Note: CI runs `make check-docs` and fails on any rustdoc warning. It documents every crate but the language bindings with all features: the libraries twice, once with public items only, as docs.rs publishes them, and once with private items too, whose doc comments only that second pass checks; then `lindera-cli`'s binary, where the CLI's code lives, with its private items. It builds with dummy dictionaries (`DOCS_RS=1`) in its own target directory, `target/check-docs`, so it downloads no dictionary and leaves `target/` alone.

The language bindings are checked one at a time, since building each needs its language's toolchain:

```bash
make check-docs-lindera-python   # also -c, -java, -android, -nodejs, -ruby, -php, -wasm
```

> Note: Each binding's CI job runs its target and fails on any rustdoc warning. The target documents the binding twice, public items only and then with private items too, with default features, which already enable every feature that adds or removes an item except `test-hooks`, the functions for the tests: the targets of `lindera-c`, `lindera-java` and `lindera-nodejs` add that one. No dictionary is built. `-java` checks the Javadoc too, and `-android` checks the Javadoc alone, and needs the Android SDK. `lindera-ruby` runs through the same RbConfig wrapper as `make test-lindera-ruby`, and `lindera-wasm` is documented for `wasm32-unknown-unknown`.

### mdBook Documentation

Build the user-facing documentation:

```bash
mdbook build docs
```

Preview locally at `http://localhost:3000`:

```bash
mdbook serve docs
```

### Markdown Lint

Check documentation for Markdown style issues:

```bash
markdownlint-cli2 "docs/src/**/*.md"
```

Rules are configured in `.markdownlint.json` at the repository root.
