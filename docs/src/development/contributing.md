# Contributing

Thank you for your interest in contributing to Lindera! This page provides guidelines to help you get started.

## Getting Started

1. Fork the repository on GitHub.
2. Clone your fork locally:

    ```bash
    git clone https://github.com/<your-username>/lindera.git
    cd lindera
    ```

3. Create a feature branch:

    ```bash
    git checkout -b feature/my-feature
    ```

4. Make your changes, then verify they pass all checks:

    ```bash
    cargo fmt --all -- --check
    cargo update --workspace --locked
    cargo clippy -- -D warnings
    cargo test
    make check-docs
    ```

    > Note: CI enforces all five: it checks formatting and that `Cargo.lock` matches the `Cargo.toml` files (after changing a `Cargo.toml`, commit the `Cargo.lock` that cargo writes), runs clippy (warnings as errors) and the tests for each crate with the features it tests that crate with, and fails on rustdoc warnings in any crate. `make check-docs` leaves out the language bindings, which need their languages' toolchains to build; if you change one, also run `make check-docs-lindera-<binding>`, as that binding's CI job does. `make lint` and `make test` apply the same per-crate features, and `make lint-lindera-<binding>` also runs the language-side linter that the binding's CI job runs. `make lint` ends with `make lint-scripts`, which lints the scripts outside the crates as the `Lint scripts` CI job does; see [Build & Test](build_and_test.md).

5. Commit and push your changes, then open a pull request.

## Code Style

- Follow the existing code style in the repository.
- Run `cargo fmt` before committing.
- All public and private items (types, functions, modules, fields, constants, type aliases) must have documentation comments (`///`).
- Trait implementation methods should also have documentation comments describing implementation-specific behavior.
- Function and method documentation should include `# Arguments` and `# Returns` sections where applicable. CI fails on these sections under the Japanese names `# 引数` and `# 戻り値`.
- Code comments, documentation comments, commit messages, log messages, and error messages should be written in English.
- Avoid `unwrap()` and `expect()` in production code (test code is fine).
- Use `unsafe` blocks only when necessary, and always include a `// SAFETY: ...` comment.
- Use file-based module style (`src/tokenizer.rs`) instead of `mod.rs` style.

## Language Binding Parity

Lindera ships a C API and bindings for Go, .NET, Java, Android, Python, Node.js,
Ruby, PHP, and WASM. When adding
or reviewing a binding feature, apply the following policy:

- **Keep the feature set aligned.** Capabilities — tokenization
  (`tokenize` / `tokenize_surfaces` / `tokenize_nbest`, and their batch forms
  `tokenize_batch` / `tokenize_surfaces_batch` / `tokenize_nbest_batch`), user dictionaries,
  character filters, and token filters — should be available in every
  binding. A feature added to one binding should come with a plan (or a
  tracking issue) for the others.
- **Let representation and lifetime management follow each language.**
  Whether tokens are class instances or plain data, naming conventions
  (camelCase vs. snake_case), and serialization helpers (`to_dict` / `to_h` /
  `toArray` / `toJSON`) are per-language decisions and do not need to match
  across bindings. So is whether a long call also gets a form that does not
  block the runtime, such as the Node.js binding's `...Async` batch methods,
  which return a `Promise`. The JS bindings return plain objects because their hosts
  defer class finalizers, while Python, Ruby, and PHP keep classes because
  their finalization is deterministic.

Put shared logic in `lindera-binding` (e.g. `TokenView`) so each binding
only maps core data into its FFI types.

## Testing

- Write unit tests for all new functionality.
- Run the relevant test(s) during development for fast feedback:

    ```bash
    cargo test -p <crate> <test_name>
    ```

- When working on training pipeline functionality, run the `lindera-trainer` crate's tests:

    ```bash
    cargo test -p lindera-trainer
    ```

## Commit Messages

Follow the [Conventional Commits](https://www.conventionalcommits.org/) specification. Write commit messages in English.

Examples:

- `feat: add Korean dictionary support`
- `fix: correct character category ID in trainer`
- `docs: update installation instructions`
- `refactor: split large training method into smaller functions`

## Documentation

- If your change affects user-facing documentation, update the relevant files in `docs/src/`.
- Show the output of a tokenizer as the program writes it: the surface, a tab, then the details. CI fails on an output line of a Markdown file that separates them with spaces.
- After editing Markdown files, verify there are no lint errors:

    ```bash
    markdownlint-cli2 "docs/src/**/*.md"
    ```

- Rules are configured in `.markdownlint.json` at the repository root.

## Dependencies

When adding new dependencies, verify license compatibility. Lindera uses the MIT license.

## Feature Flags

Use `#[cfg(feature = "train")]` for conditional compilation of training-related code. See [Feature Flags](./feature_flags.md) for a full list.

## Reporting Issues

When reporting a bug, please include:

- Lindera version (`lindera --version` or check `Cargo.toml`)
- Rust version (`rustc --version`)
- Operating system
- Steps to reproduce the issue
- Expected and actual behavior
