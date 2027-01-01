LINDERA_VERSION ?= $(shell cargo metadata --no-deps --format-version=1 | jq -r '.packages[] | select(.name=="lindera") | .version')

USER_AGENT ?= $(shell curl --version | head -n1 | awk '{print $1"/"$2}')
USER ?= $(shell whoami)
HOSTNAME ?= $(shell hostname)

# ── Python venv ─────────────────────────────────────────────────────────────
PYTHON_VENV_DIR := lindera-python/.venv
PYTHON          := $(PYTHON_VENV_DIR)/bin/python
PIP             := $(PYTHON_VENV_DIR)/bin/pip
MATURIN         := $(PYTHON_VENV_DIR)/bin/maturin
PYTEST          := $(PYTHON_VENV_DIR)/bin/pytest
RUFF            := $(PYTHON_VENV_DIR)/bin/ruff

# ── WASM ────────────────────────────────────────────────────────────────────
WASM_FEATURES = embed-ipadic,dependency

# ── Node.js ─────────────────────────────────────────────────────────────────
# Dictionaries embedded in the Node.js test build, so the dictionary-backed
# tests run instead of being skipped (#1066), and `test-hooks`, which exports
# the function that tests/test_panic.js makes panic (#1314); a release build
# never enables it. memcheck builds with the same features, so it does not
# switch the addon to a different build.
NODEJS_TEST_FEATURES = embed-ipadic,embed-ko-dic,test-hooks,dependency

# ── Node.js that exits ──────────────────────────────────────────────────────
# What a Node.js process that ends with process.exit() is run with, here:
# the tests of lindera-wasm, where wasm-bindgen-test-runner ends that way,
# and the memcheck scripts. process.exit() joins the worker threads of V8
# without a garbage collection, and a worker that compiles baseline code
# (concurrent Sparkplug, which Node.js 24 has on by default) can be waiting
# for the main thread to collect garbage: the process then never exits
# (nodejs/node#64274, #67596). In the CI it happened in 2 of 7 runs of
# `Test lindera-wasm`, after the tests had passed (#1486). Without the
# compiler in the background, no worker waits there. The fix in Node.js is
# nodejs/node#66171, which no release of Node.js 24 has yet (24.22.3 does
# not): take this out when the Node.js of the runners has it.
NODE_EXIT_OPTIONS = --no-concurrent-sparkplug

# ── memcheck ────────────────────────────────────────────────────────────────
# How the memcheck targets run node: with --expose-gc, so the scripts can
# force a GC between iterations, and with MallocLargeCache=0, which macOS's
# malloc reads. Without it, macOS keeps freed large blocks resident, RSS
# counts them, and the Node.js check fails with no leak (#1355). glibc does
# not read the variable. scripts/benchmarks/memcheck_common.mjs refuses to
# measure on macOS without it. NODE_EXIT_OPTIONS, because the scripts end
# with process.exit().
MEMCHECK_NODE = MallocLargeCache=0 node --expose-gc $(NODE_EXIT_OPTIONS)

# Run a cargo command with RbConfig values exported, as the Ruby binding build
# expects (used by lint, test and check-docs for lindera-ruby).
CARGO_TEST_WITH_RBCONFIG = ruby -rrbconfig -e 'RbConfig::CONFIG.each { |k, v| ENV["RBCONFIG_\#{k.upcase}"] = v }; exec(*ARGV)' --

# ── Language-side linters ───────────────────────────────────────────────────
# The versions of the linters and formatters that lint-lindera-<binding> and
# format-lindera-<binding> run on the bindings' Python, JavaScript, Ruby and PHP
# code, and lint-scripts and format-scripts on the scripts outside the crates,
# locally and in CI (#1178, #1251). They are pinned because a new release can
# enable new rules, which would fail CI on unchanged code: update a version
# together with the fixes the new release asks for. Dependabot does not see the
# two below, so they are updated by hand. rubocop is pinned in
# lindera-ruby/Gemfile and php-cs-fixer in composer.json, where Dependabot
# proposes the updates.
RUFF_VERSION     = 0.17.1
PRETTIER_VERSION = 3.9.10

# prettier reads the .gitignore of the directory it runs in, not the nested
# ones, so the targets run it from the binding's directory (lindera-wasm's
# .gitignore leaves out the example's build output).
PRETTIER = npx --yes prettier@$(PRETTIER_VERSION)

# The Ruby files lint-lindera-ruby and format-lindera-ruby check, relative to
# lindera-ruby/. Listed rather than the whole directory, which would also check
# the copies of these files that `rake build` stages in pkg/.
RUBOCOP_PATHS = Gemfile Rakefile lindera.gemspec extconf.rb test/ examples/ lib/

# ── C API (lindera-c) ───────────────────────────────────────────────────────
# The versions of cbindgen, which makes the header of lindera-c
# (lindera-c/include/lindera.h) from its sources, and of cargo-c, which builds
# the library and installs it under the names a user gets, for the C tests and
# for the archives of a release. They are pinned because another version of
# cbindgen can make another header from the same sources, which
# check-header-lindera-c would report as a stale file: update a version
# together with the header it makes. Dependabot does not see them.
CBINDGEN_VERSION = 0.29.4
CARGO_C_VERSION  = 0.10.28

# The SHA-256 of the prebuilt cargo-c of CARGO_C_VERSION, from its release on
# GitHub (https://github.com/lu-zero/cargo-c/releases), which the CI installs
# on the runners it has one for (.github/actions/setup-lindera-c-tools): update
# them with the version. Intel Macs build cargo-c from source, as the release
# has an arm64 build for macOS alone.
CARGO_C_SHA256_X86_64_LINUX   = debde8114216946e3f48cd8ec0c92e79734ec728baacd73e99d2889b56f18b3b
CARGO_C_SHA256_AARCH64_LINUX  = 8a04c74e5e430a8d508142cdbe6174583b9f268f16904484484d75bbffcb01c0
CARGO_C_SHA256_AARCH64_MACOS  = 6fe6bafcf55d357eed1afa7c2114a793d264993898f60d46e4bef4558b2b2ed4
CARGO_C_SHA256_X86_64_WINDOWS = f06f3236d0cf8f8e526fbd0b2d57824890cf8a2e2da8bf01d069d06eb6132546

# The version of cargo-ndk, which builds the crate lindera-java for Android
# (lindera-android/build.gradle.kts calls it).
# .github/actions/setup-lindera-android reads it from here.
CARGO_NDK_VERSION = 4.1.2

# The features lindera-c is built with for its tests (the Rust unit tests,
# clippy and the C tests): the dictionary the tests tokenize with, and
# `test-hooks`, which adds the functions the tests alone call.
LINDERA_C_TEST_FEATURES = embed-ipadic,train,dependency,test-hooks

# The features the JNI library of lindera-java is built with for its tests
# (the Rust unit tests, clippy, and the tests in Java and Kotlin), for the
# same reasons.
LINDERA_JAVA_TEST_FEATURES = embed-ipadic,train,dependency,test-hooks

# Where cargo-c builds lindera-c: a directory of its own, because cargo-c
# gives the crate the name `lindera` there (see lindera-c/Cargo.toml).
LINDERA_C_TARGET_DIR = target/capi

# ── Per-crate configuration ───────────────────────────────────────────────────
#
# Crates driven by plain cargo commands are handled by the pattern rules below
# (clean-%, format-%, lint-%, test-%, build-%). The language bindings need extra
# tooling, so they keep explicit targets, which override the matching pattern.
#
# `make <verb>` (format/lint/test/build) runs the verb for every crate in
# dependency order. `make clean` runs `cargo clean` once and then the binding
# cleanups (see the Clean section).

# Crates whose verbs are plain cargo invocations.
CARGO_CRATES := lindera-crf lindera-dictionary lindera-trainer lindera-ipadic \
	lindera-ipadic-neologd lindera-unidic lindera-unidic-cwj lindera-unidic-csj \
	lindera-sudachidict lindera-jumandic lindera-ko-dic lindera-cc-cedict lindera-jieba \
	lindera-segmenter lindera-analysis lindera lindera-dependency \
	lindera-binding lindera-cli

# Language bindings with bespoke tooling (explicit targets below).
BINDING_CRATES := lindera-c lindera-java lindera-python lindera-nodejs lindera-ruby lindera-php lindera-wasm

# All crates, in the order the aggregate targets should visit them.
ALL_CRATES := $(CARGO_CRATES) $(BINDING_CRATES)

# Per-crate cargo features, used by lint/test/build unless a per-target
# override (TEST_FEATURES_* / BUILD_FEATURES_*) is set. Crates without an entry
# are built with no extra features. With the TEST_FEATURES_* overrides below,
# they match the main feature combination CI tests and lints each crate with
# (regression.yml).
FEATURES_lindera-dictionary     := --features build_rs
FEATURES_lindera-ipadic         := --features embed-ipadic
FEATURES_lindera-ipadic-neologd := --features embed-ipadic-neologd
FEATURES_lindera-unidic         := --features embed-unidic
FEATURES_lindera-unidic-cwj     := --features embed-unidic-cwj
FEATURES_lindera-unidic-csj     := --features embed-unidic-csj
FEATURES_lindera-sudachidict    := --features embed-sudachidict
FEATURES_lindera-jumandic       := --features embed-jumandic
FEATURES_lindera-ko-dic         := --features embed-ko-dic
FEATURES_lindera-cc-cedict      := --features embed-cc-cedict
FEATURES_lindera-jieba          := --features embed-jieba
FEATURES_lindera-segmenter      := --features embed-ipadic,embed-ko-dic,train
FEATURES_lindera                := --features embed-ipadic,embed-ko-dic,train
FEATURES_lindera-analysis       := --features embed-ipadic,embed-ko-dic
FEATURES_lindera-cli            := --features train
FEATURES_lindera-dependency     := --features train

# Per-target feature overrides (where test/build differ). Lint uses the test
# features, as it lints the test code too (see test_features).
# `dependency` is the token filter japanese_dependency (#1438). The tests of
# lindera keep to the build without it, where the filter is refused by name.
# `embed-dependency-<dictionary>` and `embed-model-<dictionary>` embed a
# model of lindera-dependency (#1440, #1441), which the test and lint
# targets take from the small models of the tests (see below).
TEST_FEATURES_lindera-analysis  := --features embed-ipadic,embed-ko-dic,embed-dependency-ipadic,embed-dependency-unidic,embed-dependency-unidic-cwj,embed-dependency-unidic-csj
TEST_FEATURES_lindera-dependency := --features train,embed-model-ipadic,embed-model-unidic,embed-model-unidic-cwj,embed-model-unidic-csj
TEST_FEATURES_lindera-cli       := --features train,embed-ipadic,dependency
# lindera-binding's dictionary features exist only for its tests and benches,
# so build-lindera-binding keeps building without embedded dictionaries.
# `train` is for the training the C API calls (trainer.rs).
TEST_FEATURES_lindera-binding   := --features embed-ipadic,embed-ko-dic,dependency,train
BUILD_FEATURES_lindera-segmenter := --features train
BUILD_FEATURES_lindera          := --features train

# The features the tests of crate $(1) are built with: TEST_FEATURES_$(1) when
# set, else FEATURES_$(1). lint-% uses them too, because clippy lints the test
# code (`--all-targets`), as CI does with the features it tests each crate with.
test_features = $(if $(TEST_FEATURES_$(1)),$(TEST_FEATURES_$(1)),$(FEATURES_$(1)))

# What a test build that embeds a model of lindera-dependency embeds: the
# repository has no pin of a published model (#1440). Only the test and
# lint targets get it, so that no other build embeds this model by
# accident.
test-% lint-%: export LINDERA_BUILD_DEPENDENCY_MODEL_IPADIC_FILE ?= $(CURDIR)/resources/dependency/test_model_ipadic.bin
test-% lint-%: export LINDERA_BUILD_DEPENDENCY_MODEL_UNIDIC_FILE ?= $(CURDIR)/resources/dependency/test_model_unidic.bin
test-% lint-%: export LINDERA_BUILD_DEPENDENCY_MODEL_UNIDIC_CWJ_FILE ?= $(CURDIR)/resources/dependency/test_model_unidic-cwj.bin
test-% lint-%: export LINDERA_BUILD_DEPENDENCY_MODEL_UNIDIC_CSJ_FILE ?= $(CURDIR)/resources/dependency/test_model_unidic-csj.bin

.DEFAULT_GOAL := help

help: ## Show help
	@echo "Available targets:"
	@grep -E '^[a-zA-Z0-9_-]+:.*?## .*$$' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*?## "}; {printf "  %-30s %s\n", $$1, $$2}'
	@echo ""
	@echo "Per-crate targets (cargo crates): {clean,format,lint,test,build}-<crate>"
	@echo "  crates: $(CARGO_CRATES)"

# ── Python venv setup ───────────────────────────────────────────────────────

$(PYTHON_VENV_DIR):
	python3 -m venv $(PYTHON_VENV_DIR)
	$(PIP) install --quiet --upgrade pip

setup-venv: $(PYTHON_VENV_DIR) ## Create lindera-python venv and install maturin and pytest
	$(PIP) install --quiet maturin pytest

setup-ruff: $(PYTHON_VENV_DIR) ## Install the pinned ruff into the lindera-python venv
	$(PIP) install --quiet ruff==$(RUFF_VERSION)

clean-venv: ## Remove the lindera-python venv
	rm -rf $(PYTHON_VENV_DIR)

# ── Clean ───────────────────────────────────────────────────────────────────

clean-%:
	cargo clean -p $*

# The JNI library of lindera-java is in the target directory of the workspace,
# and Maven builds in lindera-java/target.
clean-lindera-java: ## Clean lindera-java build artifacts (the JNI library and Maven's target)
	cargo clean -p lindera-java
	rm -rf lindera-java/target

# The native libraries are in the target directory of the workspace.
clean-lindera-android: ## Clean lindera-android build artifacts (the Gradle builds, and the files of a release)
	rm -rf lindera-android/build lindera-android/example/build lindera-android/example-test/build
	rm -rf lindera-android/.gradle lindera-android/.kotlin target/android-packages

clean-lindera-python: ## Clean lindera-python build artifacts
	rm -rf lindera-python/target
	rm -rf lindera-python/dist
	rm -rf lindera-python/__pycache__
	rm -rf lindera-python/tests/__pycache__
	rm -rf lindera-python/.pytest_cache

clean-lindera-nodejs: ## Clean lindera-nodejs build artifacts
	rm -rf lindera-nodejs/node_modules
	rm -rf lindera-nodejs/npm
	rm -f lindera-nodejs/*.node
	rm -f lindera-nodejs/package-lock.json

clean-lindera-ruby: ## Clean lindera-ruby build artifacts
	rm -rf lindera-ruby/tmp
	rm -rf lindera-ruby/pkg
	rm -f lindera-ruby/lib/lindera/lindera_ruby.so
	rm -f lindera-ruby/Gemfile.lock

# Files that phpize / configure / make leave inside lindera-php/ (the build
# path PIE uses). Listed by name because `phpize --clean` also deletes
# tests/*.php, which would remove the PHPUnit suite. Keep in sync with
# lindera-php/.gitignore.
PHPIZE_ARTIFACTS = build modules autom4te.cache .libs configure configure.ac \
	config.h config.h.in config.h.in~ config.log config.nice config.status \
	config.cache Makefile Makefile.fragments Makefile.objects libtool \
	run-tests.php tmp-php.ini

# composer.json lives at the repository root (Packagist reads it there), so
# Composer's output lands at the root too.
clean-lindera-php: ## Clean lindera-php build artifacts
	rm -rf vendor composer.lock .tmp/pie-stage
	cd lindera-php && rm -rf $(PHPIZE_ARTIFACTS) *.lo *.la .phpunit.cache .phpunit.result.cache

clean-lindera-wasm: ## Clean lindera-wasm build artifacts
	rm -rf lindera-wasm/pkg
	rm -rf lindera-wasm/example/dist
	rm -rf lindera-wasm/example/node_modules
	rm -f lindera-wasm/example/package-lock.json
	rm -f lindera-wasm/example/temp.json

# `cargo clean -p` keeps third-party dependencies and every profile/target
# directory except the host dev one, so the aggregate target removes the whole
# target directory instead and then runs the binding-specific cleanups.
clean: ## Clean all build artifacts (removes the whole target directory)
	cargo clean
	$(foreach c,$(BINDING_CRATES),make clean-$(c) &&) true

# ── Format ──────────────────────────────────────────────────────────────────

format-%:
	cargo fmt -p $*

format-lindera-c: ## Format lindera-c (the Rust sources)
	cargo fmt -p lindera-c

format-lindera-java: ## Format lindera-java (the Rust sources, and the Java sources with google-java-format)
	cargo fmt -p lindera-java
	scripts/fetch_maven.sh
	cd lindera-java && ./mvnw -B -ntp -q spotless:apply

format-lindera-android: ## Format lindera-android (the Java and Kotlin sources and the Gradle files, with Spotless)
	lindera-android/gradlew -p lindera-android --console=plain spotlessApply

format-lindera-go: ## Format lindera-go (gofmt)
	gofmt -w lindera-go

format-lindera-dotnet: ## Format lindera-dotnet (dotnet format)
	DOTNET_CLI_TELEMETRY_OPTOUT=1 dotnet format lindera-dotnet/Lindera.slnx

format-lindera-python: setup-ruff ## Format lindera-python
	cargo fmt -p lindera-python
	$(RUFF) format lindera-python/tests/ lindera-python/examples/
	$(RUFF) check --fix lindera-python/tests/ lindera-python/examples/

format-lindera-nodejs: ## Format lindera-nodejs
	cargo fmt -p lindera-nodejs
	cd lindera-nodejs && $(PRETTIER) --write tests/ examples/ types-check/

format-lindera-ruby: ## Format lindera-ruby
	cargo fmt -p lindera-ruby
	cd lindera-ruby && bundle install --quiet && bundle exec rubocop -a $(RUBOCOP_PATHS)

format-lindera-php: ## Format lindera-php
	cargo fmt -p lindera-php
	composer install --quiet --no-interaction
	vendor/bin/php-cs-fixer fix --config=lindera-php/.php-cs-fixer.dist.php

format-lindera-wasm: ## Format lindera-wasm
	cargo fmt -p lindera-wasm
	cd lindera-wasm && $(PRETTIER) --write js/ example/ types-check/

format: ## Format all crates and the scripts outside them
	$(foreach c,$(ALL_CRATES),make format-$(c) &&) make format-scripts

# ── Lint ────────────────────────────────────────────────────────────────────

lint-%:
	cargo clippy -p $* $(call test_features,$*) --all-targets -- -D warnings

# The second line is the build without any feature, whose unit tests
# test-lindera-c runs.
lint-lindera-c: ## Lint lindera-c
	cargo clippy -p lindera-c --features $(LINDERA_C_TEST_FEATURES) --all-targets -- -D warnings
	cargo clippy -p lindera-c --no-default-features --all-targets -- -D warnings

# The JNI layer with the features of the tests (test-hooks among them, so that
# clippy lints the hooks) and without any feature, then the format of the
# Java sources. javac, with the warnings as errors, runs in the build of the
# tests (test-lindera-java).
lint-lindera-java: ## Lint lindera-java (clippy, and the format of the Java sources)
	cargo clippy -p lindera-java --features $(LINDERA_JAVA_TEST_FEATURES) --all-targets -- -D warnings
	cargo clippy -p lindera-java --no-default-features --all-targets -- -D warnings
	scripts/fetch_maven.sh
	cd lindera-java && ./mvnw -B -ntp -q spotless:check

# Android lint, whose warnings fail the build, says when the sources of
# lindera-java use what the oldest Android the library supports does not have.
# Needs the Android SDK (ANDROID_HOME).
lint-lindera-android: ## Lint lindera-android (Android lint, and the format of the sources)
	lindera-android/gradlew -p lindera-android --console=plain spotlessCheck lintRelease :example:lintRelease

# The format alone: `go vet` needs the header of the library, so it runs with
# the tests (test-lindera-go), which install it.
lint-lindera-go: ## Lint lindera-go (gofmt)
	@unformatted="$$(gofmt -l lindera-go)"; \
	if [ -n "$$unformatted" ]; then \
		echo "error: gofmt would change these files (make format-lindera-go):" >&2; \
		echo "$$unformatted" >&2; \
		exit 1; \
	fi

# The format and the style of lindera-dotnet. The analyzers (with the
# warnings as errors) run in the build of the tests (test-lindera-dotnet).
lint-lindera-dotnet: ## Lint lindera-dotnet (dotnet format --verify-no-changes)
	DOTNET_CLI_TELEMETRY_OPTOUT=1 dotnet format lindera-dotnet/Lindera.slnx --verify-no-changes

lint-lindera-python: setup-ruff ## Lint lindera-python
	cargo clippy -p lindera-python --all-targets -- -D warnings
	$(RUFF) format --check lindera-python/tests/ lindera-python/examples/
	$(RUFF) check lindera-python/tests/ lindera-python/examples/

# `test-hooks` adds the test-only exports, so that clippy lints them too.
lint-lindera-nodejs: ## Lint lindera-nodejs
	cargo clippy -p lindera-nodejs --all-targets --features test-hooks -- -D warnings
	cd lindera-nodejs && $(PRETTIER) --check tests/ examples/ types-check/

lint-lindera-ruby: ## Lint lindera-ruby
	$(CARGO_TEST_WITH_RBCONFIG) cargo clippy -p lindera-ruby --all-targets -- -D warnings
	cd lindera-ruby && bundle install --quiet && bundle exec rubocop $(RUBOCOP_PATHS)

lint-lindera-php: ## Lint lindera-php
	cargo clippy -p lindera-php --all-targets -- -D warnings
	composer install --quiet --no-interaction
	vendor/bin/php-cs-fixer fix --dry-run --diff --config=lindera-php/.php-cs-fixer.dist.php

lint-lindera-wasm: ## Lint lindera-wasm (wasm32 target)
	cargo clippy -p lindera-wasm --target wasm32-unknown-unknown --all-targets --features=$(WASM_FEATURES) -- -D warnings
	cd lindera-wasm && $(PRETTIER) --check js/ example/ types-check/ tests/

lint: ## Lint all crates and the scripts outside them
	$(foreach c,$(ALL_CRATES),make lint-$(c) &&) make lint-scripts

# ── Scripts outside the crates ──────────────────────────────────────────────

# The benchmark harness, which the bindings share, and the JavaScript the docs
# load belong to no binding, so the binding targets above do not lint them
# (#1251). Each file is checked with the rules of the binding written in its
# language: the ruff configuration in lindera-python, RuboCop's in lindera-ruby
# and PHP CS Fixer's in lindera-php (given explicitly, as none of them is found
# from scripts/). CI runs lint-scripts in the "Lint scripts" job.
SCRIPTS_DIR = scripts/benchmarks/
# The measurement scripts of lindera-dependency are Python and shell; ruff
# checks the Python as it checks the benchmark harness (#1423), and the script
# that lists the mentions of a version after a bump (#1498).
PYTHON_SCRIPTS = $(SCRIPTS_DIR) scripts/dependency/ scripts/version_mentions.py
DOCS_JS     = docs/mermaid-init.js docs/ja/mermaid-init.js

format-scripts: setup-ruff ## Format the scripts outside the crates
	$(RUFF) format --config lindera-python/pyproject.toml $(PYTHON_SCRIPTS)
	$(RUFF) check --fix --config lindera-python/pyproject.toml $(PYTHON_SCRIPTS)
	$(PRETTIER) --write $(SCRIPTS_DIR) $(DOCS_JS)
	cd lindera-ruby && bundle install --quiet && bundle exec rubocop -a --config .rubocop.yml ../$(SCRIPTS_DIR)
	composer install --quiet --no-interaction
	vendor/bin/php-cs-fixer fix --config=lindera-php/.php-cs-fixer.dist.php $(SCRIPTS_DIR)

lint-scripts: setup-ruff ## Lint the scripts outside the crates
	$(RUFF) format --check --config lindera-python/pyproject.toml $(PYTHON_SCRIPTS)
	$(RUFF) check --config lindera-python/pyproject.toml $(PYTHON_SCRIPTS)
	$(PRETTIER) --check $(SCRIPTS_DIR) $(DOCS_JS)
	cd lindera-ruby && bundle install --quiet && bundle exec rubocop --config .rubocop.yml ../$(SCRIPTS_DIR)
	composer install --quiet --no-interaction
	vendor/bin/php-cs-fixer fix --dry-run --diff --config=lindera-php/.php-cs-fixer.dist.php $(SCRIPTS_DIR)

# ── Docs ────────────────────────────────────────────────────────────────────

# rustdoc for the cargo crates with warnings as errors, as CI runs it (#1123).
# The libraries are documented twice, because neither pass sees what the other
# does: the first documents public items only, as docs.rs publishes them, where
# a public item linking to a private one warns
# (`rustdoc::private_intra_doc_links`); the second adds private items, whose doc
# comments the first pass does not read. The binaries (lindera-cli's, where all
# of the CLI's code lives) get a pass of their own: cargo documents a binary's
# private items by default, and the binary is named `lindera` like the facade,
# so documenting both in one run would collide. All features, so feature-gated
# items are checked too. `DOCS_RS=1` makes the dictionary build scripts
# generate dummy dictionaries instead of downloading all seven. The separate
# target directory keeps those dummies, and the rebuild of the real
# dictionaries after them, out of `target/`. The build scripts ignore
# LINDERA_BUILD_DICTIONARY_CACHE_DIR under `DOCS_RS`, so the dummies do not
# land in a shared cache either (#1157). After the first pass, the page of
# `lindera::dictionary::core` must exist: the low-level modules that
# `lindera::dictionary` re-exports have pages of their own (#1415). The check
# comes before the binaries' pass, which replaces `doc/lindera`.
CHECK_DOCS_TARGET_DIR ?= target/check-docs
CHECK_DOCS = DOCS_RS=1 RUSTDOCFLAGS="-D warnings" \
	cargo doc --no-deps --all-features --target-dir $(CHECK_DOCS_TARGET_DIR) \
	$(addprefix -p ,$(CARGO_CRATES))

check-docs: ## Check rustdoc warnings in the cargo crates (public and private items), as CI does
	$(CHECK_DOCS) --lib
	test -f $(CHECK_DOCS_TARGET_DIR)/doc/lindera/dictionary/core/index.html
	$(CHECK_DOCS) --lib --document-private-items
	$(CHECK_DOCS) --bins

check-memmap2: ## Check that memmap2 is linked only into the builds with the mmap feature, as CI does
	scripts/check_memmap2.sh

check-lindera-dependency: ## Check that lindera-dependency builds for wasm32, needs no tokenizer or dictionary, is a library that depends on no tokenizer with any feature, and is linked by the libraries behind the dependency feature only and by the command and the bindings by default, as CI does
	scripts/check_dependency_crate.sh

# The language bindings are left out of check-docs because building each one
# needs its language's toolchain, so each gets a target of its own, which that
# binding's CI job runs (#1156). The same two passes as the libraries above.
# Default features, as they already enable every feature that adds or removes
# an item (`train`; the `embed-*` features only choose the embedded
# dictionaries), plus lindera-nodejs's `test-hooks`, which adds its test-only
# exports. No dictionary is built, so neither DOCS_RS nor a separate
# target directory is needed. `env` lets the command follow the RbConfig
# wrapper for lindera-ruby.
CHECK_DOCS_BINDING = env RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --lib

check-docs-lindera-c: ## Check rustdoc warnings in lindera-c (public and private items)
	$(CHECK_DOCS_BINDING) -p lindera-c --features test-hooks
	$(CHECK_DOCS_BINDING) -p lindera-c --features test-hooks --document-private-items

# The rustdoc of the JNI layer, then the Javadoc of the Java library, whose
# warnings fail the build.
check-docs-lindera-java: ## Check rustdoc warnings in lindera-java (public and private items) and its Javadoc
	$(CHECK_DOCS_BINDING) -p lindera-java --features test-hooks
	$(CHECK_DOCS_BINDING) -p lindera-java --features test-hooks --document-private-items
	scripts/fetch_maven.sh
	cd lindera-java && ./mvnw -B -ntp -q javadoc:javadoc

check-docs-lindera-android: ## Check the Javadoc of lindera-android (needs the Android SDK)
	lindera-android/gradlew -p lindera-android --console=plain javadoc

check-docs-lindera-python: ## Check rustdoc warnings in lindera-python (public and private items)
	$(CHECK_DOCS_BINDING) -p lindera-python
	$(CHECK_DOCS_BINDING) -p lindera-python --document-private-items

check-docs-lindera-nodejs: ## Check rustdoc warnings in lindera-nodejs (public and private items)
	$(CHECK_DOCS_BINDING) -p lindera-nodejs --features test-hooks
	$(CHECK_DOCS_BINDING) -p lindera-nodejs --features test-hooks --document-private-items

check-docs-lindera-ruby: ## Check rustdoc warnings in lindera-ruby (public and private items)
	$(CARGO_TEST_WITH_RBCONFIG) $(CHECK_DOCS_BINDING) -p lindera-ruby
	$(CARGO_TEST_WITH_RBCONFIG) $(CHECK_DOCS_BINDING) -p lindera-ruby --document-private-items

check-docs-lindera-php: ## Check rustdoc warnings in lindera-php (public and private items)
	$(CHECK_DOCS_BINDING) -p lindera-php
	$(CHECK_DOCS_BINDING) -p lindera-php --document-private-items

check-docs-lindera-wasm: ## Check rustdoc warnings in lindera-wasm (public and private items, wasm32 target)
	$(CHECK_DOCS_BINDING) -p lindera-wasm --target wasm32-unknown-unknown
	$(CHECK_DOCS_BINDING) -p lindera-wasm --target wasm32-unknown-unknown --document-private-items

# ── Test ────────────────────────────────────────────────────────────────────

test-%:
	cargo test -p $* $(call test_features,$*)

setup-lindera-c-tools: ## Install cbindgen and cargo-c at the pinned versions (cargo install)
	cbindgen --version 2>/dev/null | grep -qx 'cbindgen $(CBINDGEN_VERSION)' || cargo install --locked cbindgen --version $(CBINDGEN_VERSION)
	cargo cinstall --version 2>/dev/null | grep -q '^cargo-c $(CARGO_C_VERSION)+' || cargo install --locked cargo-c --version $(CARGO_C_VERSION)

# cbindgen must be the pinned version: the header is compared byte for byte.
check-cbindgen-version:
	@cbindgen --version 2>/dev/null | grep -qx 'cbindgen $(CBINDGEN_VERSION)' || { echo "error: cbindgen $(CBINDGEN_VERSION) is needed (make setup-lindera-c-tools); found: $$(cbindgen --version 2>&1)" >&2; exit 1; }

header-lindera-c: check-cbindgen-version ## Make lindera-c/include/lindera.h from the sources (cbindgen)
	cbindgen --quiet --config lindera-c/cbindgen.toml --crate lindera-c --output lindera-c/include/lindera.h lindera-c

check-header-lindera-c: check-cbindgen-version ## Check that lindera-c/include/lindera.h is what cbindgen makes from the sources, as CI does
	cbindgen --quiet --verify --config lindera-c/cbindgen.toml --crate lindera-c --output lindera-c/include/lindera.h lindera-c

# The C tests need cargo-c, CMake and a C and C++ compiler. On Linux they run
# a second time with AddressSanitizer and UndefinedBehaviorSanitizer.
#
# The unit tests run a second time without any feature: the library has the
# same functions in every build, and those of a feature it was built without
# (the training) fail with a status of their own.
test-lindera-c: ## Test lindera-c (Rust unit tests + C tests against the installed library)
	cargo test -p lindera-c --features $(LINDERA_C_TEST_FEATURES)
	cargo test -p lindera-c --no-default-features --lib
	LINDERA_C_TEST_FEATURES=$(LINDERA_C_TEST_FEATURES) LINDERA_C_SANITIZE=$(if $(filter Linux,$(shell uname -s)),1,0) scripts/test_lindera_c.sh

# The C tests once more under Valgrind, which finds what the sanitizers of
# test-lindera-c do not see inside the library (it is not instrumented
# there). The periodic CI runs it.
memcheck-lindera-c: ## Run the C tests of lindera-c under Valgrind (needs Valgrind)
	LINDERA_C_TEST_FEATURES=$(LINDERA_C_TEST_FEATURES) LINDERA_C_VALGRIND=1 scripts/test_lindera_c.sh

# The unit tests of lindera-c that touch no file and no dictionary, under
# Miri: the parts of the tokens of a text, the packing of a result into its
# arrays, the strings, the files in memory, the guards, the
# errors, the modes, the filters, the schema, the metadata and the settings of
# a training (the tests that read a file are ignored under Miri). The periodic
# CI runs it.
MIRI_TESTS_lindera-c = part:: result:: string:: file:: guard:: error:: mode:: character_filter:: token_filter:: schema:: metadata:: trainer:: dependency_trainer::

miri-lindera-c: ## Run the unit tests of lindera-c that need no file under Miri (needs nightly with miri)
	cargo +nightly miri test -p lindera-c --lib -- $(MIRI_TESTS_lindera-c)

# The tests of the Go binding, against the library of lindera-c as cargo-c
# installs it, built with the features of the C tests: `go vet`, the tests
# under the race detector, with the checks of cgo, and with the shared
# library, then the example built from a module of its own
# (scripts/test_lindera_go.sh). Needs Go and cargo-c. The binding is not a
# cargo crate: the targets that run over the crates (format, lint, test) do
# not have it.
test-lindera-go: ## Test lindera-go (go vet + go test against the installed library of lindera-c)
	LINDERA_C_TEST_FEATURES=$(LINDERA_C_TEST_FEATURES) scripts/test_lindera_go.sh

# The tests of the .NET binding, against the library of lindera-c as
# cargo-c installs it, built with the features of the C tests: the build with
# the warnings as errors, the tests, then the package made with that library
# and added by a project of its own (scripts/test_lindera_dotnet.sh). Needs
# the .NET SDK 10 and cargo-c. The binding is not a cargo crate: the targets
# that run over the crates do not have it.
test-lindera-dotnet: ## Test lindera-dotnet (the build, the tests and the package, against the installed library of lindera-c)
	LINDERA_C_TEST_FEATURES=$(LINDERA_C_TEST_FEATURES) scripts/test_lindera_dotnet.sh

# The tests of the Java binding: the unit tests of the JNI layer, then the
# tests in Java and in Kotlin with the JNI library built with the features of
# the tests, then a jar with that library, which a project of its own adds
# (scripts/test_lindera_java.sh). Needs Java 21 or later; the Maven Wrapper
# fetches Maven.
test-lindera-java: ## Test lindera-java (the JNI layer, the tests in Java and Kotlin, and the jar)
	LINDERA_JAVA_TEST_FEATURES=$(LINDERA_JAVA_TEST_FEATURES) scripts/test_lindera_java.sh

# The tests of the Android library and of its example, on the devices and the
# emulators that adb lists, and the AAR of a release
# (scripts/test_lindera_android.sh, which says what it needs).
test-lindera-android: ## Test lindera-android (on the connected devices and emulators, and the AAR)
	scripts/test_lindera_android.sh

test-lindera-python: setup-venv ## Test lindera-python (Rust unit tests + Python pytest)
	cargo test -p lindera-python --lib
	cd lindera-python && VIRTUAL_ENV=$(abspath $(PYTHON_VENV_DIR)) $(abspath $(MATURIN)) develop --quiet --features=embed-ipadic,train,dependency && $(abspath $(PYTEST)) tests/ -v

test-lindera-nodejs: ## Test lindera-nodejs (Rust unit tests + Node.js test + generated type check)
	cargo test -p lindera-nodejs --lib
	cd lindera-nodejs && npm install --quiet && npx napi build --platform -p lindera-nodejs --features $(NODEJS_TEST_FEATURES) && npm test && npm run test:types

memcheck-lindera-nodejs: ## Check lindera-nodejs releases token memory in synchronous loops
	cd lindera-nodejs && npm install --quiet && npx napi build --platform -p lindera-nodejs --features $(NODEJS_TEST_FEATURES)
	$(MEMCHECK_NODE) scripts/benchmarks/memcheck_nodejs.mjs

memcheck-lindera-wasm: ## Check lindera-wasm releases token memory in synchronous loops
	cd lindera-wasm && wasm-pack build --target nodejs --features=$(WASM_FEATURES) --out-dir pkg-node
	$(MEMCHECK_NODE) scripts/benchmarks/memcheck_wasm.mjs

# The small dictionary that the JavaScript tests of lindera-wasm load from the
# contents of its files (#1751). They cannot build it: WebAssembly has no file
# system.
WASM_TEST_DICTIONARY = target/lindera-wasm-test-dictionary

# The TypeScript version is kept in step with lindera-nodejs/package-lock.json.
types-check-lindera-wasm: ## Type-check the TypeScript declarations wasm-pack generates for lindera-wasm, and test the module as JavaScript loads it
	cd lindera-wasm && wasm-pack build --target nodejs --features=$(WASM_FEATURES) --out-dir pkg-node
	cd lindera-wasm && npx --yes -p typescript@7.0.2 tsc --noEmit --project types-check/tsconfig.json
	cd lindera-wasm && npx --yes -p typescript@7.0.2 tsc --noEmit --project types-check/tsconfig.opfs.json
	cargo run --quiet -p lindera-cli --no-default-features -- dictionary build \
		--src resources/connection_id_mapping/source --dest $(WASM_TEST_DICTIONARY) \
		--metadata resources/connection_id_mapping/metadata.json \
		--context-id-freq resources/connection_id_mapping/context_id_freq.txt
	LINDERA_WASM_TEST_DICTIONARY="$(CURDIR)/$(WASM_TEST_DICTIONARY)" node --test lindera-wasm/tests/test_*.mjs

test-lindera-ruby: ## Test lindera-ruby (Rust unit tests + minitest)
	$(CARGO_TEST_WITH_RBCONFIG) cargo test -p lindera-ruby --lib
	cd lindera-ruby && bundle install --quiet && LINDERA_FEATURES="embed-ipadic,train,dependency" bundle exec rake compile && bundle exec rake test

# Installs the source gem with `gem install` in a clean Ruby container, as a
# user would, and tokenizes with it (lindera-ruby/test/gem/). The lindera
# crates are compiled from this checkout rather than crates.io, so unreleased
# changes are tested too; release.yml runs the same script against crates.io.
RUBY_GEM_TEST_IMAGE ?= ruby:3.3

test-lindera-ruby-gem: package-lindera-ruby ## Test installing the lindera-ruby gem in a clean container (needs Docker)
	docker run --rm -v "$(CURDIR):/src:ro" -e LINDERA_SOURCE_DIR=/src $(RUBY_GEM_TEST_IMAGE) \
		bash /src/lindera-ruby/test/gem/install_and_test.sh --setup /src/lindera-ruby/pkg/lindera-$(LINDERA_VERSION).gem

# The PHPUnit suite loads embedded://ipadic, so the test build embeds IPADIC.
# Embedded dictionaries do not change the PHP API, so the same build also
# serves the stub check (StubsTest) and `make stubs-lindera-php`.
PHP_TEST_FEATURES = embed-ipadic,train,dependency
PHP_TEST_LIB = $$(find target/debug -maxdepth 1 \( -name 'liblindera_php.so' -o -name 'liblindera_php.dylib' \) | head -1)

test-lindera-php: ## Test lindera-php (Rust unit tests + PHPUnit)
	cargo test -p lindera-php --lib
	cargo build -p lindera-php --features $(PHP_TEST_FEATURES)
	composer validate --strict --no-check-publish
	composer install --quiet --no-interaction
	php -d extension=$(PHP_TEST_LIB) vendor/bin/phpunit -c lindera-php/phpunit.xml.dist

# Exercises the build path PIE uses (phpize / configure / make / make install)
# without touching the system: the module is staged under .tmp/ and loaded
# into a php that reads no ini files. The second `make -n` must not mention
# cargo, which proves `sudo make install` after `make` would not rebuild.
test-lindera-php-pie: ## Test lindera-php through the phpize build that PIE runs
	cd lindera-php && rm -rf $(PHPIZE_ARTIFACTS) && \
		phpize && \
		./configure --with-php-config="$$(command -v php-config)" && \
		make && \
		php -n -d extension="$$PWD/modules/lindera.so" -m | grep -qx lindera && \
		{ ! make -n 2>&1 | grep -q cargo; } && \
		make install INSTALL_ROOT="$$PWD/../.tmp/pie-stage" && \
		test -f "$$PWD/../.tmp/pie-stage$$(php-config --extension-dir)/lindera.so" && \
		rm -rf "$$PWD/../.tmp/pie-stage" $(PHPIZE_ARTIFACTS)

# The stub file is generated from the compiled extension so it cannot drift
# from the Rust source; StubsTest fails when it is out of date.
stubs-lindera-php: ## Regenerate lindera-php/stubs/lindera.stubs.php from the built extension
	cargo build -p lindera-php --features $(PHP_TEST_FEATURES)
	php -n -d extension=$(PHP_TEST_LIB) lindera-php/tools/generate-stubs.php > lindera-php/stubs/lindera.stubs.php

test-lindera-wasm: ## Build-test lindera-wasm (wasm32 target)
	cargo test -p lindera-wasm --lib
	cd lindera-wasm && NODE_ARGS=$(NODE_EXIT_OPTIONS) wasm-pack test --node --features=$(WASM_FEATURES)

test: ## Test all crates
	$(foreach c,$(ALL_CRATES),make test-$(c) &&) true

# ── Build ───────────────────────────────────────────────────────────────────

build-%:
	cargo build -p $* --release $(if $(BUILD_FEATURES_$*),$(BUILD_FEATURES_$*),$(FEATURES_$*))

build-lindera-c: ## Build lindera-c (cargo-c, release): the libraries, the header and the pkg-config file
	cargo cbuild --locked --release -p lindera-c --target-dir $(LINDERA_C_TARGET_DIR)

build-lindera-python: setup-venv ## Build lindera-python wheel (release)
	cd lindera-python && VIRTUAL_ENV=$(abspath $(PYTHON_VENV_DIR)) $(abspath $(MATURIN)) build --release --features train

build-lindera-nodejs: ## Build lindera-nodejs (release)
	cd lindera-nodejs && npm install --quiet && npx napi build --platform --release -p lindera-nodejs

build-lindera-ruby: ## Build lindera-ruby (release)
	cd lindera-ruby && bundle install --quiet && LINDERA_FEATURES="embed-ipadic,train" bundle exec rake compile

package-lindera-ruby: ## Build the lindera-ruby source gem into lindera-ruby/pkg/
	cd lindera-ruby && bundle install --quiet && bundle exec rake build

build-lindera-php: ## Build lindera-php (release)
	cargo build -p lindera-php --release --features train

build-lindera-wasm: ## Build lindera-wasm (wasm-pack, --target web)
	cd lindera-wasm && wasm-pack build --release --features=$(WASM_FEATURES) --target=web
	cp lindera-wasm/js/opfs.js lindera-wasm/pkg/
	cp lindera-wasm/js/opfs.d.ts lindera-wasm/pkg/

build: ## Build all crates (release)
	$(foreach c,$(ALL_CRATES),make build-$(c) &&) true

# ── Benchmark ───────────────────────────────────────────────────────────────

bench: ## Run all benchmarks
	@echo "Running all Lindera benchmarks..."
	@$(foreach dict,ipadic ipadic_neologd unidic unidic_cwj unidic_csj sudachidict jumandic ko_dic cc_cedict, \
		echo "Running $(dict) benchmark..."; \
		(cd lindera && cargo bench --bench=bench_$(dict) --features=embed-$(subst _,-,$(dict))) || true; \
		echo "";)
	@echo "All benchmarks completed!"
	@echo "Results are available in target/criterion/"

bench-all: ## Run all benchmarks with CJK dictionaries
	@echo "Running all Lindera benchmarks with CJK dictionaries..."
	(cd lindera && cargo bench --features embed-cjk)
	@echo "All benchmarks completed!"

# ── WASM example ────────────────────────────────────────────────────────────

build-lindera-wasm-example: ## Build the WASM example application (OPFS, no embedded dictionary)
	cd lindera-wasm && wasm-pack build --release --target=web
	cp lindera-wasm/js/opfs.js lindera-wasm/pkg/
	cp lindera-wasm/js/opfs.d.ts lindera-wasm/pkg/
	cd lindera-wasm/example && \
	LINDERA_WASM_VERSION=$$(cargo metadata --no-deps --format-version=1 | jq -r '.packages[] | select(.name=="lindera-wasm") | .version') && \
	jq ".version = \"$$LINDERA_WASM_VERSION\"" ./package.json > ./temp.json && mv ./temp.json ./package.json && \
	npm install && \
	npm run build && \
	cp index.html dist/index.html

run-lindera-wasm-example: ## Run the WASM example application
	cd lindera-wasm/example && npm run start

# ── Tag & Publish ───────────────────────────────────────────────────────────

tag: ## Make a tag for the current version
	git tag v$(LINDERA_VERSION)
	git push origin v$(LINDERA_VERSION)

# Resolve a workspace crate's version from cargo metadata.
crate_version = $(shell cargo metadata --no-deps --format-version=1 | jq -r '.packages[] | select(.name=="$(1)") | .version')

define PUBLISH_CRATE
	@if [ -z "$$(curl -s -XGET -H "User-Agent: $(USER_AGENT) ($(USER)@$(HOSTNAME))" https://crates.io/api/v1/crates/$(1) | jq -r '.versions[].num | select(. == "$(2)")')" ]; then \
		echo "Publishing $(1) v$(2)..."; \
		(cd $(1) && cargo package && cargo publish); \
		sleep 10; \
	else \
		echo "$(1) v$(2) is already published."; \
	fi
endef

# Crates published to crates.io, in dependency order: the crates of the
# `Publish crates` step of release.yml, in its order (the binding crates have
# `publish = false`). The release workflow is what publishes a release: it
# also writes the `prebuilt.json` of each dictionary crate and of
# lindera-dependency, which pins the dictionary archive and the model
# archive of the release, and this target does not. Each call is a
# separate recipe line (the multi-line PUBLISH_CRATE macro cannot be folded
# with foreach).
publish: ## Publish packages to crates.io
	$(call PUBLISH_CRATE,lindera-crf,$(call crate_version,lindera-crf))
	$(call PUBLISH_CRATE,lindera-dictionary,$(call crate_version,lindera-dictionary))
	$(call PUBLISH_CRATE,lindera-trainer,$(call crate_version,lindera-trainer))
	$(call PUBLISH_CRATE,lindera-cc-cedict,$(call crate_version,lindera-cc-cedict))
	$(call PUBLISH_CRATE,lindera-jieba,$(call crate_version,lindera-jieba))
	$(call PUBLISH_CRATE,lindera-ipadic,$(call crate_version,lindera-ipadic))
	$(call PUBLISH_CRATE,lindera-ipadic-neologd,$(call crate_version,lindera-ipadic-neologd))
	$(call PUBLISH_CRATE,lindera-ko-dic,$(call crate_version,lindera-ko-dic))
	$(call PUBLISH_CRATE,lindera-unidic,$(call crate_version,lindera-unidic))
	$(call PUBLISH_CRATE,lindera-unidic-cwj,$(call crate_version,lindera-unidic-cwj))
	$(call PUBLISH_CRATE,lindera-unidic-csj,$(call crate_version,lindera-unidic-csj))
	$(call PUBLISH_CRATE,lindera-sudachidict,$(call crate_version,lindera-sudachidict))
	$(call PUBLISH_CRATE,lindera-jumandic,$(call crate_version,lindera-jumandic))
	$(call PUBLISH_CRATE,lindera-segmenter,$(call crate_version,lindera-segmenter))
	$(call PUBLISH_CRATE,lindera-dependency,$(call crate_version,lindera-dependency))
	$(call PUBLISH_CRATE,lindera-analysis,$(call crate_version,lindera-analysis))
	$(call PUBLISH_CRATE,lindera,$(LINDERA_VERSION))
	$(call PUBLISH_CRATE,lindera-binding,$(call crate_version,lindera-binding))
	$(call PUBLISH_CRATE,lindera-cli,$(call crate_version,lindera-cli))
