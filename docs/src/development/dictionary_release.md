# Dictionary Release

A Lindera release builds the ten official dictionaries (IPADIC, IPADIC NEologd, UniDic, UniDic CWJ, UniDic CSJ, SudachiDict, the JUMAN dictionary, ko-dic, CC-CEDICT and Jieba) from source and puts them on the page of its version, next to the binaries ([#1362](https://github.com/lindera/lindera/issues/1362)). `lindera dictionary download` installs these archives, and an `embed-*` build of a dictionary crate from crates.io embeds its archive instead of building the dictionary from source ([#1336](https://github.com/lindera/lindera/issues/1336)). This page describes what is published, how a build gets its dictionary, and the steps of a release.

Only these ten dictionaries are published and embedded. A dictionary that a user builds is not embedded: it is built with `lindera dictionary build` and loaded from its directory at runtime.

## What is published

The release `v<version>` holds one archive per dictionary, `lindera-<name>-<version>.zip`, for example `lindera-ipadic-7.6.0.zip` in `v7.6.0`. The archive holds one directory named `lindera-<name>`, with the nine files that the dictionary crate embeds (`char_def.bin`, `matrix.mtx`, `dict.trie`, `dict.valsidx`, `dict.vals`, `dict.wordsidx`, `dict.words`, `unk.bin` and `metadata.json`) and the crate's `NOTICE.txt`. Its `metadata.json` names the release's version as `lindera_version`: `lindera dictionary download` takes an installed dictionary for current only when that equals the version of the CLI.

The `build-dictionary` job of `release.yml` builds the archives on the tag. The dictionary crates published on crates.io pin them, so a release's archives are never replaced or deleted.

## How a build gets its dictionary

A dictionary crate published on crates.io has a `prebuilt.json` next to its `metadata.json`, which the release writes just before it publishes the crate:

```json
{
  "key": "lindera-ipadic",
  "format_version": 3,
  "base_url": "https://github.com/lindera/lindera/releases/download",
  "path": "v7.6.0/lindera-ipadic-7.6.0.zip",
  "sha256": "<SHA-256 of the archive>"
}
```

An `embed-*` build of that crate downloads the archive (`base_url` and `path` joined by `/`), checks it against `sha256`, checks that it holds the directory `key` with the nine files and a `metadata.json` that fits the crate, and embeds it. A build that cannot download or check it stops with an error, rather than embedding anything unchecked or falling back to the source.

The repository has no `prebuilt.json`. A build from the repository (`main`, a pull request, a git dependency) builds every dictionary from source; `LINDERA_BUILD_DICTIONARY_CACHE_DIR` keeps the built dictionaries between builds, and CI keeps that directory in its cache ([#1337](https://github.com/lindera/lindera/issues/1337)). [`LINDERA_BUILD_DICTIONARY_FROM_SOURCE`](../getting_started/environment_variables.md#lindera_build_dictionary_from_source) makes a published crate build from source too.

## Source archives

The source archives of five dictionaries are hosted on lindera.dev. UniDic's, UniDic CWJ's and UniDic CSJ's are NINJAL's own packages, `unidic-mecab-2.1.2_src.zip` (134 MiB), `unidic-cwj-202512_full.zip` (2.77 GiB) and `unidic-csj-202512_full.zip` (2.81 GiB), downloaded from NINJAL's official URL ([#216](https://github.com/lindera/lindera/issues/216), [#1358](https://github.com/lindera/lindera/issues/1358), [#1384](https://github.com/lindera/lindera/issues/1384)). The source of ko-dic is mecab-ko-dic's official release, `mecab-ko-dic-2.1.1-20180720.tar.gz` (47 MiB), downloaded from the Downloads of its upstream repository on Bitbucket ([#1386](https://github.com/lindera/lindera/issues/1386)). The source of the JUMAN dictionary is mecab-jumandic 7.0-20130310 as the repository of MeCab holds it: the archive GitHub serves for a commit of taku910/mecab, `mecab-61b90ba6e669dc2d7d533d4a80d206f3b31d52b1.tar.gz` (45 MiB), of which only `mecab-jumandic/` is read ([#1466](https://github.com/lindera/lindera/issues/1466)). Those servers are not run by Lindera, so the `build-dictionary` job of `release.yml` does not download the archives of UniDic, ko-dic and the JUMAN dictionary each time: it keeps each of them between runs with `actions/cache` (`.github/actions/source-archive-cache`), keyed on its file name and SHA-256, and downloads it only for a new source archive, or after the cache entry has been evicted. It downloads the archives of UniDic CWJ and UniDic CSJ in every run: together they would take more than half of the 10 GB of the repository's cache ([#1669](https://github.com/lindera/lindera/issues/1669)).

## The model of lindera-dependency

A release publishes four more archives the same way: the models of [`lindera-dependency`](../lindera-dependency/model_file.md#the-model-for-ipadic), one for each dictionary it has a schema for, `lindera-dependency-<dictionary>-<version>.zip` for `ipadic`, `unidic`, `unidic-cwj` and `unidic-csj` ([#1440](https://github.com/lindera/lindera/issues/1440), [#1441](https://github.com/lindera/lindera/issues/1441)). What follows is said for IPADIC, and holds for each of them. It holds one directory named `lindera-dependency-ipadic`, with `dependency.model`, `model.json`, which names the release's version as `lindera_version`, and `NOTICE.txt`. `lindera dependency download ipadic` installs it, and takes an installed model for current only when that version equals the version of the CLI, as it does a dictionary.

The `build-dependency-model` job of `release.yml` makes it, with `scripts/dependency/build_model.sh`: it gets UD Japanese-GSD and UD Japanese-PUD at their fixed commits from GitHub, trains the model on the train file, and measures it on the files it was not trained on (`scripts/dependency/model_accuracy.py`). The counts have to be those of `scripts/dependency/model_accuracy_<dictionary>.json`, which are the numbers of the documentation: a release whose model measures differently stops there, before anything is uploaded. The job runs once for each dictionary. The model for IPADIC is trained with the IPADIC the command embeds; a model for UniDic is trained with the dictionary the `build-dictionary` job of the same run has built, taken from its artifact and read from a directory, so that nothing embeds UniDic CWJ or UniDic CSJ for it. The bytes of the model are those of the runner; they are not promised to be those of another machine.

`lindera-dependency` pins each archive as a dictionary crate pins its own: the release writes a pin for each model, `prebuilt-<dictionary>.json` (`scripts/write_dependency_model_pin.sh`), and a build of the published crate with `embed-model-<dictionary>` downloads the archive of that model and checks it. There is one difference. A dictionary crate without a pin builds its dictionary from source; the model cannot be trained by a build script, so a build without a pin, which is every build from the repository, embeds the file that [`LINDERA_BUILD_DEPENDENCY_MODEL_IPADIC_FILE`](../getting_started/environment_variables.md#lindera_build_dependency_model_ipadic_file) names.

## Releasing Lindera

1. Raise the version (`scripts/bump-up-version.sh <version>`) in a pull request, and merge it. The script rewrites the manifests and the lines of the documentation whose only variable part is the version, and then lists the lines that still name the old version: first those in code blocks, manifests and sources, then those in the sentences of the documentation. Read the first part for a line that should have followed the version, and add it to the script; the sentences say as a rule what a version did, and stay.
2. Optionally, run `release.yml` by hand on `main` (`workflow_dispatch`). This dry run runs every test and every build of a release, gathers the assets and checks that none is missing (`scripts/check_release_assets.sh`). It publishes nothing; with the secrets of Maven Central, it uploads the jar of `lindera-java` and the AAR of `lindera-android` to the Central Portal, waits for their validation and drops them, and with the variable `NUGET_USER`, it logs in to nuget.org (see below).
3. Tag the release (`v<version>`). `release.yml` then goes through these steps, each only after the one before has passed, except that in step 9 only nuget.org and the Go module wait for step 8, and the others start after step 7 ([#1413](https://github.com/lindera/lindera/issues/1413)):
   1. runs the tests and builds every asset: the dictionaries from source, as above, the model of `lindera-dependency`, the CLI binaries, the archives of the C library, the JNI libraries of `lindera-java`, the package of `lindera-dotnet` with the libraries of the six archives, the jar of `lindera-java` with the six JNI libraries, the AAR of `lindera-android` with the native libraries of the four ABIs, the wheels and the sdist, the gem, the PIE binaries, the WASM package and the Node.js binaries; and, on the five targets that can run their programs, builds and runs a Go program of `lindera-go` with the archive of the target, a .NET program with the package of `lindera-dotnet` and programs in Java and in Kotlin with the jar of `lindera-java`, with the IPADIC dictionary just built. Each binding is checked in jobs of its own, so that a check that fails holds back neither the builds nor the other bindings, and is run again alone ([#1671](https://github.com/lindera/lindera/issues/1671));
   2. creates the release as a draft, and uploads to it the archives of the dictionaries, of the models and of the CLI; the archives of the C library and the PIE binaries are checked with them and uploaded in step 8, with the other bindings ([#1668](https://github.com/lindera/lindera/issues/1668)); the wheels, the sdist and the gem go to PyPI and RubyGems only;
   3. publishes the release, so that the dictionary archives have their public URLs;
   4. downloads the archives again, and writes the `prebuilt.json` of each dictionary crate with its archive's SHA-256 (`scripts/write_dictionary_pins.sh`), and the `prebuilt-<dictionary>.json` files of `lindera-dependency` with the SHA-256 of the archive of each model (`scripts/write_dependency_model_pin.sh`);
   5. builds `lindera-ipadic` with `embed-ipadic` and `lindera-dependency` with the four `embed-model-<dictionary>` features, which download and check their pinned archives, so that no crate is published with a pin that does not work;
   6. publishes the crates; the dictionary crates and `lindera-dependency` with `cargo publish --allow-dirty`, as their pins (`prebuilt.json`, `prebuilt-<dictionary>.json`) are not committed;
   7. installs the gem, which compiles against the crates just published, and tokenizes with it;
   8. uploads to the release the archives of the C library and the PIE binaries, which PIE downloads from there, and checks that the release has every asset (the job `release-binding-assets`);
   9. publishes to PyPI, npm and RubyGems; pushes the package `Lindera` to nuget.org, and runs it from there; uploads the jar `dev.lindera:lindera` and the AAR `dev.lindera:lindera-android` to Maven Central, and runs the jar from there; and tags the Go module (`lindera-go/v<version>`), asks the module proxy for it, and builds a Go program with the module of the proxy and the archive of the C library and the IPADIC dictionary of the release (see below; [#1615](https://github.com/lindera/lindera/issues/1615)).

A job that failed can be run again: a version that a registry already has is skipped, and the assets of a release that is already public are left as they are; run again, `release-binding-assets` uploads only the files that the release lacks.

### The Go module

The Go module `github.com/lindera/lindera/lindera-go/v<major>` has the version of Lindera, and its versions are the tags `lindera-go/v<version>` ([#1540](https://github.com/lindera/lindera/issues/1540)). The module proxy and the checksum database keep a version once they have served it, so these tags follow rules of their own:

- The job `publish-lindera-go` of `release.yml` makes the tag, on the commit of the release, in the last step above, with PyPI, npm and RubyGems (`scripts/tag_lindera_go.sh`). `make tag` makes `v<version>` alone: the tag of the module is never made by hand, and never before the release, whose tests and builds could still fail.
- A tag of the module is never moved or deleted. The script does nothing when the tag is on the commit of the release already, so the job can be run again, and fails when it is on another commit.
- A version with a problem is withdrawn with a `retract` directive in the `go.mod` of a later version, which the go command then shows to those who use it.
- A fix of `lindera-go` alone is released as a patch version of Lindera: the module has no version of its own.
- A new major version of Lindera is a new path of the module (`/v8`): `scripts/bump-up-version.sh` rewrites the path in `go.mod`, in the imports and in the pages.

When the proxy does not serve the version within five minutes of the tag, the job warns and skips the check of the Go program, as the tag is public already: a later request for the version (`https://proxy.golang.org/github.com/lindera/lindera/lindera-go/v<major>/@v/v<version>.info`, which the job requests) makes the proxy fetch it.

### The NuGet package

The .NET package `Lindera` on nuget.org has the version of Lindera, and the libraries of the C API of the six archives of the release, in `runtimes/<rid>/native/` ([#1541](https://github.com/lindera/lindera/issues/1541)):

- The job `package-lindera-dotnet` of `release.yml` makes it from the archives (`scripts/pack_lindera_dotnet.sh`), and checks that it has the six libraries. The jobs `check-lindera-dotnet` and `check-lindera-bindings-macos` then run it from a project of its own with the IPADIC dictionary of the release, on the five targets that can run their programs.
- The job `publish-nuget` pushes it in the last step above, with PyPI, npm and RubyGems, using a key that nuget.org gives for that job alone (Trusted Publishing): no key is stored in the secrets. It then asks nuget.org for the version, a minute apart for half an hour, and runs the package of nuget.org from a project of its own. A version that nuget.org has already is skipped, so the job can be run again; a version it does not serve within half an hour is a warning, and the check of the program is skipped, as the package is pushed already.
- A version on nuget.org cannot be deleted, only unlisted (hidden from the search, still restored by its number) or deprecated. A version with a problem is deprecated, with the version that fixes it, and fixed by a patch version of Lindera: the package has no version of its own.
- A dry run of `release.yml` (`workflow_dispatch`) runs the job `try-nuget-login`, which logs in to nuget.org as `publish-nuget` does and pushes nothing, so that the policy and `NUGET_USER` are checked before a tag. Only a push shows that the key may push the package `Lindera`. Without `NUGET_USER`, the job says so and does nothing.

Before the first publication, the owner of the package does this once, on nuget.org and on GitHub:

1. Signs in to nuget.org with the account that owns the package.
2. Adds a Trusted Publishing policy: the repository owner `lindera`, the repository `lindera`, the workflow file `release.yml` (the file name alone), and no environment.
3. Adds the repository variable `NUGET_USER`, with the profile name of that account on nuget.org (not its email address).
4. Optionally, asks nuget.org to reserve the prefix `Lindera`, so that no one else publishes an ID that starts with it.

Until then, `publish-nuget` fails, and the rest of the release goes on: the job can be run again once the policy is there.

### The jar and the AAR on Maven Central

The jar `dev.lindera:lindera` on Maven Central has the version of Lindera, and the JNI library of `lindera-java` of each of the six targets, in `dev/lindera/native/<os>-<arch>/` ([#1542](https://github.com/lindera/lindera/issues/1542)):

- The job `build-lindera-java-native` builds the JNI library of each of the six targets (`scripts/build_lindera_java_library.sh`, which checks on Linux that it needs glibc 2.34 or later).
- The job `package-lindera-java` makes the release from the six libraries (`scripts/pack_lindera_java.sh`): the jar, the jars of its sources and of its Javadoc, and its POM, in the layout of a Maven repository, and checks that the jar has the six libraries. The jobs `check-lindera-java` and `check-lindera-bindings-macos` then run the jar from projects of their own in Java and in Kotlin with the IPADIC dictionary of the release, on the five targets that can run their programs.
- The job `test-lindera-android` runs the tests of `lindera-android` on an emulator, and makes the files of `dev.lindera:lindera-android` (`scripts/package_lindera_android.sh`): the AAR with the native libraries of the four ABIs of Android, the jars of its sources and of its Javadoc, and its POM ([#1678](https://github.com/lindera/lindera/issues/1678)). It checks the AAR (`scripts/check_lindera_android_aar.sh`): the four libraries, the alignment of the 64-bit ones to pages of 16 KB, and the rules for R8.
- The job `publish-maven-central` signs the files of both and uploads them, in one deployment, to the Central Portal (`scripts/publish_lindera_java.sh`) in the last step above, with PyPI, npm and RubyGems: nothing is built again. The Central Portal validates the deployment (the signatures, the checksums, the POM) and publishes it. The job then asks Maven Central for the version of both, a minute apart for half an hour, and runs the jar of Maven Central from projects of their own; the AAR, which needs a device, is not run again. Each of the two that Maven Central has already is skipped, so the job can be run again.
- A version on Maven Central cannot be deleted or changed. A version with a problem is fixed by a patch version of Lindera: neither has a version of its own.
- A dry run of `release.yml` (`workflow_dispatch`) runs the job `try-maven-central`, which uploads the release as a deployment that waits to be published (`USER_MANAGED`), waits for its validation and drops it, so that the signing and the upload are checked before a tag. Without the secrets, the job says so and does nothing.

Before the first publication, the owner does this once:

1. Creates an account on the Central Portal (`https://central.sonatype.com`), and verifies the namespace `dev.lindera` there, with the TXT record of `lindera.dev` it asks for.
2. Makes a user token on the Central Portal, and adds it to the repository secrets `MAVEN_CENTRAL_USERNAME` and `MAVEN_CENTRAL_PASSWORD`.
3. Makes a PGP key that signs, publishes its public key on a key server (`keys.openpgp.org`), and adds the private key (`gpg --armor --export-secret-keys`) and its passphrase to the secrets `MAVEN_GPG_PRIVATE_KEY` and `MAVEN_GPG_PASSPHRASE`.

Until then, `publish-maven-central` fails, and the rest of the release goes on: the job can be run again once the secrets are there.

RubyGems is published with an API key. The account's multi-factor authentication level has to be "UI and gem signin" for a release: with "UI and API", `gem push` asks for a one-time password, and the job fails.

Nothing is published or pinned before the tag: a change to a dictionary, to its source archive or to the dictionary format needs no step of its own, and reaches the published crates with the next release.
