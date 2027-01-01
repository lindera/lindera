# Environment Variables

Lindera reads the environment variables below; none of them is required.

| Variable | Read by | Value | Without it |
| --- | --- | --- | --- |
| [`LINDERA_BUILD_DICTIONARY_CACHE_DIR`](#lindera_build_dictionary_cache_dir) | The build scripts of the dictionary crates | A directory | Each build downloads and builds the dictionary in its own output directory |
| [`LINDERA_BUILD_DICTIONARY_FROM_SOURCE`](#lindera_build_dictionary_from_source) | The build scripts of the dictionary crates | `1` or `true` | A dictionary crate downloads the published dictionary it pins, and builds from source only when it cannot use it |
| [`LINDERA_BUILD_DICTIONARY_PUBLISHED_BASE_URL`](#lindera_build_dictionary_published_base_url) | The build scripts of the dictionary crates and of `lindera-dependency` | An `http` or `https` URL | The published dictionaries are downloaded from GitHub releases |
| [`LINDERA_BUILD_DICTIONARY_SOURCE_BASE_URL`](#lindera_build_dictionary_source_base_url) | The build scripts of the dictionary crates | An `http` or `https` URL | The source archives are downloaded from `https://lindera.dev`, UniDic's, UniDic CWJ's and UniDic CSJ's from NINJAL (`https://clrd.ninjal.ac.jp`), ko-dic's from mecab-ko-dic's Bitbucket Downloads (`https://bitbucket.org`), and the JUMAN dictionary's from the repository of MeCab on GitHub (`https://github.com`) |
| [`LINDERA_BUILD_CONTEXT_ID_FREQ_FILE`](#lindera_build_context_id_freq_file) | The build scripts of the dictionary crates | A file | The histogram bundled with the dictionary crate, if any |
| [`LINDERA_BUILD_DEPENDENCY_MODEL_IPADIC_FILE`](#lindera_build_dependency_model_ipadic_file) | The build script of `lindera-dependency`, with `embed-model-ipadic`; `..._UNIDIC_FILE`, `..._UNIDIC_CWJ_FILE` and `..._UNIDIC_CSJ_FILE` with the features of the models for UniDic | A model file | A published crate embeds the model it pins; a build from the repository stops |
| [`DOCS_RS`](#docs_rs) | The build scripts of the dictionary crates and of `lindera-dependency` | Set by docs.rs | The real dictionaries are built |
| [`LINDERA_CONFIG_FILE`](#lindera_config_file) | `TokenizerBuilder::new()`, and so `lindera tokenize` and the bindings | A file | An empty configuration |
| [`LINDERA_LIBRARY_FILE`](#lindera_library_file) | The .NET binding, when it loads the library of the C API | A file | The library of the package, for the platform the program runs on |
| [`LINDERA_JAVA_LIBRARY_FILE`](#lindera_java_library_file) | The Java binding, when it loads its native library, unless the system property `dev.lindera.library.file` is set | A file | The library of the jar, for the platform the program runs on |
| [`LINDERA_DICTIONARIES_DIR`](#lindera_dictionaries_dir) | The CLI | A directory | `lindera/dictionaries` in the OS's local data directory |
| [`RUST_LOG`](#rust_log) | The CLI | A log filter | Warnings and errors |
| [`RUST_LOG_STYLE`](#rust_log) | The CLI | A color setting, such as `never` | Colors when standard error is a terminal |
| [`LINDERA_FEATURES`](#lindera_features) | The build of the Ruby gem | A comma-separated list of features | The default features |

Three of them have a former name that still works until v8.0.0, with a deprecation warning: `LINDERA_CTX_FREQ_FILE` for `LINDERA_BUILD_CONTEXT_ID_FREQ_FILE`, `LINDERA_CONFIG_PATH` for `LINDERA_CONFIG_FILE`, and `LINDERA_DATA_DIR`, read as `LINDERA_DICTIONARIES_DIR=<dir>/dictionaries`. See [Migration v6 to v7](../migration_v6_to_v7.md).

## Build-time variables

The build scripts of the dictionary crates, such as `lindera-ipadic`, read these variables when they build a dictionary, for example for `lindera` with an `embed-*` feature. They have no effect at runtime.

### LINDERA_BUILD_DICTIONARY_CACHE_DIR

The `LINDERA_BUILD_DICTIONARY_CACHE_DIR` environment variable designates a build-time cache directory for the embedded-dictionary build pipeline. It is read only by the dictionary crates' build scripts and has no effect at runtime.

When set, each build stores two kinds of files under `$LINDERA_BUILD_DICTIONARY_CACHE_DIR/<version>-fmt<format>/` (where `<version>` is the dictionary crate version and `<format>` is the dictionary format version):

- the downloaded distribution archive (validated against the SHA-256 that the crate's `build.rs` pins; invalid files are re-downloaded)
- the built binary dictionary, with a `build_inputs.json` that records what it was built from

The format version is part of the path so that a cache written by a build with a different on-disk dictionary layout is a miss rather than a stale hit. A cached dictionary is reused only when all of the following match the current build, and is rebuilt otherwise:

- the dictionary format version and the contents of the crate's `metadata.json`
- the `lindera-dictionary` crate that builds it: its version and a digest of its source, so that any change to the dictionary builder, an uncommitted one included, rebuilds the dictionary
- the source archive (file name and SHA-256) and the directory the build reads in it
- the context-id frequency histogram the build reads (`context_id_freq.txt`, or the file named by `LINDERA_BUILD_CONTEXT_ID_FREQ_FILE`) when `connection_id_mapping` is enabled

A published dictionary that a build downloads instead of building it (see [`LINDERA_BUILD_DICTIONARY_FROM_SOURCE`](#lindera_build_dictionary_from_source)) is cached in the same place, and `build_inputs.json` records it by its key and SHA-256 besides the inputs above. The next build that would download the same published dictionary uses the cached one; a build that switches between the published dictionary and the build from source replaces it.

A dictionary left behind by an interrupted build, or cached by a release from before `build_inputs.json`, is rebuilt. The versions of the builder's dependencies are not compared: after upgrading a dependency of `lindera-dictionary` without a format version change, clear the cache if the built dictionaries may differ. Directories from older format versions are not deleted automatically; remove them by hand if the cache grows.

A build does not embed the cached files themselves: it links the nine files of the dictionary into the build script's output directory (`OUT_DIR`), copies those it cannot link (when the cache is on another file system than the target directory, for example), and embeds them from there. A crate thus keeps the dictionary it embedded when another build, with other inputs, replaces the cached one, or when the cache is removed, and builds in any checkouts and target directories can share one directory.

`cargo build -vv` shows, for each dictionary crate, whether the cached dictionary was used and why or why not, and whether it was linked or copied, on lines that start with `lindera dictionary cache:`.

This enables:

- **Offline builds**: once cached, subsequent builds need no network access
- **Faster builds**: download and dictionary build are skipped when valid cached files exist
- **Reproducible builds**: consistent dictionary versions across builds

Usage:

```shell
export LINDERA_BUILD_DICTIONARY_CACHE_DIR=/path/to/cache
cargo build --features=embed-ipadic
```

To share one directory among every target directory and worktree, set an absolute path once: in the shell profile, as above, or in `~/.cargo/config.toml`, which cargo passes to the build scripts:

```toml
[env]
LINDERA_BUILD_DICTIONARY_CACHE_DIR = "/path/to/cache"
```

Changing the value under `[env]` reruns the build scripts, as changing the variable does, and a variable set in the shell takes precedence over `[env]`.

Notes:

- The directory is managed automatically and is safe to delete: a crate already built keeps the dictionary it linked or copied, and the next build that needs a dictionary downloads or builds it again
- Version subdirectories accumulate across upgrades and are not garbage-collected; old ones can be removed freely
- Setting this variable causes dictionary crates to download and build their dictionaries even when no `embed-*` feature is enabled (useful for pre-populating the cache). Such a build embeds nothing, so it keeps a dictionary already in the cache without checking it; a build with the `embed-*` feature checks it and rebuilds it if needed
- A relative path resolves under the workspace root, which, in this repository, gives each checkout its own cache; set an absolute path to share one
- Checkouts whose builders differ, or whose builds differ in their inputs (`LINDERA_BUILD_DICTIONARY_FROM_SOURCE`, for example), replace each other's cached dictionaries when their build scripts run, which costs a download or a build each time, but does not change what an already built crate embeds
- A cache kept between CI runs, for example with `actions/cache`, needs a key that changes with `Cargo.lock` as well as with `lindera-dictionary` and the dictionary crate, since the versions of the builder's dependencies are not compared. This repository's CI keeps one entry per dictionary under such a key (`.github/actions/dictionary-cache`)
- Builds that share the directory, such as `cargo build` alongside rust-analyzer with its own target directory, write each dictionary one at a time: a build that finds another build writing the same dictionary waits for it, and then uses the dictionary it left (`cargo build -vv` shows `lindera dictionary cache: waiting for another build`). The lock is an empty `<dictionary>.lock` file next to the dictionary, held while a build writes it. It works between builds on one machine, and on a network file system only as far as the file system supports file locks. Where the file cannot be locked, the build prints a warning and goes on without the lock, as builds before 7.0.0 did, so two such builds can still remove each other's files
- Builds with `DOCS_RS` set ignore this variable (see `DOCS_RS` below)

### LINDERA_BUILD_DICTIONARY_FROM_SOURCE

A Lindera release builds the ten official dictionaries from source and puts them on the page of its version, next to the binaries, as `lindera-<name>-<version>.zip`. A dictionary crate published on crates.io pins its release's archive, by URL and SHA-256, in the `prebuilt.json` next to its `metadata.json`, which the release writes, and its build script downloads that archive, checks it, and embeds it, instead of downloading the source archive and building the dictionary. The archive holds the same files as a build from source; only the `lindera_version` in its `metadata.json` names the release. How the dictionaries are published is in [Dictionary Release](../development/dictionary_release.md).

A failed download, an archive with another SHA-256, or one that lacks a file or does not fit the crate's `metadata.json`, stops the build with an error that says what went wrong; the build does not embed anything it could not check, and does not build from source instead.

The build script builds the dictionary from source, as up to v6, in these cases:

- `LINDERA_BUILD_DICTIONARY_FROM_SOURCE` is `1` or `true`. `0`, `false` and the empty value leave the choice to the build script; any other value counts as `1`, with a warning.
- `LINDERA_BUILD_CONTEXT_ID_FREQ_FILE` names a histogram, with which the dictionary differs from the published one.
- The pinned dictionary has another dictionary format version than this build reads, which a pin that a release writes never has.
- The crate has no `prebuilt.json`, as when it is built from this repository (a checkout or a git dependency) rather than from crates.io.

In the first three cases, the build script says why in a warning, such as:

```text
warning: lindera-ipadic@7.5.0: building the ipadic dictionary from source, because LINDERA_BUILD_DICTIONARY_FROM_SOURCE is set
```

A checkout of this repository has no `prebuilt.json`, so it is the fourth case, and prints no such warning. For a dictionary crate from crates.io, Cargo shows the warning only when the build fails or runs with `cargo build -vv`. Changing the variable, or `prebuilt.json`, reruns the build script. Builds with `DOCS_RS` set build neither: they use dummy dictionaries (see `DOCS_RS` below).

```shell
LINDERA_BUILD_DICTIONARY_FROM_SOURCE=1 cargo build --features=embed-ipadic
```

### LINDERA_BUILD_DICTIONARY_PUBLISHED_BASE_URL

`LINDERA_BUILD_DICTIONARY_PUBLISHED_BASE_URL` and [`LINDERA_BUILD_DICTIONARY_SOURCE_BASE_URL`](#lindera_build_dictionary_source_base_url) point the downloads of the build scripts at mirrors, for builds that must not reach the hosts Lindera publishes on, such as builds that go through a proxy repository like Artifactory. Each variable replaces one host:

| Variable | Replaces | The build downloads |
| --- | --- | --- |
| `LINDERA_BUILD_DICTIONARY_PUBLISHED_BASE_URL` | `https://github.com/lindera/lindera/releases/download`, the `base_url` in the crate's `prebuilt.json` | `<base>/<path>`, with the `path` in `prebuilt.json` |
| `LINDERA_BUILD_DICTIONARY_SOURCE_BASE_URL` | `https://lindera.dev`, where the crate's `build.rs` downloads the source archive from; for UniDic, NINJAL's `https://clrd.ninjal.ac.jp/unidic_archive/cwj/2.1.2`, for UniDic CWJ and UniDic CSJ, NINJAL's `https://clrd.ninjal.ac.jp/unidic_archive/2512`, for ko-dic, mecab-ko-dic's Bitbucket Downloads, `https://bitbucket.org/eunjeon/mecab-ko-dic/downloads`, and for the JUMAN dictionary, the archive of a commit of the repository of MeCab, `https://github.com/taku910/mecab/archive` | `<base>/<file_name>`, with the archive's file name |

For IPADIC, with the variables set to `https://mirror.example/lindera-releases` and `https://mirror.example/lindera-dev`, the build downloads one of these:

```text
https://mirror.example/lindera-releases/v7.5.0/lindera-ipadic-7.5.0.zip
https://mirror.example/lindera-dev/mecab-ipadic-2.7.0-20250920.tar.gz
```

A mirror thus keeps the files at the paths they have on the original host: an Artifactory remote repository that proxies `https://github.com/lindera/lindera/releases/download` serves the published dictionaries, and one that proxies `https://lindera.dev` serves the source archives. The source archives of UniDic, UniDic CWJ, UniDic CSJ, ko-dic and the JUMAN dictionary do not come from lindera.dev: a mirror that builds them from source serves NINJAL's `unidic-mecab-2.1.2_src.zip`, `unidic-cwj-202512_full.zip` and `unidic-csj-202512_full.zip`, Bitbucket's `mecab-ko-dic-2.1.1-20180720.tar.gz`, and GitHub's archive of the repository of MeCab as `mecab-61b90ba6e669dc2d7d533d4a80d206f3b31d52b1.tar.gz` (GitHub serves it as `61b90ba6e669dc2d7d533d4a80d206f3b31d52b1.tar.gz`), at the same base, under those file names. lindera.dev has a `mecab-ko-dic-2.1.1-20180720.tar.gz` too, the one v6 builds from: it holds the same release repacked but fails the SHA-256 check, so the mirror serves Bitbucket's in its place. A build downloads the published dictionary by default and the source archive only when it builds from source (see [`LINDERA_BUILD_DICTIONARY_FROM_SOURCE`](#lindera_build_dictionary_from_source)), which can also happen without `LINDERA_BUILD_DICTIONARY_FROM_SOURCE`; a build that must not reach the original hosts sets both variables.

```shell
export LINDERA_BUILD_DICTIONARY_PUBLISHED_BASE_URL=https://mirror.example/lindera-releases
export LINDERA_BUILD_DICTIONARY_SOURCE_BASE_URL=https://mirror.example/lindera-dev
cargo build --features=embed-ipadic
```

- The mirror replaces the host: the build downloads from the mirror alone, and never from the original host, even when the mirror fails.
- The build checks what it downloads against the SHA-256 that the dictionary crate pins, as it does for the original host, and a mirror that serves another file stops the build.
- The value is an `http` or `https` URL; a trailing `/` is ignored. The build sends no credentials, so the mirror has to serve the files without authentication. A URL with a user name or a password is an error, as is one with a query or a fragment, which the build could not append the path to. An empty value means no mirror.
- The cache of `LINDERA_BUILD_DICTIONARY_CACHE_DIR` keeps a dictionary and a source archive by their SHA-256, not by the host they came from, so a build with a mirror uses what a build without one cached, and the other way round.
- Changing either variable does not rerun the build script, since the dictionary is the same from any host. A build script that failed, for example because it could not reach the original host, runs again on the next build.
- Only the build scripts read the variables. `lindera dictionary download` downloads its dictionaries from GitHub at run time.

### LINDERA_BUILD_DICTIONARY_SOURCE_BASE_URL

The mirror of the dictionary source archives, which the build downloads as `<base>/<file_name>` in place of `https://lindera.dev/<file_name>` (for UniDic, UniDic CWJ and UniDic CSJ, in place of NINJAL's URL, for ko-dic, in place of Bitbucket's, and for the JUMAN dictionary, in place of GitHub's). See [`LINDERA_BUILD_DICTIONARY_PUBLISHED_BASE_URL`](#lindera_build_dictionary_published_base_url), which describes both variables.

### LINDERA_BUILD_CONTEXT_ID_FREQ_FILE

The `LINDERA_BUILD_CONTEXT_ID_FREQ_FILE` environment variable names a context-ID frequency histogram that the dictionary crates' build scripts read in place of the `context_id_freq.txt` bundled with the crate. It applies only to a dictionary whose `metadata.json` enables `connection_id_mapping`, as those of UniDic, UniDic CWJ, UniDic CSJ and ko-dic do among the bundled dictionaries, and has no effect at runtime. The histogram orders the context IDs of the connection cost matrix so that frequent ones sit close together, which changes the speed of tokenization but never its result; the `ctxfreq_dump` example of the `lindera` crate writes one from a corpus.

```shell
export LINDERA_BUILD_CONTEXT_ID_FREQ_FILE=/path/to/context_id_freq.txt
cargo build --features=embed-unidic
```

Only the build scripts read it: `lindera dictionary build` takes the histogram from its `--context-id-freq` option, and the functions of the bindings that build a dictionary take it as an optional argument or an option: `context_id_freq` in C, Python, Ruby and PHP, `contextIdFreq` in Node.js, `WithContextIDFreq` in Go, `ContextIdFreqFile` in .NET and `contextIdFreqFile` in Java. Changing the variable, or the file it names, reruns the build script, and the cache of `LINDERA_BUILD_DICTIONARY_CACHE_DIR` compares the histogram's contents. With the variable set, the build script builds the dictionary from source rather than downloading the published one (see [`LINDERA_BUILD_DICTIONARY_FROM_SOURCE`](#lindera_build_dictionary_from_source)).

`LINDERA_CTX_FREQ_FILE`, the name of this variable up to v6, still works until v8.0.0, with a deprecation warning:

```text
warning: lindera-ko-dic@7.5.0: LINDERA_CTX_FREQ_FILE is deprecated and will be removed in v8.0.0; set LINDERA_BUILD_CONTEXT_ID_FREQ_FILE instead
```

When both are set, `LINDERA_BUILD_CONTEXT_ID_FREQ_FILE` is used, and the warning says that `LINDERA_CTX_FREQ_FILE` is ignored. Cargo shows these warnings for a dictionary crate built from a path, such as a checkout of this repository; for one from crates.io, it shows them only when the build fails or runs with `cargo build -vv`.

### LINDERA_BUILD_DEPENDENCY_MODEL_IPADIC_FILE

`LINDERA_BUILD_DEPENDENCY_MODEL_IPADIC_FILE` names the model file that a build with `embed-model-ipadic` (`embed-dependency-ipadic` in `lindera`, its command and the bindings) embeds: the model of `lindera-dependency` for IPADIC.

Each model for UniDic has a variable of its own, read the same way by the build with its feature:

| Variable | Feature of `lindera-dependency` | Model |
| --- | --- | --- |
| `LINDERA_BUILD_DEPENDENCY_MODEL_UNIDIC_FILE` | `embed-model-unidic` | `unidic` |
| `LINDERA_BUILD_DEPENDENCY_MODEL_UNIDIC_CWJ_FILE` | `embed-model-unidic-cwj` | `unidic-cwj` |
| `LINDERA_BUILD_DEPENDENCY_MODEL_UNIDIC_CSJ_FILE` | `embed-model-unidic-csj` | `unidic-csj` |

```shell
scripts/dependency/build_model.sh
export LINDERA_BUILD_DEPENDENCY_MODEL_IPADIC_FILE=$PWD/scripts/dependency/data/model/lindera-dependency-ipadic/dependency.model
cargo build --release -p lindera-cli --features embed-ipadic,embed-dependency-ipadic
```

- A build from the repository needs it. The repository has no pin of a published model, and the model cannot be trained by the build script, so the build stops without the variable:

  ```text
  Error: LinderaError { kind: Args, source: lindera-dependency-ipadic is embedded from a release of Lindera, and a build from the repository has none to take it from: build the model with scripts/dependency/build_model.sh of the Lindera repository, and set LINDERA_BUILD_DEPENDENCY_MODEL_IPADIC_FILE to the file }
  ```

- A crate from crates.io pins the archive of its release, and embeds that without the variable. With the variable it embeds the file named, and downloads nothing.
- The file is embedded as it is. What it holds is checked when the program asks for the model, not by the build.
- Changing the variable, or the file it names, reruns the build script.
- [`LINDERA_BUILD_DICTIONARY_PUBLISHED_BASE_URL`](#lindera_build_dictionary_published_base_url) names a mirror for the pinned archive too: it is on the page of the release, as the dictionaries are.
- A documentation build (`DOCS_RS`) embeds an empty file, and reads neither.

See [The model for IPADIC](../lindera-dependency/model_file.md#embedding-it).

### DOCS_RS

The `DOCS_RS` environment variable is automatically set by docs.rs when building documentation. When this variable is detected, Lindera creates dummy dictionary files instead of downloading actual dictionary data, allowing documentation to be built without network access or large file downloads.

Such a build ignores `LINDERA_BUILD_DICTIONARY_CACHE_DIR`: the dummy dictionaries are built in the build script's output directory, never in the cache, so a later build without `DOCS_RS` does not embed them.

This is primarily used internally by docs.rs and typically doesn't need to be set by users.

## Runtime variables

### LINDERA_CONFIG_FILE

The `LINDERA_CONFIG_FILE` environment variable names a YAML configuration file for the tokenizer, which `TokenizerBuilder::new()` reads, and so does a new builder in every binding except WebAssembly, which has no environment variables. This allows you to configure tokenizer behavior without modifying code.

```shell
export LINDERA_CONFIG_FILE=./resources/config/lindera.yml
```

`LINDERA_CONFIG_PATH`, the name of this variable up to v6, still works until v8.0.0, with a deprecation warning on standard error. When both are set, `LINDERA_CONFIG_FILE` is used.

A library that makes a tokenizer of its own should not depend on this variable: the file it names can add filters, so that the tokens change, and a file that is not there makes the builder fail. `TokenizerBuilder::from_config` makes a builder without reading the environment, in Rust and in every binding. See [Configuration in Code](../lindera-analysis/configuration.md#configuration-in-code).

See the [Configuration](../lindera-analysis/configuration.md) section for details on the configuration format.

### LINDERA_LIBRARY_FILE

The .NET binding (the package `Lindera`) loads the library of the C API from the file `LINDERA_LIBRARY_FILE` names, instead of the library the package has for the platform: for a platform the package has no library for, such as Linux with musl, or for a library built from the sources, with an embedded dictionary for example. A file that cannot be loaded is an error that names it; the binding does not fall back to the library of the package.

```shell
export LINDERA_LIBRARY_FILE=/path/to/liblindera.so
```

A Native AOT program that links the library statically does not read it. See [Installation](../lindera-dotnet/installation.md) of the .NET binding.

### LINDERA_JAVA_LIBRARY_FILE

The Java binding (the jar `dev.lindera:lindera`) loads its native library from the file `LINDERA_JAVA_LIBRARY_FILE` names, instead of the library the jar has for the platform: for a platform the jar has no library for, such as Linux with musl, or for a library built from the sources, with an embedded dictionary for example. The system property `dev.lindera.library.file`, when it is set, is read instead. A file that is not there or cannot be loaded is an error that names it; the binding does not fall back to the library of the jar.

```shell
export LINDERA_JAVA_LIBRARY_FILE=/path/to/liblindera_java.so
```

The library is that of the crate `lindera-java`, not the library of the C API that `LINDERA_LIBRARY_FILE` names. See [Installation](../lindera-java/installation.md) of the Java binding.

## CLI variables

The `lindera` command reads these variables; see [Commands](../lindera-cli/commands.md) of the Lindera CLI for the commands.

### LINDERA_DICTIONARIES_DIR

The `LINDERA_DICTIONARIES_DIR` environment variable names the dictionaries directory: `lindera dictionary download <name>` installs the dictionary in `<dictionaries directory>/<name>/`, `lindera dictionary list` lists the dictionaries there, and the error for a dictionary name given to `--dict` or `--system-dict` names the path there. Without it, the directory is `lindera/dictionaries` in the OS's local data directory:

| OS | Default location |
| --- | --- |
| Linux | `$XDG_DATA_HOME/lindera/dictionaries`, or `~/.local/share/lindera/dictionaries` when `XDG_DATA_HOME` is not set |
| macOS | `~/Library/Application Support/lindera/dictionaries` |
| Windows | `%LOCALAPPDATA%\lindera\dictionaries` |

For example, with `LINDERA_DICTIONARIES_DIR=/var/lindera/dict`, `lindera dictionary download ipadic` installs to `/var/lindera/dict/ipadic/`. `lindera dictionary list` lists the dictionaries in the same directory.

`LINDERA_DATA_DIR`, the variable of the CLI before v7.0.0, keeps working until v8.0.0, with a warning on stderr: a value `<dir>` is read as `LINDERA_DICTIONARIES_DIR=<dir>/dictionaries`. For example, with `LINDERA_DATA_DIR=/home/user/.local/share/lindera`:

```text
Warning: LINDERA_DATA_DIR is deprecated and will be removed in v8.0.0; set LINDERA_DICTIONARIES_DIR=/home/user/.local/share/lindera/dictionaries instead
```

When both are set, `LINDERA_DICTIONARIES_DIR` is used, and the warning says that `LINDERA_DATA_DIR` is ignored. Neither variable has to do with the build-time source cache variable `LINDERA_BUILD_DICTIONARY_CACHE_DIR`, or with `LINDERA_DICTIONARIES_PATH`, its former name, which v7.0.0 removed.

### RUST_LOG

The `RUST_LOG` environment variable selects the messages that the CLI writes to standard error (see [Warnings and log messages](../lindera-cli/commands.md#warnings-and-log-messages)), in the syntax of [env_logger](https://docs.rs/env_logger/0.11.11/env_logger/#enabling-logging):

- Not set: warnings and errors.
- `RUST_LOG=error`: errors only, which hides the warnings. `RUST_LOG=off` writes no log messages at all.
- `RUST_LOG=debug`: also debugging messages, such as the files `lindera dictionary build` reads and writes.

The setting does not change standard output, and the error of a command that fails is written whatever the setting. The messages are colored when standard error is a terminal; `RUST_LOG_STYLE=never` turns the colors off.

## Ruby gem build

### LINDERA_FEATURES

The build of the Ruby gem, by `gem install lindera` or `bundle exec rake compile`, reads `LINDERA_FEATURES`, a comma-separated list of the Cargo features to enable. Without it, the gem builds with the default features (`train` and `dependency`) and no embedded dictionary.

```bash
LINDERA_FEATURES="embed-ipadic" gem install lindera
```

See [Feature Flags](../lindera-ruby/installation.md#feature-flags) of the Ruby binding for the features.
