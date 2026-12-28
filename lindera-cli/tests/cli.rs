//! End-to-end smoke tests for the `lindera` CLI binary.
//!
//! Tests that do not require a dictionary always run. Tests that tokenize
//! text are gated behind the `embed-ipadic` feature:
//!
//! ```sh
//! cargo test -p lindera-cli --features train,embed-ipadic
//! ```

use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::thread;
use std::time::{Duration, Instant};

use assert_cmd::Command;

fn lindera() -> Command {
    Command::cargo_bin("lindera").expect("lindera binary should build")
}

/// Returns the `lindera` binary as a `std::process::Command`, whose standard
/// streams can be set, unlike those of assert_cmd's `Command`.
fn lindera_process() -> std::process::Command {
    std::process::Command::new(env!("CARGO_BIN_EXE_lindera"))
}

/// The subcommands a help lists: the first word of each line under
/// `Commands:`.
///
/// # Arguments
///
/// * `arguments` - The arguments that ask for the help, such as `--help`.
///
/// # Returns
///
/// The names, in the order of the help.
fn listed_subcommands(arguments: &[&str]) -> Vec<String> {
    let output = lindera().args(arguments).output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    stdout
        .lines()
        .skip_while(|line| *line != "Commands:")
        .skip(1)
        .take_while(|line| !line.is_empty())
        .filter_map(|line| line.split_whitespace().next())
        .map(str::to_string)
        .collect()
}

/// `lindera --help` lists `tokenize` and one command for each object with
/// operations. The operations on dictionaries are not there under the names
/// they had as subcommands of `lindera`: those are deprecated (#1483).
#[test]
fn help_shows_subcommands() {
    let mut expected = vec!["tokenize", "dictionary"];
    if cfg!(feature = "dependency") {
        expected.push("dependency");
    }
    expected.push("help");
    assert_eq!(listed_subcommands(&["--help"]), expected);
}

/// `lindera dictionary --help` lists the operations on dictionaries, the two
/// of the training with the `train` feature only (#1483).
#[test]
fn dictionary_help_shows_the_operations() {
    let mut expected = vec!["list", "download", "build"];
    if cfg!(feature = "train") {
        expected.extend(["train", "export"]);
    }
    expected.push("help");
    assert_eq!(listed_subcommands(&["dictionary", "--help"]), expected);
}

/// The line a deprecated subcommand of `lindera` writes to stderr before it
/// runs (#1483).
fn deprecation_warning(name: &str) -> String {
    format!(
        "Warning: `lindera {name}` is deprecated and will be removed in v8.0.0; use `lindera dictionary {name}` instead"
    )
}

/// Runs an operation on dictionaries in its two forms, `lindera dictionary
/// <name>` and then the deprecated `lindera <name>`, and asserts that the
/// deprecated one differs by its warning alone: the same exit code and the
/// same standard output, and on stderr the warning as the first line with
/// the stderr of the new form after it. The new form writes no such warning.
///
/// # Arguments
///
/// * `name` - The name of the operation, such as `build`.
/// * `configure` - Gives the command its other arguments and its
///   environment; called once for each form.
///
/// # Returns
///
/// The output of the new form.
fn assert_deprecated_name_runs_as_dictionary(
    name: &str,
    configure: impl Fn(&mut Command),
) -> std::process::Output {
    let (new_output, old_stdout) = run_both_forms(name, configure);
    assert_eq!(
        old_stdout,
        String::from_utf8(new_output.stdout.clone()).unwrap()
    );
    new_output
}

/// What [`assert_deprecated_name_runs_as_dictionary`] does, without the
/// comparison of the standard outputs, for an operation whose standard
/// output differs from one run to the next.
///
/// # Returns
///
/// The output of the new form, and the standard output of the deprecated
/// one.
fn run_both_forms(name: &str, configure: impl Fn(&mut Command)) -> (std::process::Output, String) {
    let mut new_form = lindera();
    new_form.args(["dictionary", name]);
    configure(&mut new_form);
    let new_output = new_form.output().unwrap();
    let new_stderr = String::from_utf8(new_output.stderr.clone()).unwrap();
    assert!(!new_stderr.contains("is deprecated"), "got: {new_stderr}");

    let mut old_form = lindera();
    old_form.arg(name);
    configure(&mut old_form);
    let old_output = old_form.output().unwrap();
    let old_stderr = String::from_utf8(old_output.stderr).unwrap();
    assert_eq!(
        old_stderr,
        format!("{}\n{new_stderr}", deprecation_warning(name))
    );
    assert_eq!(old_output.status.code(), new_output.status.code());
    (new_output, String::from_utf8(old_output.stdout).unwrap())
}

/// `lindera list`, deprecated, lists what `lindera dictionary list` lists.
#[test]
fn deprecated_list_runs_as_dictionary_list() {
    let dictionaries = tempfile::tempdir().unwrap();
    let output = assert_deprecated_name_runs_as_dictionary("list", |command| {
        command
            .env("LINDERA_DICTIONARIES_DIR", dictionaries.path())
            .env_remove("LINDERA_DATA_DIR");
    });
    assert!(output.status.success());
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .starts_with("NAME")
    );
}

/// `lindera download`, deprecated, gives the path `lindera dictionary
/// download` gives. The dictionary is in place and built by this version,
/// so nothing is downloaded.
#[test]
fn deprecated_download_runs_as_dictionary_download() {
    let dir = tempfile::tempdir().unwrap();
    let (dict, _) = build_four_by_four_dictionary(dir.path());
    let dictionaries = dir.path().join("dictionaries");
    std::fs::create_dir(&dictionaries).unwrap();
    std::fs::rename(&dict, dictionaries.join("ipadic")).unwrap();

    let output = assert_deprecated_name_runs_as_dictionary("download", |command| {
        command
            .arg("ipadic")
            .env("LINDERA_DICTIONARIES_DIR", &dictionaries)
            .env_remove("LINDERA_DATA_DIR");
    });
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim_end(),
        dictionaries.join("ipadic").to_str().unwrap()
    );
}

/// A deprecated name fails as the new form does, with the same exit code,
/// after its warning.
#[test]
fn deprecated_build_fails_as_dictionary_build() {
    let dir = tempfile::tempdir().unwrap();
    let output = assert_deprecated_name_runs_as_dictionary("build", |command| {
        command
            .args(["--src", dir.path().join("missing").to_str().unwrap()])
            .args(["--dest", dir.path().join("dict").to_str().unwrap()])
            .args([
                "--metadata",
                dir.path().join("missing.json").to_str().unwrap(),
            ]);
    });
    assert_eq!(output.status.code(), Some(1));
    assert!(!output.stderr.is_empty());
}

/// An argument that clap rejects ends a deprecated name as it ends the new
/// form, with exit code 2 and the message of clap, and without the warning:
/// the command has not run.
#[test]
fn deprecated_name_with_a_wrong_argument_fails_as_before() {
    for arguments in [
        &["download", "no-such-dictionary"][..],
        &["dictionary", "download", "no-such-dictionary"],
    ] {
        let output = lindera().args(arguments).output().unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert_eq!(output.status.code(), Some(2), "{arguments:?}: {stderr}");
        assert!(
            stderr.starts_with("error: invalid value 'no-such-dictionary'"),
            "{arguments:?}: {stderr}"
        );
    }
}

/// `lindera build`, deprecated, builds what `lindera dictionary build`
/// builds.
#[test]
fn deprecated_build_runs_as_dictionary_build() {
    let dir = tempfile::tempdir().unwrap();
    let source = write_four_by_four_source(dir.path());
    let metadata = dir.path().join("metadata.json");
    std::fs::write(
        &metadata,
        serde_json::to_vec(&lindera::dictionary::Metadata::default()).unwrap(),
    )
    .unwrap();
    // One destination for each form: the first argument tells them apart.
    let destination = |command: &Command| {
        let new_form = command.get_args().next().unwrap() == "dictionary";
        dir.path().join(if new_form { "new" } else { "old" })
    };

    let output = assert_deprecated_name_runs_as_dictionary("build", |command| {
        let destination = destination(command);
        command
            .args(["--src", source.to_str().unwrap()])
            .args(["--dest", destination.to_str().unwrap()])
            .args(["--metadata", metadata.to_str().unwrap()]);
    });
    assert!(output.status.success());
    for file in DICTIONARY_FILES {
        assert_eq!(
            std::fs::read(dir.path().join("old").join(file)).unwrap(),
            std::fs::read(dir.path().join("new").join(file)).unwrap(),
            "{file} differs"
        );
    }
}

/// A deprecated name with a stderr that has no reader: the warning is
/// dropped, and the command writes its result and ends with exit code 0
/// (#1338).
#[test]
fn deprecated_list_ends_without_a_stderr_reader() {
    let dictionaries = tempfile::tempdir().unwrap();
    let run = |arguments: &[&str]| {
        let mut command = lindera_process();
        command
            .args(arguments)
            .env("LINDERA_DICTIONARIES_DIR", dictionaries.path())
            .env_remove("LINDERA_DATA_DIR");
        run_without_stderr_reader(command)
    };
    let stdout = run(&["list"]);
    assert!(stdout.starts_with("NAME"), "got: {stdout}");
    assert_eq!(stdout, run(&["dictionary", "list"]));
}

#[test]
fn version_matches_crate() {
    let output = lindera().arg("--version").output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains(env!("CARGO_PKG_VERSION")));
}

/// Returns the command with the dictionaries directory set to `dir` and
/// `LINDERA_DATA_DIR` removed, so that the user's environment and default
/// directory do not leak into the test.
fn lindera_with_dictionaries_dir(dir: &Path) -> Command {
    let mut command = lindera();
    command
        .env("LINDERA_DICTIONARIES_DIR", dir)
        .env_remove("LINDERA_DATA_DIR");
    command
}

/// The files of a complete pre-built dictionary directory, with dummy
/// content: what `lindera dictionary download` checks, not a loadable dictionary.
const DICTIONARY_FILES: [&str; 9] = [
    "metadata.json",
    "char_def.bin",
    "matrix.mtx",
    "dict.trie",
    "dict.valsidx",
    "dict.vals",
    "dict.wordsidx",
    "dict.words",
    "unk.bin",
];

/// Writes [`DICTIONARY_FILES`] into `dir`, creating it.
fn write_dictionary_files(dir: &Path) {
    std::fs::create_dir_all(dir).unwrap();
    for file in DICTIONARY_FILES {
        std::fs::write(dir.join(file), b"test").unwrap();
    }
}

/// With an empty dictionaries directory, `lindera dictionary list` shows the embedded
/// dictionaries, each with the CLI's version, and says on stderr that the
/// directory holds none (#1303).
#[test]
fn list_succeeds() {
    let dictionaries_dir = tempfile::tempdir().unwrap();
    let output = lindera_with_dictionaries_dir(dictionaries_dir.path())
        .args(["dictionary", "list"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stdout.starts_with("NAME") && stdout.contains("DICT"),
        "got: {stdout}"
    );
    assert!(
        stderr.contains(&format!(
            "No dictionaries in {}",
            dictionaries_dir.path().display()
        )),
        "got: {stderr}"
    );

    #[cfg(feature = "embed-ipadic")]
    {
        let line = stdout
            .lines()
            .find(|line| line.ends_with("embedded://ipadic"))
            .unwrap_or_else(|| panic!("embedded ipadic should be listed, got: {stdout}"));
        let cells: Vec<&str> = line.split_whitespace().collect();
        assert_eq!(
            cells,
            [
                "ipadic",
                env!("CARGO_PKG_VERSION"),
                "ok",
                "embedded://ipadic"
            ],
            "got: {stdout}"
        );
    }
}

/// `lindera dictionary list` shows a dictionary built by `lindera dictionary build` in the
/// dictionaries directory with the CLI's version, and reports a
/// subdirectory without `metadata.json` on stderr instead (#1303).
#[test]
fn list_shows_a_built_dictionary_with_its_version() {
    let dir = tempfile::tempdir().unwrap();
    // `dict` is the dictionary; `source` holds its CSV files, no
    // metadata.json.
    let (dict, _) = build_four_by_four_dictionary(dir.path());

    let output = lindera_with_dictionaries_dir(dir.path())
        .args(["dictionary", "list"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    let dict = dict.display().to_string();
    let line = stdout
        .lines()
        .find(|line| line.ends_with(&dict))
        .unwrap_or_else(|| panic!("the built dictionary should be listed, got: {stdout}"));
    let cells: Vec<&str> = line.split_whitespace().collect();
    assert_eq!(
        cells,
        ["dict", env!("CARGO_PKG_VERSION"), "ok", dict.as_str()],
        "got: {stdout}"
    );
    assert!(
        stderr.contains(&format!(
            "Skipped {}: not a dictionary (no metadata.json)",
            dir.path().join("source").display()
        )),
        "got: {stderr}"
    );
}

#[test]
fn tokenize_with_invalid_dictionary_fails() {
    let output = lindera()
        .args(["tokenize", "--dict", "/nonexistent/dictionary/path"])
        .write_stdin("テスト\n")
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(!output.stderr.is_empty());
}

#[test]
fn download_help_lists_dictionary_names() {
    let output = lindera()
        .args(["dictionary", "download", "--help"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("ipadic-neologd"), "got: {stdout}");
    assert!(stdout.contains("cc-cedict"), "got: {stdout}");
    assert!(stdout.contains("--force"), "got: {stdout}");
}

#[test]
fn download_with_invalid_name_fails() {
    let output = lindera()
        .args(["dictionary", "download", "no-such-dictionary"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("ipadic"), "got: {stderr}");
}

/// Writes the files of a downloaded model of the dependency parser into
/// `dir`, creating it, with dummy content and a `model.json` that says
/// `version` built it: what `lindera dependency download` and `lindera
/// dependency list` check, not a model that can be loaded.
fn write_model_files(dir: &Path, version: &str) {
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join("dependency.model"), b"test").unwrap();
    std::fs::write(dir.join("NOTICE.txt"), b"test").unwrap();
    std::fs::write(
        dir.join("model.json"),
        format!(
            "{{\"name\": \"dependency-ipadic\", \"dictionary\": \"ipadic\", \"lindera_version\": \"{version}\"}}"
        ),
    )
    .unwrap();
}

/// `lindera dependency download ipadic` prints the model file, the value of
/// `--model` and of `model` of the token filter, and not its directory. The
/// model is in place and of this version, so nothing is downloaded (#1440,
/// #1482).
#[cfg(feature = "dependency")]
#[test]
fn dependency_download_prints_the_model_file_of_a_model_in_place() {
    let dictionaries = tempfile::tempdir().unwrap();
    let model = dictionaries.path().join("dependency-ipadic");
    write_model_files(&model, env!("CARGO_PKG_VERSION"));

    let output = lindera_with_dictionaries_dir(dictionaries.path())
        .args(["dependency", "download", "ipadic"])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!("{}\n", model.join("dependency.model").display())
    );
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.contains("Model 'ipadic' is already downloaded"),
        "got: {stderr}"
    );
}

/// `lindera dependency download` takes the dictionaries that have a model,
/// and no other name.
#[cfg(feature = "dependency")]
#[test]
fn dependency_download_refuses_a_dictionary_without_a_model() {
    let dictionaries = tempfile::tempdir().unwrap();
    for name in ["ko-dic", "dependency-ipadic"] {
        let output = lindera_with_dictionaries_dir(dictionaries.path())
            .args(["dependency", "download", name])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2), "{name}");
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(
            stderr.contains(&format!("invalid value '{name}'")),
            "{name}: {stderr}"
        );
        assert!(
            stderr.contains("[possible values: ipadic, unidic, unidic-cwj, unidic-csj]"),
            "{name}: {stderr}"
        );
    }
}

/// `lindera dictionary download` takes the dictionaries: the name of a model, which it
/// took before `lindera dependency download` was there, is refused, with
/// nothing downloaded (#1482).
#[test]
fn download_refuses_the_name_of_a_model() {
    let dictionaries = tempfile::tempdir().unwrap();
    let output = lindera_with_dictionaries_dir(dictionaries.path())
        .args(["dictionary", "download", "dependency-ipadic"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.contains("invalid value 'dependency-ipadic'"),
        "got: {stderr}"
    );
    assert!(output.stdout.is_empty());
    assert_eq!(std::fs::read_dir(dictionaries.path()).unwrap().count(), 0);
}

/// `lindera dependency list` shows the downloaded models, each by its
/// dictionary, with the model file in the last column; a model of another
/// version is marked (#1440, #1482).
#[cfg(feature = "dependency")]
#[test]
fn dependency_list_shows_the_models_by_their_dictionary() {
    let dictionaries = tempfile::tempdir().unwrap();
    let model = dictionaries.path().join("dependency-ipadic");
    write_model_files(&model, env!("CARGO_PKG_VERSION"));
    write_model_files(&dictionaries.path().join("dependency-old"), "0.0.1");

    let output = lindera_with_dictionaries_dir(dictionaries.path())
        .args(["dependency", "list"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(!stderr.contains("No models"), "got: {stderr}");

    let cells =
        |line: &str| -> Vec<String> { line.split_whitespace().map(str::to_string).collect() };
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(
        cells(lines[0]),
        ["DICTIONARY", "VERSION", "STATUS", "MODEL"],
        "got: {stdout}"
    );
    let file = model.join("dependency.model").display().to_string();
    // A build that embeds a model lists that one first.
    let rows: Vec<Vec<String>> = lines[1..]
        .iter()
        .map(|line| cells(line))
        .filter(|row| row.last().map(String::as_str) != Some("embedded://ipadic"))
        .collect();
    assert_eq!(rows.len(), 2, "got: {stdout}");
    assert_eq!(
        rows[0],
        ["ipadic", env!("CARGO_PKG_VERSION"), "ok", &file],
        "got: {stdout}"
    );
    assert_eq!(rows[1][..4], ["old", "0.0.1", "other", "version"]);
}

/// Without a model in place, `lindera dependency list` says how to get one,
/// and its table has the header alone, or the models of the build.
#[cfg(feature = "dependency")]
#[test]
fn dependency_list_says_how_to_download_a_model() {
    let dictionaries = tempfile::tempdir().unwrap();
    let output = lindera_with_dictionaries_dir(dictionaries.path())
        .args(["dependency", "list"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stdout.starts_with("DICTIONARY  VERSION  STATUS  MODEL\n"),
        "got: {stdout}"
    );
    let embedded = stdout.lines().skip(1).count();
    assert!(
        stdout
            .lines()
            .skip(1)
            .all(|line| line.contains("embedded://")),
        "got: {stdout}"
    );
    assert_eq!(
        stderr.contains("run 'lindera dependency download <dictionary>'"),
        embedded == 0,
        "got: {stderr}"
    );
}

/// `lindera dictionary list` shows the dictionaries. A model in place is not in its
/// table, and is not reported as a directory that was skipped (#1482).
#[test]
fn list_leaves_the_models_to_dependency_list() {
    let dictionaries = tempfile::tempdir().unwrap();
    write_model_files(
        &dictionaries.path().join("dependency-ipadic"),
        env!("CARGO_PKG_VERSION"),
    );

    let output = lindera_with_dictionaries_dir(dictionaries.path())
        .args(["dictionary", "list"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(!stderr.contains("Skipped"), "got: {stderr}");
    assert!(
        stdout.lines().next().unwrap().ends_with("DICT"),
        "got: {stdout}"
    );
    assert!(!stdout.contains("MODEL"), "got: {stdout}");
    assert!(!stdout.contains("dependency-ipadic"), "got: {stdout}");
}

/// `--dict` takes a URI or a path; a dictionary name fails with the two ways
/// to name the dictionary (#1303).
#[test]
fn tokenize_rejects_a_dictionary_name() {
    let dictionaries_dir = tempfile::tempdir().unwrap();
    let output = lindera_with_dictionaries_dir(dictionaries_dir.path())
        .args(["tokenize", "--dict", "ipadic"])
        .write_stdin("テスト\n")
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.contains("--dict takes a URI or a path"),
        "got: {stderr}"
    );
    assert!(stderr.contains("embedded://ipadic"), "got: {stderr}");
    let dictionary = dictionaries_dir.path().join("ipadic");
    assert!(
        stderr.contains(&dictionary.display().to_string()),
        "got: {stderr}"
    );
}

/// An error of the tokenizer is written once, with the kind the library
/// gives it, and the command exits with 1: the command does not wrap it in
/// one of its own, whose `Caused by:` wrote the message again (#1621).
/// `embedded://nosuch` fails whatever the build embeds.
#[test]
fn an_error_of_the_tokenizer_is_written_once() {
    let output = lindera()
        .args(["tokenize", "--dict", "embedded://nosuch"])
        .write_stdin("東京\n")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.starts_with(
            "Error: LinderaError { kind: Parse, source: failed to build tokenizer: \
             LinderaError(kind=Dictionary, source=embedded://nosuch: no dictionary is named nosuch;"
        ),
        "got: {stderr}"
    );
    assert_eq!(
        stderr.matches("no dictionary is named nosuch").count(),
        1,
        "got: {stderr}"
    );
    assert!(!stderr.contains("Caused by"), "got: {stderr}");
    assert!(stderr.ends_with(") }\n"), "got: {stderr}");
}

/// `--system-dict` takes what `--dict` takes, so a dictionary name fails in
/// the same way, before the user dictionary is built (#1303).
#[test]
fn build_user_rejects_a_dictionary_name_for_the_system_dictionary() {
    let dir = tempfile::tempdir().unwrap();
    let metadata = dir.path().join("metadata.json");
    std::fs::write(
        &metadata,
        serde_json::to_vec(&lindera::dictionary::Metadata::default()).unwrap(),
    )
    .unwrap();
    let user_csv = dir.path().join("userdic.csv");
    std::fs::write(
        &user_csv,
        "東京タワー,0,0,-1000,名詞,固有名詞,一般,*,*,*,東京タワー,トウキョウタワー,トウキョウタワー\n",
    )
    .unwrap();
    let user_dest = dir.path().join("user");
    let dictionaries_dir = dir.path().join("dictionaries");

    let output = lindera_with_dictionaries_dir(&dictionaries_dir)
        .args([
            "dictionary",
            "build",
            "--user",
            "--src",
            user_csv.to_str().unwrap(),
        ])
        .args(["--dest", user_dest.to_str().unwrap()])
        .args(["--metadata", metadata.to_str().unwrap()])
        .args(["--system-dict", "ipadic"])
        .output()
        .unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(!output.status.success(), "got: {stderr}");
    assert!(
        stderr.contains("--system-dict takes a URI or a path"),
        "got: {stderr}"
    );
    assert!(stderr.contains("embedded://ipadic"), "got: {stderr}");
    assert!(
        stderr.contains(&dictionaries_dir.join("ipadic").display().to_string()),
        "got: {stderr}"
    );
    assert!(!user_dest.join("userdic.bin").exists());
}

#[test]
fn list_reads_the_dictionaries_dir_variable() {
    let dictionaries_dir = tempfile::tempdir().unwrap();
    let dictionary = dictionaries_dir.path().join("ipadic");
    write_dictionary_files(&dictionary);

    let output = lindera_with_dictionaries_dir(dictionaries_dir.path())
        .args(["dictionary", "list"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stdout.contains(&dictionary.display().to_string()),
        "got: {stdout}"
    );
    assert!(!stderr.contains("Warning"), "got: {stderr}");
}

#[test]
fn list_reads_the_deprecated_data_dir_variable_with_a_warning() {
    let data_dir = tempfile::tempdir().unwrap();
    let dictionary = data_dir.path().join("dictionaries").join("ipadic");
    write_dictionary_files(&dictionary);

    let output = lindera()
        .env("LINDERA_DATA_DIR", data_dir.path())
        .env_remove("LINDERA_DICTIONARIES_DIR")
        .args(["dictionary", "list"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stdout.contains(&dictionary.display().to_string()),
        "got: {stdout}"
    );
    assert!(
        stderr.contains("Warning: LINDERA_DATA_DIR is deprecated"),
        "got: {stderr}"
    );
}

#[test]
fn list_prefers_the_dictionaries_dir_variable_over_the_deprecated_one() {
    let dictionaries_dir = tempfile::tempdir().unwrap();
    let dictionary = dictionaries_dir.path().join("ipadic");
    write_dictionary_files(&dictionary);
    let data_dir = tempfile::tempdir().unwrap();
    let ignored = data_dir.path().join("dictionaries").join("ipadic");
    write_dictionary_files(&ignored);

    let output = lindera()
        .env("LINDERA_DICTIONARIES_DIR", dictionaries_dir.path())
        .env("LINDERA_DATA_DIR", data_dir.path())
        .args(["dictionary", "list"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stdout.contains(&dictionary.display().to_string()),
        "got: {stdout}"
    );
    assert!(
        !stdout.contains(&ignored.display().to_string()),
        "got: {stdout}"
    );
    assert!(
        stderr.contains("Warning: LINDERA_DATA_DIR is ignored"),
        "got: {stderr}"
    );
}

/// Writes the source of a hand-made system dictionary with a 4x4 connection
/// matrix (context IDs 0 to 3) into `dir/source`, in the IPADIC layout.
///
/// Returns the source directory.
fn write_four_by_four_source(dir: &Path) -> PathBuf {
    let source = dir.join("source");
    std::fs::create_dir(&source).unwrap();
    std::fs::write(
        source.join("char.def"),
        "DEFAULT 0 1 0\nSPACE 0 1 0\nKANJI 0 0 2\n0x0020 SPACE\n0x4E00..0x9FFF KANJI\n",
    )
    .unwrap();
    std::fs::write(
        source.join("unk.def"),
        "DEFAULT,0,0,10000,補助記号,一般,*,*,*,*,*,*,*\n\
         SPACE,0,0,10000,空白,*,*,*,*,*,*,*,*\n\
         KANJI,0,0,10000,名詞,一般,*,*,*,*,*,*,*\n",
    )
    .unwrap();
    std::fs::write(
        source.join("lex.csv"),
        "東京,2,2,0,名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トウキョウ\n",
    )
    .unwrap();
    let mut matrix_def = String::from("4 4\n");
    for right_id in 0..4 {
        for left_id in 0..4 {
            matrix_def.push_str(&format!("{right_id} {left_id} 100\n"));
        }
    }
    std::fs::write(source.join("matrix.def"), matrix_def).unwrap();
    source
}

/// Builds a hand-made system dictionary with a 4x4 connection matrix
/// (context IDs 0 to 3) in `dir`, so that no embedded dictionary is needed.
///
/// Returns the built dictionary directory and its `metadata.json`, the
/// default metadata, which has the IPADIC layout.
fn build_four_by_four_dictionary(dir: &Path) -> (PathBuf, PathBuf) {
    let source = write_four_by_four_source(dir);
    let metadata = dir.join("metadata.json");
    std::fs::write(
        &metadata,
        serde_json::to_vec(&lindera::dictionary::Metadata::default()).unwrap(),
    )
    .unwrap();

    let dict = dir.join("dict");
    let output = lindera()
        .args(["dictionary", "build", "--src", source.to_str().unwrap()])
        .args(["--dest", dict.to_str().unwrap()])
        .args(["--metadata", metadata.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "system build failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    (dict, metadata)
}

/// Runs `lindera dictionary build --user` on `user_csv` into `dest`, with `extra_args`.
fn build_user_dictionary(
    user_csv: &Path,
    dest: &Path,
    metadata: &Path,
    extra_args: &[&str],
) -> std::process::Output {
    lindera()
        .args([
            "dictionary",
            "build",
            "--user",
            "--src",
            user_csv.to_str().unwrap(),
        ])
        .args(["--dest", dest.to_str().unwrap()])
        .args(["--metadata", metadata.to_str().unwrap()])
        .args(extra_args)
        .output()
        .unwrap()
}

/// A user dictionary whose context IDs lie outside the system dictionary's
/// connection matrix builds when `lindera dictionary build --user` is not given the
/// system dictionary, and `lindera tokenize` then reports it as an error
/// instead of panicking when the entry matches the input (#1171). The `.bin`
/// is checked when it is combined with the system dictionary, by word id;
/// the `.csv` is checked as it is built for the system dictionary, by CSV
/// line and surface (#1187).
#[test]
fn tokenize_rejects_user_dictionary_context_ids_outside_the_matrix() {
    let dir = tempfile::tempdir().unwrap();
    let (dict, metadata) = build_four_by_four_dictionary(dir.path());
    // The entry of the issue report: context IDs 60000 against a 4x4 matrix.
    let user_csv = dir.path().join("userdic.csv");
    std::fs::write(
        &user_csv,
        "東京都,60000,60000,-1000,名詞,固有名詞,地域,一般,*,*,東京都,トウキョウト,トウキョウト\n",
    )
    .unwrap();
    let user_dest = dir.path().join("user");
    let output = build_user_dictionary(&user_csv, &user_dest, &metadata, &[]);
    assert!(
        output.status.success(),
        "user build failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    for (user_dictionary, names_the_entry) in [
        (
            user_dest.join("userdic.bin"),
            "user dictionary entry 0 (名詞,固有名詞,地域,一般,*,*,東京都,トウキョウト,トウキョウト)",
        ),
        (user_csv, "user dictionary line 1 (surface: '東京都')"),
    ] {
        let output = lindera()
            .args(["tokenize", "--dict", dict.to_str().unwrap()])
            .args(["--user-dict", user_dictionary.to_str().unwrap()])
            .write_stdin("東京都\n")
            .output()
            .unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(!output.status.success(), "got: {stderr}");
        assert!(
            stderr.contains(&format!(
                "{names_the_entry}: left context id 60000 is out of range"
            )),
            "got: {stderr}"
        );
        assert!(!stderr.contains("panicked"), "got: {stderr}");
    }
}

/// With `--system-dict`, `lindera dictionary build --user` checks every row's context
/// IDs against the system dictionary's matrix and fails on a row outside
/// it, naming its CSV line and surface, without writing the output (#1182).
#[test]
fn build_user_with_system_dict_rejects_context_ids_outside_the_matrix() {
    let dir = tempfile::tempdir().unwrap();
    let (dict, metadata) = build_four_by_four_dictionary(dir.path());
    let user_csv = dir.path().join("userdic.csv");
    std::fs::write(
        &user_csv,
        "東京タワー,3,3,-1000,名詞,固有名詞,一般,*,*,*,東京タワー,トウキョウタワー,トウキョウタワー\n\
         東京都,60000,1,-1000,名詞,固有名詞,地域,一般,*,*,東京都,トウキョウト,トウキョウト\n",
    )
    .unwrap();
    let user_dest = dir.path().join("user");

    let output = build_user_dictionary(
        &user_csv,
        &user_dest,
        &metadata,
        &["--system-dict", dict.to_str().unwrap()],
    );
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(!output.status.success(), "got: {stderr}");
    assert!(
        stderr.contains(
            "user dictionary line 2 (surface: '東京都'): left context id 60000 is out of range \
             for the connection matrix (matrix.def size 4 4; left context ids must be below 4)"
        ),
        "got: {stderr}"
    );
    assert!(!stderr.contains("panicked"), "got: {stderr}");
    assert!(!user_dest.join("userdic.bin").exists());
}

/// A user dictionary whose context IDs are all inside the matrix builds with
/// `--system-dict`, the last cell of each axis included.
#[test]
fn build_user_with_system_dict_accepts_context_ids_inside_the_matrix() {
    let dir = tempfile::tempdir().unwrap();
    let (dict, metadata) = build_four_by_four_dictionary(dir.path());
    let user_csv = dir.path().join("userdic.csv");
    std::fs::write(
        &user_csv,
        "東京タワー,3,3,-1000,名詞,固有名詞,一般,*,*,*,東京タワー,トウキョウタワー,トウキョウタワー\n",
    )
    .unwrap();
    let user_dest = dir.path().join("user");

    let output = build_user_dictionary(
        &user_csv,
        &user_dest,
        &metadata,
        &["--system-dict", dict.to_str().unwrap()],
    );
    assert!(
        output.status.success(),
        "got: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(user_dest.join("userdic.bin").exists());
}

/// `--system-dict` names the system dictionary a user dictionary is for, so
/// it is rejected without `--user`.
#[test]
fn build_system_dict_requires_user() {
    let dir = tempfile::tempdir().unwrap();
    let output = lindera()
        .args(["dictionary", "build", "--src", dir.path().to_str().unwrap()])
        .args(["--dest", dir.path().join("dict").to_str().unwrap()])
        .args([
            "--metadata",
            dir.path().join("metadata.json").to_str().unwrap(),
        ])
        .args(["--system-dict", "embedded://ipadic"])
        .output()
        .unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(!output.status.success(), "got: {stderr}");
    assert!(stderr.contains("--user"), "got: {stderr}");
}

/// `lindera dictionary build` takes the context-ID frequency histogram of a dictionary
/// with `connection_id_mapping` from `--context-id-freq` alone. The variables
/// that the dictionary crates' build scripts read, here naming a file that
/// does not exist, are not read: they took precedence over the option and
/// failed the build before #1308.
#[test]
fn build_takes_the_context_id_freq_from_the_option_alone() {
    let dir = tempfile::tempdir().unwrap();
    let source = write_four_by_four_source(dir.path());
    let metadata = dir.path().join("metadata.json");
    std::fs::write(
        &metadata,
        serde_json::to_vec(&lindera::dictionary::Metadata {
            connection_id_mapping: true,
            ..Default::default()
        })
        .unwrap(),
    )
    .unwrap();
    let histogram = dir.path().join("context_id_freq.txt");
    std::fs::write(&histogram, "4 4\n0 1 3 2\n0 1 3 2\n").unwrap();
    let missing = dir.path().join("missing.txt");

    let output = lindera()
        .args(["dictionary", "build", "--src", source.to_str().unwrap()])
        .args(["--dest", dir.path().join("dict").to_str().unwrap()])
        .args(["--metadata", metadata.to_str().unwrap()])
        .args(["--context-id-freq", histogram.to_str().unwrap()])
        .env("LINDERA_BUILD_CONTEXT_ID_FREQ_FILE", &missing)
        .env("LINDERA_CTX_FREQ_FILE", &missing)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "got: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// `lindera dictionary build` rejects a `char.def` category without an `unk.def` line,
/// as `mecab-dict-index` does. Such a dictionary used to build, and its
/// output then stopped before a character of the category that no word
/// covers (#1195).
#[test]
fn build_rejects_a_char_def_category_without_an_unk_def_line() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("source");
    std::fs::create_dir(&source).unwrap();
    std::fs::write(
        source.join("char.def"),
        "DEFAULT 0 1 0\nSPACE 0 1 0\n0x0020 SPACE\n",
    )
    .unwrap();
    std::fs::write(
        source.join("unk.def"),
        "DEFAULT,0,0,10000,補助記号,一般,*,*,*,*,*,*,*\n",
    )
    .unwrap();
    std::fs::write(
        source.join("lex.csv"),
        "東京,0,0,0,名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トウキョウ\n",
    )
    .unwrap();
    std::fs::write(source.join("matrix.def"), "1 1\n0 0 0\n").unwrap();
    let metadata = dir.path().join("metadata.json");
    std::fs::write(
        &metadata,
        serde_json::to_vec(&lindera::dictionary::Metadata::default()).unwrap(),
    )
    .unwrap();

    let output = lindera()
        .args(["dictionary", "build", "--src", source.to_str().unwrap()])
        .args(["--dest", dir.path().join("dict").to_str().unwrap()])
        .args(["--metadata", metadata.to_str().unwrap()])
        .output()
        .unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(!output.status.success(), "got: {stderr}");
    assert!(
        stderr.contains(&format!(
            "{}: no line for category SPACE, which char.def defines",
            source.join("unk.def").display()
        )),
        "got: {stderr}"
    );
}

/// Builds a dictionary of the words `a`, `b` (context IDs 1, cost 100 each)
/// and `ab` (context IDs 2, cost 150) with the given `matrix.def`, and
/// returns the wakati output of `lindera tokenize` for `ab`.
fn tokenize_ab_with_matrix_def(dir: &Path, matrix_def: &str) -> String {
    let source = dir.join("source");
    std::fs::create_dir(&source).unwrap();
    std::fs::write(
        source.join("char.def"),
        "DEFAULT 0 1 0\nSPACE 0 1 0\n0x0020 SPACE\n",
    )
    .unwrap();
    std::fs::write(
        source.join("unk.def"),
        "DEFAULT,1,1,10000,名詞,一般,*,*,*,*,*,*,*\n\
         SPACE,1,1,10000,記号,空白,*,*,*,*,*,*,*\n",
    )
    .unwrap();
    std::fs::write(
        source.join("lex.csv"),
        "a,1,1,100,名詞,一般,*,*,*,*,a,エー,エー\n\
         b,1,1,100,名詞,一般,*,*,*,*,b,ビー,ビー\n\
         ab,2,2,150,名詞,一般,*,*,*,*,ab,エービー,エービー\n",
    )
    .unwrap();
    std::fs::write(source.join("matrix.def"), matrix_def).unwrap();
    let metadata = dir.join("metadata.json");
    std::fs::write(
        &metadata,
        serde_json::to_vec(&lindera::dictionary::Metadata::default()).unwrap(),
    )
    .unwrap();
    let dict = dir.join("dict");
    lindera()
        .args(["dictionary", "build", "--src", source.to_str().unwrap()])
        .args(["--dest", dict.to_str().unwrap()])
        .args(["--metadata", metadata.to_str().unwrap()])
        .assert()
        .success();

    let output = lindera()
        .args(["tokenize", "--dict", dict.to_str().unwrap()])
        .args(["--output", "wakati"])
        .write_stdin("ab\n")
        .output()
        .unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

/// `lindera dictionary build` gives a cell that `matrix.def` leaves out the cost 0, as
/// `mecab-dict-index` does. Such a cell cost 32767 before (#1211).
#[test]
fn build_gives_a_cell_missing_from_matrix_def_the_cost_0() {
    // The matrix lists only the cells on the path `a / b`, which costs 200.
    // The path through `ab` costs 150 plus the two cells (0, 2) and (2, 0)
    // that it leaves out, so it wins when they cost 0. MeCab 0.996 outputs
    // `ab` for this dictionary.
    let sparse = "3 3\n0 1 0\n1 1 0\n1 0 0\n";
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(tokenize_ab_with_matrix_def(dir.path(), sparse), "ab\n");

    // With the two cells listed at 32767, `a / b` wins, as in MeCab: the
    // missing cells decide the result above.
    let listed = format!("{sparse}0 2 32767\n2 0 32767\n");
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(tokenize_ab_with_matrix_def(dir.path(), &listed), "a b\n");
}

/// Runs `lindera tokenize --dict <dict>` on `input`, with `RUST_LOG` set to
/// `rust_log`, or unset when it is `None`.
fn tokenize_with_rust_log(
    dict: &Path,
    input: &str,
    rust_log: Option<&str>,
) -> std::process::Output {
    let mut command = lindera();
    command
        .args(["tokenize", "--dict", dict.to_str().unwrap()])
        .write_stdin(input);
    match rust_log {
        Some(filter) => command.env("RUST_LOG", filter),
        None => command.env_remove("RUST_LOG"),
    };
    command.output().unwrap()
}

/// A line without a sentence delimiter for more than 32 KiB makes the
/// segmenter force a sentence boundary with a warning, which the CLI writes
/// to stderr by default and hides with `RUST_LOG=error`. stdout is the same
/// either way (#1107).
#[test]
fn tokenize_writes_the_forced_cut_warning_to_stderr() {
    let dir = tempfile::tempdir().unwrap();
    let (dict, _) = build_four_by_four_dictionary(dir.path());
    // One forced cut, at 32 KiB.
    let input = format!("{}\n", "a".repeat(40_000));
    let warning = "forcing a sentence boundary";

    let default = tokenize_with_rust_log(&dict, &input, None);
    let default_stderr = String::from_utf8(default.stderr).unwrap();
    assert!(default.status.success(), "got: {default_stderr}");
    assert_eq!(
        default_stderr.matches(warning).count(),
        1,
        "got: {default_stderr}"
    );

    let quiet = tokenize_with_rust_log(&dict, &input, Some("error"));
    let quiet_stderr = String::from_utf8(quiet.stderr).unwrap();
    assert!(quiet.status.success(), "got: {quiet_stderr}");
    assert!(quiet_stderr.is_empty(), "got: {quiet_stderr}");

    let stdout = String::from_utf8(default.stdout).unwrap();
    assert!(stdout.contains("aaaa"), "got: {stdout}");
    assert!(!stdout.contains(warning), "got: {stdout}");
    assert_eq!(stdout.as_bytes(), quiet.stdout.as_slice());
}

/// `lindera dictionary build` accepts an `unk.def` line whose left and right context
/// IDs differ without a warning, as `mecab-dict-index` does: every line of
/// mecab-ko-dic's `unk.def` is such a line (#1107).
#[test]
fn build_accepts_unk_def_lines_with_different_left_and_right_ids_silently() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("source");
    std::fs::create_dir(&source).unwrap();
    std::fs::write(
        source.join("char.def"),
        "DEFAULT 0 1 0\nSPACE 0 1 0\n0x0020 SPACE\n",
    )
    .unwrap();
    std::fs::write(
        source.join("unk.def"),
        "DEFAULT,0,1,10000,補助記号,一般,*,*,*,*,*,*,*\n\
         SPACE,1,0,10000,空白,*,*,*,*,*,*,*,*\n",
    )
    .unwrap();
    std::fs::write(
        source.join("lex.csv"),
        "東京,0,0,0,名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トウキョウ\n",
    )
    .unwrap();
    std::fs::write(
        source.join("matrix.def"),
        "2 2\n0 0 0\n0 1 0\n1 0 0\n1 1 0\n",
    )
    .unwrap();
    let metadata = dir.path().join("metadata.json");
    std::fs::write(
        &metadata,
        serde_json::to_vec(&lindera::dictionary::Metadata::default()).unwrap(),
    )
    .unwrap();

    let output = lindera()
        .args(["dictionary", "build", "--src", source.to_str().unwrap()])
        .args(["--dest", dir.path().join("dict").to_str().unwrap()])
        .args(["--metadata", metadata.to_str().unwrap()])
        .env_remove("RUST_LOG")
        .output()
        .unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(output.status.success(), "got: {stderr}");
    assert!(stderr.is_empty(), "got: {stderr}");
}

// The commands with a standard output that has no reader any more, as when
// it is piped into `head`: each ends quietly, with exit code 0 (#1316).

/// How long a command run by [`run_without_stdout_reader`] may take before it
/// is killed and the test fails, so that a command that goes on waiting for
/// input fails rather than hangs.
const NO_READER_TIMEOUT: Duration = Duration::from_secs(60);

/// Returns the writer of a pipe that has no reader.
///
/// The reader is dropped, and the writer is written to until a write fails
/// with a broken pipe. On macOS, `std::io::pipe` sets close-on-exec only after
/// creating the pipe, so a process that another test spawns at that moment
/// can keep the read end; once a write fails, no read end is left, and the
/// pipe cannot get a reader again.
fn pipe_without_reader() -> io::PipeWriter {
    let (reader, mut writer) = io::pipe().unwrap();
    drop(reader);
    let deadline = Instant::now() + NO_READER_TIMEOUT;
    loop {
        match writer.write(b"x") {
            Err(err) if err.kind() == io::ErrorKind::BrokenPipe => return writer,
            Err(err) => panic!("writing to the pipe failed: {err}"),
            Ok(_) => {
                assert!(
                    Instant::now() < deadline,
                    "the read end of the pipe was kept open"
                );
                thread::sleep(Duration::from_millis(10));
            }
        }
    }
}

/// The standard input of a command run by [`run_without_stdout_reader`].
enum Input {
    /// No input.
    Null,
    /// This text, then the end of the input.
    Closed(String),
    /// This text, with the input kept open until the command ends: a command
    /// that reads its input to the end waits for more, and is killed.
    KeptOpen(String),
}

/// Runs `command` with its standard output on a pipe without a reader and
/// `input` as its standard input, and asserts that it ends quietly: with
/// exit code 0, without a panic and without an `Error:` line on stderr.
///
/// # Arguments
///
/// * `command` - The command, with its arguments and environment.
/// * `input` - Its standard input.
///
/// # Returns
///
/// What the command wrote to stderr.
fn run_without_stdout_reader(mut command: std::process::Command, input: Input) -> String {
    command
        .stdout(pipe_without_reader())
        .stderr(Stdio::piped())
        .stdin(if matches!(input, Input::Null) {
            Stdio::null()
        } else {
            Stdio::piped()
        });
    let mut child = command.spawn().unwrap();

    let stdin = child.stdin.take();
    let feeder = thread::spawn(move || {
        let (text, keep_open) = match input {
            Input::Null => return None,
            Input::Closed(text) => (text, false),
            Input::KeptOpen(text) => (text, true),
        };
        let mut stdin = stdin.unwrap();
        // The write fails once the command has ended, which is expected.
        let _ = stdin.write_all(text.as_bytes());
        // Returned to the test, which drops it once the command has ended.
        keep_open.then_some(stdin)
    });
    let mut stderr = child.stderr.take().unwrap();
    let stderr_reader = thread::spawn(move || {
        let mut text = String::new();
        stderr.read_to_string(&mut text).unwrap();
        text
    });

    let deadline = Instant::now() + NO_READER_TIMEOUT;
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if Instant::now() >= deadline {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("{command:?} did not end within {NO_READER_TIMEOUT:?}");
        }
        thread::sleep(Duration::from_millis(10));
    };
    drop(feeder.join().unwrap());
    let stderr = stderr_reader.join().unwrap();

    assert!(
        status.success(),
        "{command:?} ended with {status}: {stderr}"
    );
    assert!(
        !stderr.contains("panicked"),
        "{command:?} panicked: {stderr}"
    );
    assert!(
        !stderr.lines().any(|line| line.starts_with("Error: ")),
        "{command:?} reported an error: {stderr}"
    );
    stderr
}

/// `lindera dictionary list` writes its table to stdout.
#[test]
fn list_ends_quietly_without_a_stdout_reader() {
    let dir = tempfile::tempdir().unwrap();
    let mut command = lindera_process();
    command
        .args(["dictionary", "list"])
        .env("LINDERA_DICTIONARIES_DIR", dir.path())
        .env_remove("LINDERA_DATA_DIR");
    run_without_stdout_reader(command, Input::Null);
}

/// `lindera dictionary download` writes the path of the dictionary to stdout. The
/// dictionary is in place and built by this version, so nothing is
/// downloaded.
#[test]
fn download_ends_quietly_without_a_stdout_reader() {
    let dir = tempfile::tempdir().unwrap();
    let (dict, _) = build_four_by_four_dictionary(dir.path());
    let dictionaries = dir.path().join("dictionaries");
    std::fs::create_dir(&dictionaries).unwrap();
    std::fs::rename(&dict, dictionaries.join("ipadic")).unwrap();

    let mut command = lindera_process();
    command
        .args(["dictionary", "download", "ipadic"])
        .env("LINDERA_DICTIONARIES_DIR", &dictionaries)
        .env_remove("LINDERA_DATA_DIR");
    let stderr = run_without_stdout_reader(command, Input::Null);
    assert!(
        stderr.contains("Dictionary 'ipadic' is already downloaded"),
        "got: {stderr}"
    );
}

/// Runs `lindera tokenize` with `args` on a hand-made dictionary, with its
/// standard output on a pipe without a reader and `input` as its standard
/// input, and asserts that it ends quietly.
fn tokenize_without_stdout_reader(args: &[&str], input: Input) {
    let dir = tempfile::tempdir().unwrap();
    let (dict, _) = build_four_by_four_dictionary(dir.path());
    let mut command = lindera_process();
    command
        .args(["tokenize", "--dict", dict.to_str().unwrap()])
        .args(args);
    run_without_stdout_reader(command, input);
}

/// Input lines whose output, in every format, is larger than the 8 KiB
/// buffer of `lindera tokenize`, so that a write fails while it tokenizes,
/// and smaller than a pipe buffer, so that the test can write them all at
/// once.
fn lines_beyond_the_output_buffer() -> String {
    "東京 東京 東京\n".repeat(1000)
}

/// `lindera tokenize` stops at the first write without a reader, and reads
/// no more input: its input is kept open, so reading on would wait for more.
#[test]
fn tokenize_stops_without_a_stdout_reader() {
    tokenize_without_stdout_reader(&[], Input::KeptOpen(lines_beyond_the_output_buffer()));
}

/// The JSON output goes through `serde_json`, whose error keeps the broken
/// pipe of the write.
#[test]
fn tokenize_json_stops_without_a_stdout_reader() {
    tokenize_without_stdout_reader(
        &["--output", "json"],
        Input::KeptOpen(lines_beyond_the_output_buffer()),
    );
}

/// The N-best results are written with their headers.
#[test]
fn tokenize_nbest_stops_without_a_stdout_reader() {
    tokenize_without_stdout_reader(
        &["--nbest", "2"],
        Input::KeptOpen(lines_beyond_the_output_buffer()),
    );
}

/// The output of one line stays in the buffer, so the write fails at the
/// final flush.
#[test]
fn tokenize_ends_quietly_at_the_final_flush_without_a_stdout_reader() {
    tokenize_without_stdout_reader(&[], Input::Closed("東京\n".to_string()));
}

/// On several threads, the reader thread waits in a read of the open input
/// while the output of the lines read is written, and the command ends at
/// the first write without a reader, as on one thread (#1402).
#[test]
fn tokenize_on_several_threads_stops_without_a_stdout_reader() {
    tokenize_without_stdout_reader(
        &["--max-threads", "4"],
        Input::KeptOpen(lines_beyond_the_output_buffer()),
    );
}

/// The JSON output on several threads (#1402).
#[test]
fn tokenize_json_on_several_threads_stops_without_a_stdout_reader() {
    tokenize_without_stdout_reader(
        &["--max-threads", "4", "--output", "json"],
        Input::KeptOpen(lines_beyond_the_output_buffer()),
    );
}

/// The N-best results on several threads (#1402).
#[test]
fn tokenize_nbest_on_several_threads_stops_without_a_stdout_reader() {
    tokenize_without_stdout_reader(
        &["--max-threads", "4", "--nbest", "2"],
        Input::KeptOpen(lines_beyond_the_output_buffer()),
    );
}

/// On several threads, the output of one line also stays in the buffer
/// until the final flush (#1402).
#[test]
fn tokenize_on_several_threads_ends_quietly_at_the_final_flush_without_a_stdout_reader() {
    tokenize_without_stdout_reader(&["--max-threads", "4"], Input::Closed("東京\n".to_string()));
}

/// On several threads, the warning of a forced cut goes to stderr from the
/// thread that tokenizes the line, once (#1402).
#[test]
fn tokenize_on_several_threads_writes_the_forced_cut_warning_to_stderr() {
    let dir = tempfile::tempdir().unwrap();
    let (dict, _) = build_four_by_four_dictionary(dir.path());
    let input = format!("{}\n", "a".repeat(40_000));
    let output = lindera()
        .args([
            "tokenize",
            "--dict",
            dict.to_str().unwrap(),
            "--max-threads",
            "4",
        ])
        .env_remove("RUST_LOG")
        .write_stdin(input)
        .output()
        .unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(output.status.success(), "got: {stderr}");
    assert_eq!(
        stderr.matches("forcing a sentence boundary").count(),
        1,
        "got: {stderr}"
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("aaaa"), "got: {stdout}");
}

/// `--max-threads` takes 1 or more (#1402).
#[test]
fn tokenize_rejects_zero_threads() {
    let output = lindera()
        .args([
            "tokenize",
            "--dict",
            "embedded://ipadic",
            "--max-threads",
            "0",
        ])
        .write_stdin("東京\n")
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("--max-threads"), "got: {stderr}");
}

/// `lindera dependency parse` stops at the first write without a reader, and
/// reads no more input: its input is kept open, so reading on would wait for
/// more. The lattice output of the lines is larger than the buffer of the
/// command, so a write fails while it parses.
#[cfg(all(feature = "dependency", feature = "embed-ipadic"))]
#[test]
fn dependency_parse_stops_without_a_stdout_reader() {
    let mut command = lindera_process();
    command.args([
        "dependency",
        "parse",
        "--dict",
        "embedded://ipadic",
        "--model",
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../resources/dependency/test_model_ipadic.bin"
        ),
    ]);
    run_without_stdout_reader(command, Input::KeptOpen("彼は本を読んだ。\n".repeat(1000)));
}

/// `lindera dependency evaluate` writes its counts to stdout.
#[cfg(all(feature = "dependency", feature = "train"))]
#[test]
fn dependency_evaluate_ends_quietly_without_a_stdout_reader() {
    let lattice = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../lindera-dependency/tests/data/dependency.lattice"
    );
    let mut command = lindera_process();
    command.args([
        "dependency",
        "evaluate",
        "--gold",
        lattice,
        "--system",
        lattice,
    ]);
    run_without_stdout_reader(command, Input::Null);
}

/// `lindera dependency list` writes its table to stdout, and `lindera
/// dependency download` the path of the model file. The model is in place
/// and of this version, so nothing is downloaded.
#[cfg(feature = "dependency")]
#[test]
fn dependency_list_and_download_end_quietly_without_a_stdout_reader() {
    let dir = tempfile::tempdir().unwrap();
    write_model_files(
        &dir.path().join("dependency-ipadic"),
        env!("CARGO_PKG_VERSION"),
    );
    for arguments in [
        &["dependency", "list"][..],
        &["dependency", "download", "ipadic"],
    ] {
        let mut command = lindera_process();
        command
            .args(arguments)
            .env("LINDERA_DICTIONARIES_DIR", dir.path())
            .env_remove("LINDERA_DATA_DIR");
        run_without_stdout_reader(command, Input::Null);
    }
}

// The commands with a stderr that has no reader: their own messages there are
// dropped, and they write their result and end with exit code 0 (#1338).

/// Runs `command` with its stderr on a pipe without a reader, and asserts
/// that it ends with exit code 0. A panic, which `eprintln!` raises on such a
/// stderr, ends it with 101.
///
/// # Arguments
///
/// * `command` - The command, with its arguments and environment.
///
/// # Returns
///
/// What the command wrote to stdout.
fn run_without_stderr_reader(mut command: std::process::Command) -> String {
    command
        .stderr(pipe_without_reader())
        .stdout(Stdio::piped())
        .stdin(Stdio::null());
    let mut child = command.spawn().unwrap();
    let mut stdout = child.stdout.take().unwrap();
    let stdout_reader = thread::spawn(move || {
        let mut text = String::new();
        stdout.read_to_string(&mut text).unwrap();
        text
    });

    let deadline = Instant::now() + NO_READER_TIMEOUT;
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if Instant::now() >= deadline {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("{command:?} did not end within {NO_READER_TIMEOUT:?}");
        }
        thread::sleep(Duration::from_millis(10));
    };
    let stdout = stdout_reader.join().unwrap();
    assert!(
        status.success(),
        "{command:?} ended with {status}; stdout: {stdout}"
    );
    stdout
}

/// `lindera dictionary list` writes `Skipped …` for a subdirectory without
/// `metadata.json` and `No dictionaries in …` for a directory without
/// dictionaries to stderr, and its table to stdout.
#[test]
fn list_writes_its_table_without_a_stderr_reader() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("not-a-dictionary")).unwrap();
    let mut command = lindera_process();
    command
        .args(["dictionary", "list"])
        .env("LINDERA_DICTIONARIES_DIR", dir.path())
        .env_remove("LINDERA_DATA_DIR");
    let stdout = run_without_stderr_reader(command);
    assert!(stdout.starts_with("NAME"), "got: {stdout}");
}

/// `lindera dictionary list` with only the deprecated `LINDERA_DATA_DIR` set writes its
/// deprecation warning to stderr.
#[test]
fn list_with_the_deprecated_data_dir_without_a_stderr_reader() {
    let dir = tempfile::tempdir().unwrap();
    let mut command = lindera_process();
    command
        .args(["dictionary", "list"])
        .env("LINDERA_DATA_DIR", dir.path())
        .env_remove("LINDERA_DICTIONARIES_DIR");
    let stdout = run_without_stderr_reader(command);
    assert!(stdout.starts_with("NAME"), "got: {stdout}");
}

/// `lindera dictionary download` writes its notice to stderr and the path of the
/// dictionary to stdout. The dictionary is in place and built by this
/// version, so nothing is downloaded.
#[test]
fn download_writes_the_path_without_a_stderr_reader() {
    let dir = tempfile::tempdir().unwrap();
    let (dict, _) = build_four_by_four_dictionary(dir.path());
    let dictionaries = dir.path().join("dictionaries");
    std::fs::create_dir(&dictionaries).unwrap();
    let ipadic = dictionaries.join("ipadic");
    std::fs::rename(&dict, &ipadic).unwrap();

    let mut command = lindera_process();
    command
        .args(["dictionary", "download", "ipadic"])
        .env("LINDERA_DICTIONARIES_DIR", &dictionaries)
        .env_remove("LINDERA_DATA_DIR");
    let stdout = run_without_stderr_reader(command);
    assert_eq!(stdout, format!("{}\n", ipadic.display()));
}

#[cfg(feature = "embed-ipadic")]
mod with_ipadic {
    use super::*;

    /// `--system-dict` takes a dictionary URI as `lindera tokenize --dict`
    /// does; against IPADIC's 1316 x 1316 matrix, context ID 60000 fails
    /// the build (#1182).
    #[test]
    fn build_user_with_embedded_system_dict_rejects_context_ids_outside_the_matrix() {
        let dir = tempfile::tempdir().unwrap();
        let user_csv = dir.path().join("userdic.csv");
        std::fs::write(
            &user_csv,
            "東京スカイツリー,60000,1,-1000,名詞,固有名詞,一般,*,*,*,東京スカイツリー,トウキョウスカイツリー,トウキョウスカイツリー\n",
        )
        .unwrap();
        let metadata =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../lindera-ipadic/metadata.json");

        let output = build_user_dictionary(
            &user_csv,
            &dir.path().join("user"),
            &metadata,
            &["--system-dict", "embedded://ipadic"],
        );
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(!output.status.success(), "got: {stderr}");
        assert!(
            stderr.contains(
                "user dictionary line 1 (surface: '東京スカイツリー'): left context id 60000 is \
                 out of range for the connection matrix (matrix.def size 1316 1316; left context \
                 ids must be below 1316)"
            ),
            "got: {stderr}"
        );
    }

    #[test]
    fn tokenize_mecab_output() {
        let output = lindera()
            .args(["tokenize", "--dict", "embedded://ipadic"])
            .write_stdin("関西国際空港限定トートバッグ\n")
            .output()
            .unwrap();
        assert!(output.status.success());
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(stdout.contains("関西国際空港\t"), "got: {stdout}");
        assert!(stdout.contains("EOS"), "got: {stdout}");
    }

    /// Writes a configuration file named `name` in `dir` whose only token
    /// filter is `kind`, and returns its path.
    fn write_config_with_token_filter(dir: &Path, name: &str, kind: &str) -> PathBuf {
        let path = dir.join(name);
        std::fs::write(
            &path,
            format!("token_filters:\n  - kind: \"{kind}\"\n    args: {{}}\n"),
        )
        .unwrap();
        path
    }

    /// Returns the wakati output and the stderr of `lindera tokenize` for
    /// `Lindera`, with the configuration variables set as in `vars` and
    /// unset otherwise.
    fn tokenize_with_config_variables(vars: &[(&str, &Path)]) -> (String, String) {
        let mut command = lindera();
        command
            .env_remove("LINDERA_CONFIG_FILE")
            .env_remove("LINDERA_CONFIG_PATH")
            .env_remove("RUST_LOG");
        for (name, value) in vars {
            command.env(name, value);
        }
        let output = command
            .args([
                "tokenize",
                "--dict",
                "embedded://ipadic",
                "--output",
                "wakati",
            ])
            .write_stdin("Lindera\n")
            .output()
            .unwrap();
        let stdout = String::from_utf8(output.stdout).unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(output.status.success(), "got: {stderr}");
        (stdout.trim().to_string(), stderr)
    }

    /// `LINDERA_CONFIG_FILE` names the configuration file, without a
    /// warning (#1304).
    #[test]
    fn tokenize_reads_the_config_file_variable() {
        let dir = tempfile::tempdir().unwrap();
        let lower = write_config_with_token_filter(dir.path(), "lower.yml", "lowercase");

        let (stdout, _) = tokenize_with_config_variables(&[]);
        assert_eq!(stdout, "Lindera");

        let (stdout, stderr) = tokenize_with_config_variables(&[("LINDERA_CONFIG_FILE", &lower)]);
        assert_eq!(stdout, "lindera");
        assert!(!stderr.contains("LINDERA_CONFIG"), "got: {stderr}");
    }

    /// The deprecated `LINDERA_CONFIG_PATH` alone still names the
    /// configuration file, with a deprecation warning on stderr (#1304).
    #[test]
    fn tokenize_reads_the_deprecated_config_path_variable_with_a_warning() {
        let dir = tempfile::tempdir().unwrap();
        let lower = write_config_with_token_filter(dir.path(), "lower.yml", "lowercase");

        let (stdout, stderr) = tokenize_with_config_variables(&[("LINDERA_CONFIG_PATH", &lower)]);
        assert_eq!(stdout, "lindera");
        assert!(
            stderr.contains(
                "Warning: LINDERA_CONFIG_PATH is deprecated and will be removed in v8.0.0; set \
                 LINDERA_CONFIG_FILE instead"
            ),
            "got: {stderr}"
        );
    }

    /// A mistake in the configuration file and one in a flag are on stderr,
    /// and the output is that of a command without them (#1728).
    #[test]
    fn tokenize_warns_about_mistakes_in_the_configuration() {
        let dir = tempfile::tempdir().unwrap();
        let config = dir.path().join("mistake.yml");
        std::fs::write(&config, "segmenter:\n  keep_whitespace: \"true\"\n").unwrap();
        let output = lindera()
            .env("LINDERA_CONFIG_FILE", &config)
            .env_remove("LINDERA_CONFIG_PATH")
            .args(["tokenize", "--dict", "embedded://ipadic"])
            .args(["--token-filter", r#"length:{"minimum": 2}"#])
            .args(["--output", "wakati"])
            .write_stdin("a 猫\n")
            .output()
            .unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(output.status.success(), "got: {stderr}");
        assert_eq!(String::from_utf8(output.stdout).unwrap(), "a 猫\n");
        assert_eq!(
            stderr.lines().collect::<Vec<_>>(),
            [
                "Warning: `keep_whitespace` of `segmenter` must be a boolean, got \"true\"; it is \
                 ignored, and will be an error in v8.0.0",
                "Warning: unknown argument `minimum` of the token filter `length`, which takes \
                 `min` and `max`; it is ignored, and will be an error in v8.0.0",
            ]
        );
    }

    /// With both variables set, the file of `LINDERA_CONFIG_FILE` is read,
    /// and stderr says that `LINDERA_CONFIG_PATH` is ignored (#1304).
    #[test]
    fn tokenize_prefers_the_config_file_variable_over_the_deprecated_one() {
        let dir = tempfile::tempdir().unwrap();
        let lower = write_config_with_token_filter(dir.path(), "lower.yml", "lowercase");
        let upper = write_config_with_token_filter(dir.path(), "upper.yml", "uppercase");

        let (stdout, stderr) = tokenize_with_config_variables(&[
            ("LINDERA_CONFIG_FILE", &upper),
            ("LINDERA_CONFIG_PATH", &lower),
        ]);
        assert_eq!(stdout, "LINDERA");
        assert!(
            stderr.contains(
                "Warning: LINDERA_CONFIG_PATH is ignored because LINDERA_CONFIG_FILE is set"
            ),
            "got: {stderr}"
        );
    }

    #[test]
    fn tokenize_wakati_output() {
        let output = lindera()
            .args([
                "tokenize",
                "--dict",
                "embedded://ipadic",
                "--output",
                "wakati",
            ])
            .write_stdin("関西国際空港限定トートバッグ\n")
            .output()
            .unwrap();
        assert!(output.status.success());
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert_eq!(stdout.trim(), "関西国際空港 限定 トートバッグ");
    }

    #[test]
    fn tokenize_json_output() {
        let output = lindera()
            .args([
                "tokenize",
                "--dict",
                "embedded://ipadic",
                "--output",
                "json",
            ])
            .write_stdin("関西国際空港限定トートバッグ\n")
            .output()
            .unwrap();
        assert!(output.status.success());
        let stdout = String::from_utf8(output.stdout).unwrap();
        let parsed: serde_json::Value =
            serde_json::from_str(&stdout).expect("output should be valid JSON");
        let tokens = parsed.as_array().expect("output should be a JSON array");
        assert_eq!(tokens[0]["surface"], "関西国際空港");
    }

    #[test]
    fn tokenize_decompose_mode() {
        let output = lindera()
            .args([
                "tokenize",
                "--dict",
                "embedded://ipadic",
                "--output",
                "wakati",
                "--mode",
                "decompose",
            ])
            .write_stdin("関西国際空港限定トートバッグ\n")
            .output()
            .unwrap();
        assert!(output.status.success());
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert_eq!(stdout.trim(), "関西 国際 空港 限定 トートバッグ");
    }

    /// #1353: `・` breaks an unknown word by default;
    /// `--disable-break-characters` splits as MeCab does, and
    /// `--break-characters` sets the characters. The two flags exclude
    /// each other.
    #[test]
    fn tokenize_break_characters() {
        let wakati = |flags: &[&str], input: &str| {
            let output = lindera()
                .args([
                    "tokenize",
                    "--dict",
                    "embedded://ipadic",
                    "--output",
                    "wakati",
                ])
                .args(flags)
                .write_stdin(format!("{input}\n"))
                .output()
                .unwrap();
            assert!(output.status.success(), "{flags:?}");
            String::from_utf8(output.stdout).unwrap().trim().to_string()
        };
        assert_eq!(wakati(&[], "レノン・ジョン"), "レノン ・ ジョン");
        assert_eq!(
            wakati(&["--disable-break-characters"], "レノン・ジョン"),
            "レノン・ジョン"
        );
        // The value replaces the default: with `ー` alone, `・` no longer
        // breaks.
        assert_eq!(
            wakati(&["--break-characters", "ー"], "レノン・ジョン"),
            "レノン・ジョン"
        );

        let both = lindera()
            .args([
                "tokenize",
                "--dict",
                "embedded://ipadic",
                "--break-characters",
                "・",
                "--disable-break-characters",
            ])
            .write_stdin("レノン・ジョン\n")
            .output()
            .unwrap();
        assert!(!both.status.success());
        let stderr = String::from_utf8(both.stderr).unwrap();
        assert!(stderr.contains("cannot be used with"), "{stderr}");
    }

    #[test]
    fn tokenize_mecab_output_exact_format() {
        // Locks the exact MeCab output shape produced through the buffered
        // writer: one `surface\tdetails` line per token, a terminating `EOS`
        // line, and a trailing newline.
        let output = lindera()
            .args(["tokenize", "--dict", "embedded://ipadic"])
            .write_stdin("関西国際空港限定トートバッグ\n")
            .output()
            .unwrap();
        assert!(output.status.success());
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(stdout.ends_with("EOS\n"), "got: {stdout}");
        let lines: Vec<&str> = stdout.lines().collect();
        assert_eq!(lines.len(), 4, "3 tokens + EOS, got: {stdout}");
        assert!(lines[0].starts_with("関西国際空港\t"), "got: {stdout}");
        for line in &lines[..3] {
            let (_, details) = line
                .split_once('\t')
                .expect("token line must contain a tab");
            assert!(
                details.contains(','),
                "details must be comma-joined, got: {line}"
            );
        }
        assert_eq!(lines[3], "EOS");
    }

    #[test]
    fn tokenize_multiline_input_keeps_per_line_order() {
        // Output for multiple input lines must arrive complete and in order
        // through the buffered writer, with one EOS per input line.
        let output = lindera()
            .args(["tokenize", "--dict", "embedded://ipadic"])
            .write_stdin("すもももももももものうち\n関西国際空港\n")
            .output()
            .unwrap();
        assert!(output.status.success());
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert_eq!(stdout.matches("EOS\n").count(), 2, "got: {stdout}");
        let first_segment = stdout.split("EOS\n").next().unwrap();
        assert!(first_segment.contains("すもも\t"), "got: {stdout}");
        assert!(!first_segment.contains("関西国際空港"), "got: {stdout}");
    }

    #[test]
    fn tokenize_nbest_headers() {
        let output = lindera()
            .args(["tokenize", "--dict", "embedded://ipadic", "--nbest", "2"])
            .write_stdin("関西国際空港\n")
            .output()
            .unwrap();
        assert!(output.status.success());
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(stdout.starts_with("NBEST 1 (cost="), "got: {stdout}");
        assert!(stdout.contains("\nNBEST 2 (cost="), "got: {stdout}");
        assert!(stdout.ends_with("EOS\n"), "got: {stdout}");
    }

    #[test]
    fn tokenize_with_mmap_flag_parses_and_output_is_unchanged() {
        // --mmap has no effect on an embedded:// dictionary, but the flag
        // must still parse and produce identical output.
        let output = lindera()
            .args([
                "tokenize",
                "--dict",
                "embedded://ipadic",
                "--output",
                "wakati",
                "--mmap",
            ])
            .write_stdin("関西国際空港限定トートバッグ\n")
            .output()
            .unwrap();
        assert!(output.status.success());
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert_eq!(stdout.trim(), "関西国際空港 限定 トートバッグ");
    }

    /// Runs `lindera tokenize -o json` with IPADIC and `args` on `input`,
    /// and returns `(surface, byte_start, byte_end)` of the tokens of every
    /// output array: one per input line, or one per result with N-best
    /// (whose `NBEST k (cost=…)` header lines are skipped).
    fn spans(input: &str, args: &[&str]) -> Vec<Vec<(String, u64, u64)>> {
        let output = lindera()
            .args([
                "tokenize",
                "--dict",
                "embedded://ipadic",
                "--output",
                "json",
            ])
            .args(args)
            .write_stdin(input.to_string())
            .output()
            .unwrap();
        assert!(output.status.success());
        let stdout = String::from_utf8(output.stdout).unwrap();
        let json = stdout
            .lines()
            .filter(|line| !line.starts_with("NBEST "))
            .collect::<Vec<_>>()
            .join("\n");
        serde_json::Deserializer::from_str(&json)
            .into_iter::<Vec<serde_json::Value>>()
            .map(|tokens| {
                tokens
                    .unwrap()
                    .iter()
                    .map(|token| {
                        (
                            token["surface"].as_str().unwrap().to_string(),
                            token["byte_start"].as_u64().unwrap(),
                            token["byte_end"].as_u64().unwrap(),
                        )
                    })
                    .collect()
            })
            .collect()
    }

    fn span(surface: &str, start: u64, end: u64) -> (String, u64, u64) {
        (surface.to_string(), start, end)
    }

    /// `--output json` writes the dictionary's fields as the text the
    /// dictionary has, even where it looks like a number (#1365): a detailed
    /// user dictionary entry in IPADIC's columns whose details were written
    /// as `7`, `null`, `1000.0`, `-1`, `0.5`, a number beyond 2^53 and `null`
    /// until then. `byte_start`, `byte_end` and `word_id` stay numbers.
    #[test]
    fn tokenize_json_writes_the_dictionary_fields_as_strings() {
        let dir = tempfile::tempdir().unwrap();
        let csv = dir.path().join("numeric_looking_userdic.csv");
        std::fs::write(
            &csv,
            "数字語,1288,1288,-1000,名詞,007,NaN,1e3,-1,0.5,9726013605028523,inf,スウジゴ\n",
        )
        .unwrap();
        let output = lindera()
            .args([
                "tokenize",
                "--dict",
                "embedded://ipadic",
                "--user-dict",
                csv.to_str().unwrap(),
                "--output",
                "json",
            ])
            .write_stdin("数字語\n")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let tokens: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(tokens.len(), 1);
        let token = &tokens[0];
        assert_eq!(token["surface"], "数字語");
        assert_eq!(token["byte_start"], 0);
        assert_eq!(token["byte_end"], 9);
        assert!(token["word_id"].is_u64());
        for (field, text) in [
            ("part_of_speech", "名詞"),
            ("part_of_speech_subcategory_1", "007"),
            ("part_of_speech_subcategory_2", "NaN"),
            ("part_of_speech_subcategory_3", "1e3"),
            ("conjugation_type", "-1"),
            ("conjugation_form", "0.5"),
            ("base_form", "9726013605028523"),
            ("reading", "inf"),
            ("pronunciation", "スウジゴ"),
        ] {
            assert_eq!(token[field], serde_json::json!(text), "{field}");
        }
    }

    #[test]
    fn tokenize_offsets_index_the_input_line() {
        // Only the line terminator is removed (#1115): the spaces and tabs
        // at the ends of the line are skipped by the segmenter, and the
        // offsets still index the input line.
        assert_eq!(spans("  東京 \n", &[]), vec![vec![span("東京", 2, 8)]]);
        assert_eq!(spans("\t東京\t\n", &[]), vec![vec![span("東京", 1, 7)]]);
    }

    #[test]
    fn tokenize_offsets_index_each_input_line() {
        assert_eq!(
            spans(" 東京\n 大阪 \n", &[]),
            vec![vec![span("東京", 1, 7)], vec![span("大阪", 1, 7)]]
        );
    }

    /// On several threads, the offsets also index each input line (#1402).
    #[test]
    fn tokenize_offsets_on_several_threads_index_each_input_line() {
        assert_eq!(
            spans(" 東京\n 大阪 \n", &["--max-threads", "4"]),
            vec![vec![span("東京", 1, 7)], vec![span("大阪", 1, 7)]]
        );
    }

    /// Runs `lindera tokenize` with IPADIC and `args` on `input` and the
    /// given number of threads.
    fn tokenize_on_threads(args: &[&str], input: &[u8], threads: &str) -> std::process::Output {
        lindera()
            .args([
                "tokenize",
                "--dict",
                "embedded://ipadic",
                "--max-threads",
                threads,
            ])
            .args(args)
            .write_stdin(input.to_vec())
            .output()
            .unwrap()
    }

    /// Asserts that `lindera tokenize` with IPADIC and `args` succeeds on
    /// `input` with the same stdout on 4 threads as on one (#1402).
    fn assert_same_output_on_several_threads(args: &[&str], input: &[u8]) {
        let one = tokenize_on_threads(args, input, "1");
        let four = tokenize_on_threads(args, input, "4");
        assert!(
            one.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&one.stderr)
        );
        assert!(
            four.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&four.stderr)
        );
        assert!(
            input.is_empty() || !one.stdout.is_empty(),
            "{args:?}: no output"
        );
        assert!(
            one.stdout == four.stdout,
            "{args:?}: the output on 4 threads differs from the output on one"
        );
    }

    /// The first `lines` lines of `resources/bocchan.txt`, then a CRLF
    /// line, an empty line, and a last line without a terminator.
    fn bocchan_and_line_ends(lines: usize) -> Vec<u8> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../resources/bocchan.txt");
        let text = std::fs::read_to_string(path).unwrap();
        let mut input: String = text
            .lines()
            .take(lines)
            .map(|line| format!("{line}\n"))
            .collect();
        input.push_str("東京\r\n\nすもももももももものうち");
        input.into_bytes()
    }

    /// The output on several threads is the output on one, byte for byte:
    /// in every format, with N-best, in decompose mode, with filters, and
    /// for an empty input and a single line (#1402).
    #[test]
    fn tokenize_on_several_threads_writes_the_same_output() {
        let all = bocchan_and_line_ends(usize::MAX);
        for args in [&[][..], &["--output", "wakati"], &["--output", "json"]] {
            assert_same_output_on_several_threads(args, &all);
        }
        let some = bocchan_and_line_ends(120);
        for args in [
            &["--mode", "decompose"][..],
            &["--nbest", "3", "--nbest-unique"],
            &["--output", "json", "--nbest", "2"],
            &[
                "--char-filter",
                r#"japanese_iteration_mark:{"normalize_kanji":true,"normalize_kana":true}"#,
                "--token-filter",
                r#"japanese_compound_word:{"tags":["名詞,数"],"new_tag":"名詞,数"}"#,
            ],
        ] {
            assert_same_output_on_several_threads(args, &some);
        }
        assert_same_output_on_several_threads(&[], b"");
        assert_same_output_on_several_threads(&[], "すもももももももものうち\n".as_bytes());
    }

    /// A line that is not UTF-8 ends the command after the output of the
    /// lines before it, with the same stdout, exit code and error on
    /// several threads as on one (#1402).
    #[test]
    fn tokenize_on_several_threads_stops_at_a_line_that_is_not_utf8() {
        let mut input = bocchan_and_line_ends(120);
        input.extend_from_slice(b"\n\xff\n");
        input.extend_from_slice("東京\n".as_bytes());
        let one = tokenize_on_threads(&[], &input, "1");
        let four = tokenize_on_threads(&[], &input, "4");
        assert_eq!(one.status.code(), Some(1));
        assert_eq!(four.status.code(), Some(1));
        let stderr = String::from_utf8(four.stderr.clone()).unwrap();
        assert!(stderr.starts_with("Error:"), "got: {stderr}");
        assert_eq!(one.stderr, four.stderr);
        // The 120 lines of bocchan.txt and the 3 lines after them, up to the
        // line that is not UTF-8.
        let stdout = String::from_utf8(one.stdout.clone()).unwrap();
        assert_eq!(stdout.matches("EOS\n").count(), 123);
        assert!(stdout.ends_with("EOS\n"));
        assert!(
            one.stdout == four.stdout,
            "the output before the error differs on 4 threads"
        );
    }

    #[test]
    fn tokenize_keeps_ideographic_space_at_line_ends() {
        // U+3000 is the IPADIC entry `記号,空白`, not a `SPACE` character:
        // it is a token at the ends of a line as elsewhere in the line.
        let input = "\u{3000}東京\u{3000}\n";
        assert_eq!(
            spans(input, &[]),
            vec![vec![
                span("\u{3000}", 0, 3),
                span("東京", 3, 9),
                span("\u{3000}", 9, 12),
            ]]
        );

        let output = lindera()
            .args(["tokenize", "--dict", "embedded://ipadic"])
            .write_stdin(input)
            .output()
            .unwrap();
        assert!(output.status.success());
        let stdout = String::from_utf8(output.stdout).unwrap();
        let lines: Vec<&str> = stdout.lines().collect();
        assert_eq!(lines.len(), 4, "3 tokens + EOS, got: {stdout}");
        assert!(
            lines[0].starts_with("\u{3000}\t記号,空白,"),
            "got: {stdout}"
        );
        assert!(lines[1].starts_with("東京\t"), "got: {stdout}");
        assert!(
            lines[2].starts_with("\u{3000}\t記号,空白,"),
            "got: {stdout}"
        );
        assert_eq!(lines[3], "EOS");

        let output = lindera()
            .args([
                "tokenize",
                "--dict",
                "embedded://ipadic",
                "--output",
                "wakati",
            ])
            .write_stdin(input)
            .output()
            .unwrap();
        assert!(output.status.success());
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert_eq!(stdout, "\u{3000} 東京 \u{3000}\n");
    }

    #[test]
    fn tokenize_removes_crlf() {
        assert_eq!(spans("東京\r\n", &[]), vec![vec![span("東京", 0, 6)]]);

        let output = lindera()
            .args(["tokenize", "--dict", "embedded://ipadic"])
            .write_stdin("東京\r\n大阪\r\n")
            .output()
            .unwrap();
        assert!(output.status.success());
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(!stdout.contains('\r'), "got: {stdout:?}");
        assert_eq!(stdout.matches("EOS\n").count(), 2, "got: {stdout}");
    }

    #[test]
    fn tokenize_nbest_offsets_index_the_input_line() {
        let results = spans("  東京 \n", &["--nbest", "2"]);
        assert_eq!(results.len(), 2, "got: {results:?}");
        for tokens in &results {
            assert_eq!(tokens.first().map(|token| token.1), Some(2), "{results:?}");
            assert_eq!(tokens.last().map(|token| token.2), Some(8), "{results:?}");
        }
    }

    #[test]
    fn tokenize_nbest_line_of_spaces_gives_one_result() {
        // The spaces are skipped, so the line has one path without tokens
        // (from BOS to EOS), as in MeCab; trimming the line used to leave
        // an empty line, which has no N-best result.
        let output = lindera()
            .args(["tokenize", "--dict", "embedded://ipadic", "--nbest", "2"])
            .write_stdin("   \n")
            .output()
            .unwrap();
        assert!(output.status.success());
        let stdout = String::from_utf8(output.stdout).unwrap();
        let lines: Vec<&str> = stdout.lines().collect();
        assert_eq!(lines.len(), 2, "got: {stdout}");
        assert!(lines[0].starts_with("NBEST 1 (cost="), "got: {stdout}");
        assert_eq!(lines[1], "EOS");
    }

    #[test]
    fn tokenize_keep_whitespace_outputs_whitespace_at_line_ends() {
        assert_eq!(
            spans("  東京 \n", &["--keep-whitespace"]),
            vec![vec![span("  ", 0, 2), span("東京", 2, 8), span(" ", 8, 9)]]
        );
        assert_eq!(
            spans("  東京\r\n", &["--keep-whitespace"]),
            vec![vec![span("  ", 0, 2), span("東京", 2, 8)]]
        );
    }

    /// Two lines with tokens around an empty line and a line of spaces,
    /// which have no tokens.
    const LINES_WITHOUT_TOKENS: &str = "東京\n\n   \n大阪\n";

    fn tokenize_stdout(input: &str, args: &[&str]) -> String {
        let output = lindera()
            .args(["tokenize", "--dict", "embedded://ipadic"])
            .args(args)
            .write_stdin(input.to_string())
            .output()
            .unwrap();
        assert!(output.status.success());
        String::from_utf8(output.stdout).unwrap()
    }

    #[test]
    fn tokenize_wakati_writes_a_line_for_every_input_line() {
        // A line without tokens is an empty line, as in MeCab (#1147), so
        // the output lines match the input lines.
        assert_eq!(
            tokenize_stdout(LINES_WITHOUT_TOKENS, &["--output", "wakati"]),
            "東京\n\n\n大阪\n"
        );
    }

    #[test]
    fn tokenize_nbest_gives_every_line_a_result() {
        // Every input line, the empty one included, gets at least one
        // result (#1147), and every result has its line: `EOS` (mecab),
        // an array (json) or a line of surfaces, empty without tokens
        // (wakati).
        for format in ["mecab", "json", "wakati"] {
            let stdout =
                tokenize_stdout(LINES_WITHOUT_TOKENS, &["--nbest", "2", "--output", format]);
            let lines: Vec<&str> = stdout.lines().collect();
            let headers: Vec<usize> = (0..lines.len())
                .filter(|&i| lines[i].starts_with("NBEST "))
                .collect();
            let firsts = lines
                .iter()
                .filter(|line| line.starts_with("NBEST 1 "))
                .count();
            assert_eq!(
                firsts, 4,
                "one first result per input line ({format}): {stdout}"
            );
            if format == "wakati" {
                // One line of surfaces after each header.
                assert_eq!(lines.len(), 2 * headers.len(), "{stdout}");
                for &i in &headers {
                    assert!(!lines[i + 1].starts_with("NBEST "), "{stdout}");
                }
            } else {
                // The last line of each result: `EOS`, or the closing
                // bracket of a pretty-printed array (`[]` without tokens).
                let ends = lines
                    .iter()
                    .filter(|line| match format {
                        "mecab" => **line == "EOS",
                        _ => **line == "]" || **line == "[]",
                    })
                    .count();
                assert_eq!(ends, headers.len(), "({format}): {stdout}");
            }
        }

        // The empty line and the line of spaces get one result without
        // tokens each, with the same cost.
        let results = spans(LINES_WITHOUT_TOKENS, &["--nbest", "2"]);
        let empty: Vec<usize> = (0..results.len())
            .filter(|&i| results[i].is_empty())
            .collect();
        assert_eq!(empty.len(), 2, "{results:?}");
        let stdout = tokenize_stdout(LINES_WITHOUT_TOKENS, &["--nbest", "2"]);
        let blank_costs: Vec<&str> = stdout
            .lines()
            .zip(stdout.lines().skip(1))
            .filter(|(_, next)| *next == "EOS")
            .map(|(header, _)| header)
            .filter(|header| header.starts_with("NBEST "))
            .collect();
        assert_eq!(blank_costs.len(), 2, "{stdout}");
        assert_eq!(blank_costs[0], blank_costs[1], "{stdout}");
    }

    // The three examples of "N-Best tokenization" in
    // docs/src/lindera-cli/commands.md and docs/ja/src/lindera-cli/commands.md
    // (#1113), run with the same flags. When one of these outputs changes,
    // update both pages too, with the tab the CLI writes (#1626).

    #[test]
    fn tokenize_nbest_documented_example() {
        // Results 2 and 3 are different segmentations with the same cost.
        assert_eq!(
            tokenize_stdout("すもももももももものうち\n", &["-N", "3"]),
            "NBEST 1 (cost=21245)\n\
             すもも\t名詞,一般,*,*,*,*,すもも,スモモ,スモモ\n\
             も\t助詞,係助詞,*,*,*,*,も,モ,モ\n\
             もも\t名詞,一般,*,*,*,*,もも,モモ,モモ\n\
             も\t助詞,係助詞,*,*,*,*,も,モ,モ\n\
             もも\t名詞,一般,*,*,*,*,もも,モモ,モモ\n\
             の\t助詞,連体化,*,*,*,*,の,ノ,ノ\n\
             うち\t名詞,非自立,副詞可能,*,*,*,うち,ウチ,ウチ\n\
             EOS\n\
             NBEST 2 (cost=24541)\n\
             すもも\t名詞,一般,*,*,*,*,すもも,スモモ,スモモ\n\
             もも\t名詞,一般,*,*,*,*,もも,モモ,モモ\n\
             も\t助詞,係助詞,*,*,*,*,も,モ,モ\n\
             もも\t名詞,一般,*,*,*,*,もも,モモ,モモ\n\
             も\t助詞,係助詞,*,*,*,*,も,モ,モ\n\
             の\t助詞,連体化,*,*,*,*,の,ノ,ノ\n\
             うち\t名詞,非自立,副詞可能,*,*,*,うち,ウチ,ウチ\n\
             EOS\n\
             NBEST 3 (cost=24541)\n\
             すもも\t名詞,一般,*,*,*,*,すもも,スモモ,スモモ\n\
             も\t助詞,係助詞,*,*,*,*,も,モ,モ\n\
             もも\t名詞,一般,*,*,*,*,もも,モモ,モモ\n\
             もも\t名詞,一般,*,*,*,*,もも,モモ,モモ\n\
             も\t助詞,係助詞,*,*,*,*,も,モ,モ\n\
             の\t助詞,連体化,*,*,*,*,の,ノ,ノ\n\
             うち\t名詞,非自立,副詞可能,*,*,*,うち,ウチ,ウチ\n\
             EOS\n"
        );
    }

    #[test]
    fn tokenize_nbest_unique_documented_example() {
        assert_eq!(
            tokenize_stdout(
                "営業部長谷川です\n",
                &["-N", "5", "--nbest-unique", "-o", "wakati"]
            ),
            "NBEST 1 (cost=15760)\n\
             営業 部長 谷川 です\n\
             NBEST 2 (cost=17747)\n\
             営業 部 長谷川 です\n\
             NBEST 3 (cost=18365)\n\
             営業 部 長谷 川 です\n\
             NBEST 4 (cost=21125)\n\
             営業 部 長 谷川 です\n\
             NBEST 5 (cost=22259)\n\
             営業 部長 谷 川 です\n"
        );
    }

    #[test]
    fn tokenize_nbest_cost_threshold_documented_example() {
        // The 4th result of the example above (21125) exceeds 15760 + 5000.
        assert_eq!(
            tokenize_stdout(
                "営業部長谷川です\n",
                &[
                    "-N",
                    "10",
                    "--nbest-unique",
                    "--nbest-cost-threshold",
                    "5000",
                    "-o",
                    "wakati",
                ]
            ),
            "NBEST 1 (cost=15760)\n\
             営業 部長 谷川 です\n\
             NBEST 2 (cost=17747)\n\
             営業 部 長谷川 です\n\
             NBEST 3 (cost=18365)\n\
             営業 部 長谷 川 です\n"
        );
    }
}

// The training pipeline of docs/src/development/training_pipeline.md and of
// the complete workflow example in docs/src/lindera-cli/commands.md (and
// their docs/ja pages), run on the files in resources/training/ with the same
// flags. When the tokenize output changes, update those pages too.
#[cfg(feature = "train")]
mod with_trained_dictionary {
    use super::*;

    /// The documented tokenize output for "これは外国人参政権です。".
    /// `これ` and `は` are the seed words of the corpus, not one unknown
    /// word (#1168). The default L2 regularization keeps bigram weights
    /// (#1261); v6's default, L1 with lambda 0.01, left none and gives the
    /// same output.
    const DOCUMENTED_OUTPUT: &str = "これ\t名詞,代名詞,一般,*,*,*,これ,コレ,コレ\n\
                                     は\t助詞,係助詞,*,*,*,*,は,ハ,ワ\n\
                                     外国\t名詞,一般,*,*,*,*,外国,ガイコク,ガイコク\n\
                                     人\t名詞,接尾,一般,*,*,*,人,ジン,ジン\n\
                                     参政\t名詞,サ変接続,*,*,*,*,参政,サンセイ,サンセイ\n\
                                     権\t名詞,接尾,一般,*,*,*,権,ケン,ケン\n\
                                     です\t助動詞,*,*,*,特殊・デス,基本形,です,デス,デス\n\
                                     。\t記号,句点,*,*,*,*,。,。,。\n\
                                     EOS\n";

    /// Runs `command`, asserts that it succeeds and returns its stdout.
    fn stdout_of(command: &mut Command) -> String {
        let output = command.output().unwrap();
        assert!(
            output.status.success(),
            "{command:?} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap()
    }

    /// The directory of the training files, `resources/training/`.
    fn training_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../resources/training")
    }

    /// The documented `lindera dictionary train` command: the files in
    /// `resources/training/` with `corpus` as the corpus, writing the model
    /// to `model`.
    fn train_command(corpus: &Path, model: &Path) -> Command {
        let mut command = train_inputs_command(corpus, model);
        command.args(["--max-iterations", "100"]);
        command
    }

    /// `lindera dictionary train` with the files in `resources/training/` and `corpus`
    /// as the corpus, writing the model to `model`, without any other flag.
    fn train_inputs_command(corpus: &Path, model: &Path) -> Command {
        let mut command = lindera();
        command.args(train_inputs_args(corpus, model));
        command
    }

    /// The arguments of [`train_inputs_command`].
    fn train_inputs_args(corpus: &Path, model: &Path) -> Vec<String> {
        let training = training_dir();
        let input = |name: &str| training.join(name).to_str().unwrap().to_string();
        vec![
            "dictionary".to_string(),
            "train".to_string(),
            "--seed".to_string(),
            input("seed.csv"),
            "--corpus".to_string(),
            corpus.to_str().unwrap().to_string(),
            "--unk-def".to_string(),
            input("unk.def"),
            "--char-def".to_string(),
            input("char.def"),
            "--feature-def".to_string(),
            input("feature.def"),
            "--rewrite-def".to_string(),
            input("rewrite.def"),
            "--output".to_string(),
            model.to_str().unwrap().to_string(),
        ]
    }

    /// #1353: `lindera dictionary train` takes `--break-characters` and
    /// `--disable-break-characters`, which exclude each other, as for
    /// `lindera tokenize`; the conflict stops it before it reads a file.
    #[test]
    fn train_break_character_flags_exclude_each_other() {
        let dir = tempfile::tempdir().unwrap();
        let output = train_inputs_command(&dir.path().join("corpus.txt"), &dir.path().join("m"))
            .args(["--break-characters", "・", "--disable-break-characters"])
            .output()
            .unwrap();
        assert!(!output.status.success());
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(stderr.contains("cannot be used with"), "{stderr}");
        assert!(!dir.path().join("m").exists());
    }

    /// `lindera dictionary train` writes a line to stdout before the training and one
    /// after it. Without a reader, it trains and writes the model all the
    /// same, as the training's own lines are dropped (#1312, #1316).
    #[test]
    fn train_writes_the_model_without_a_stdout_reader() {
        let dir = tempfile::tempdir().unwrap();
        let model = dir.path().join("model.dat");
        let mut command = lindera_process();
        command
            .args(train_inputs_args(
                &training_dir().join("corpus.txt"),
                &model,
            ))
            .args(["--max-iterations", "5", "--max-threads", "1"]);
        run_without_stdout_reader(command, Input::Null);
        let size = std::fs::metadata(&model).map(|m| m.len()).unwrap_or(0);
        assert!(size > 0, "no model was written to {}", model.display());
    }

    /// `lindera dictionary export` writes the list of the files it wrote to stdout.
    /// Without a reader, it writes the files all the same.
    #[test]
    fn export_writes_its_files_without_a_stdout_reader() {
        let dir = tempfile::tempdir().unwrap();
        let model = dir.path().join("model.dat");
        stdout_of(
            train_inputs_command(&training_dir().join("corpus.txt"), &model)
                .args(["--max-iterations", "3"]),
        );

        let output = dir.path().join("dictionary");
        let mut command = lindera_process();
        command
            .args(["dictionary", "export"])
            .args(["--model", model.to_str().unwrap()])
            .args([
                "--metadata",
                training_dir().join("metadata.json").to_str().unwrap(),
            ])
            .args(["--output", output.to_str().unwrap()]);
        run_without_stdout_reader(command, Input::Null);
        for file in [
            "lex.csv",
            "matrix.def",
            "unk.def",
            "char.def",
            "metadata.json",
        ] {
            assert!(output.join(file).is_file(), "{file} was not written");
        }
    }

    /// The CLI accepts zero L1 penalties without passing them to OWL-QN.
    #[test]
    fn train_with_zero_l1_coefficient() {
        let dir = tempfile::tempdir().unwrap();
        let corpus = training_dir().join("corpus.txt");
        let cases: [&[&str]; 3] = [
            &["--regularization", "l1", "--lambda", "0"],
            &["--regularization", "elasticnet", "--lambda", "0"],
            &[
                "--regularization",
                "elasticnet",
                "--lambda",
                "1",
                "--elastic-net-l1-ratio",
                "0",
            ],
        ];
        for (i, args) in cases.iter().enumerate() {
            let model = dir.path().join(format!("zero-l1-{i}.dat"));
            train_inputs_command(&corpus, &model)
                .args(["--max-iterations", "5", "--max-threads", "1"])
                .args(*args)
                .assert()
                .success();
            assert!(std::fs::metadata(model).unwrap().len() > 0);
        }
    }

    /// `lindera dictionary train` regularizes with L2 and lambda 1.0 by default, and
    /// `--regularization` chooses the type with the same coefficient
    /// (#1261). The parameters are printed before the optimizer starts, so
    /// one iteration is enough.
    #[test]
    fn train_regularizes_with_l2_and_lambda_1_by_default() {
        let dir = tempfile::tempdir().unwrap();
        let corpus = training_dir().join("corpus.txt");
        let model = dir.path().join("model.dat");
        let cases: [(&[&str], &str); 3] = [
            (&[], "Training parameters: regularization=1 (L2),"),
            (
                &["--regularization", "l1"],
                "Training parameters: regularization=1 (L1),",
            ),
            (
                &["--regularization", "elasticnet"],
                "Training parameters: regularization=1 (ElasticNet, l1_ratio=0.5),",
            ),
        ];
        for (args, expected) in cases {
            let stdout = stdout_of(
                train_inputs_command(&corpus, &model)
                    .args(["--max-iterations", "1"])
                    .args(args),
            );
            assert!(stdout.contains(expected), "{args:?}: {stdout}");
        }
    }

    /// `--regularization` takes the names of `RegularizationType`, which the
    /// bindings share, in any case; another name fails before any file is
    /// read, and so does a NaN `--lambda` once training starts (#1262).
    #[test]
    fn train_rejects_an_unknown_regularization_and_a_nan_lambda() {
        let dir = tempfile::tempdir().unwrap();
        let corpus = training_dir().join("corpus.txt");
        let model = dir.path().join("model.dat");
        let stdout = stdout_of(
            train_inputs_command(&corpus, &model)
                .args(["--max-iterations", "1"])
                .args(["--regularization", "Elastic-Net"]),
        );
        assert!(
            stdout.contains("Training parameters: regularization=1 (ElasticNet, l1_ratio=0.5),"),
            "{stdout}"
        );

        let missing = dir.path().join("missing.txt");
        for (args, expected, corpus) in [
            (
                ["--regularization", "l3"],
                "regularization must be 'l1', 'l2' or 'elasticnet', got 'l3'",
                &missing,
            ),
            (
                ["--lambda", "NaN"],
                "lambda must be finite and >= 0",
                &corpus,
            ),
        ] {
            // Without the check, training with a NaN lambda never ends, even
            // with one iteration; the timeout kills it, so that the message
            // check fails instead of the test hanging.
            let output = train_inputs_command(corpus, &model)
                .args(["--max-iterations", "1"])
                .args(args)
                .timeout(Duration::from_secs(120))
                .output()
                .unwrap_or_else(|err| panic!("{args:?}: {err}"));
            let stderr = String::from_utf8(output.stderr).unwrap();
            assert!(!output.status.success(), "{args:?}: {stderr}");
            assert!(stderr.contains(expected), "{args:?}: {stderr}");
        }
    }

    /// `--max-iterations` and `--max-threads` take 1 or more: clap rejects
    /// 0 while it parses the arguments, so a missing corpus is never read,
    /// where the trainer rejected 0 only after building every lattice
    /// (#1275).
    #[test]
    fn train_rejects_zero_iterations_and_zero_threads() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("missing.txt");
        let model = dir.path().join("model.dat");
        for flag in ["--max-iterations", "--max-threads"] {
            let output = train_inputs_command(&missing, &model)
                .args([flag, "0"])
                .output()
                .unwrap();
            let stderr = String::from_utf8(output.stderr).unwrap();
            assert!(!output.status.success(), "{flag}: {stderr}");
            // clap's message, such as "invalid value '0' for
            // '--max-iterations <ITER>': 0 is not in 1..18446744073709551615".
            assert!(
                stderr.contains(&format!("invalid value '0' for '{flag} ")),
                "{flag}: {stderr}"
            );
            assert!(stderr.contains("0 is not in 1.."), "{flag}: {stderr}");
        }
    }

    /// `lindera dictionary export --metadata` records the regularization type next to
    /// the coefficient in `model_info`, and the Elastic Net ratio only for
    /// Elastic Net (#1272).
    #[test]
    fn export_records_the_regularization_type_in_model_info() {
        let dir = tempfile::tempdir().unwrap();
        let corpus = training_dir().join("corpus.txt");
        let metadata = training_dir().join("metadata.json");
        let cases: [(&str, &[&str], &str, Option<f64>); 3] = [
            ("default", &[], "l2", None),
            ("l1", &["--regularization", "l1"], "l1", None),
            (
                "elasticnet",
                &[
                    "--regularization",
                    "elasticnet",
                    "--elastic-net-l1-ratio",
                    "0.3",
                ],
                "elasticnet",
                Some(0.3),
            ),
        ];
        for (label, args, expected, ratio) in cases {
            let model = dir.path().join(format!("{label}.dat"));
            let output = dir.path().join(label);
            stdout_of(
                train_inputs_command(&corpus, &model)
                    .args(["--max-iterations", "3"])
                    .args(args),
            );
            stdout_of(
                lindera()
                    .args(["dictionary", "export"])
                    .args(["--model", model.to_str().unwrap()])
                    .args(["--metadata", metadata.to_str().unwrap()])
                    .args(["--output", output.to_str().unwrap()]),
            );
            let exported: serde_json::Value =
                serde_json::from_slice(&std::fs::read(output.join("metadata.json")).unwrap())
                    .unwrap();
            let info = &exported["model_info"];
            assert_eq!(info["regularization_type"], expected, "{label}: {info}");
            assert_eq!(info["regularization"], 1.0, "{label}: {info}");
            assert_eq!(
                info.get("elastic_net_l1_ratio")
                    .and_then(serde_json::Value::as_f64),
                ratio,
                "{label}: {info}"
            );
            assert_eq!(info["version"], "3.0.0", "{label}: {info}");
        }
    }

    /// Trains, exports and builds a dictionary from `resources/training/` in
    /// `dir`, and returns the built dictionary directory.
    fn build_trained_dictionary(dir: &Path) -> PathBuf {
        let training = training_dir();
        let input = |name: &str| training.join(name).to_str().unwrap().to_string();
        let model = dir.join("model.dat");
        let source = dir.join("dictionary");
        let dict = dir.join("compiled_dictionary");

        stdout_of(&mut train_command(&training.join("corpus.txt"), &model));
        stdout_of(
            lindera()
                .args(["dictionary", "export"])
                .args(["--model", model.to_str().unwrap()])
                .args(["--metadata", &input("metadata.json")])
                .args(["--output", source.to_str().unwrap()]),
        );
        stdout_of(
            lindera()
                .args(["dictionary", "build"])
                .args(["--src", source.to_str().unwrap()])
                .args(["--dest", dict.to_str().unwrap()])
                .args(["--metadata", source.join("metadata.json").to_str().unwrap()]),
        );
        dict
    }

    /// A dictionary trained from `resources/training/` tokenizes with the
    /// default settings, which skip whitespace by the `SPACE` category of its
    /// `char.def`, and outputs a kept space as the `SPACE` unknown word
    /// (#1166).
    #[test]
    fn tokenize_with_dictionary_trained_from_resources() {
        let dir = tempfile::tempdir().unwrap();
        let dict = build_trained_dictionary(dir.path());
        let tokenize = |input: &str, args: &[&str]| {
            stdout_of(
                lindera()
                    .args(["tokenize", "--dict", dict.to_str().unwrap()])
                    .args(args)
                    .write_stdin(input.to_string()),
            )
        };

        assert_eq!(
            tokenize("これは外国人参政権です。\n", &[]),
            DOCUMENTED_OUTPUT
        );
        assert_eq!(
            tokenize("これは 外国人参政権です。\n", &[]),
            DOCUMENTED_OUTPUT
        );
        assert_eq!(
            tokenize("これは 外国人参政権です。\n", &["--keep-whitespace"]),
            DOCUMENTED_OUTPUT.replacen("\n外国", "\n \t記号,空白,*,*,*,*,*,*,*\n外国", 1)
        );
    }

    /// Writes `resources/training/corpus.txt` with every feature cut to its
    /// first six columns, without the base form and the readings, into
    /// `dir`. No seed row has the whole feature string of one of its gold
    /// tokens, though each gold token has the surface of one.
    ///
    /// # Arguments
    ///
    /// * `dir` - The directory to write `corpus.txt` into.
    ///
    /// # Returns
    ///
    /// The path of the corpus.
    fn cut_corpus(dir: &Path) -> PathBuf {
        let cut: String = std::fs::read_to_string(training_dir().join("corpus.txt"))
            .unwrap()
            .lines()
            .map(|line| match line.split_once('\t') {
                Some((surface, feature)) => {
                    let columns: Vec<&str> = feature.split(',').take(6).collect();
                    format!("{surface}\t{}\n", columns.join(","))
                }
                None => format!("{line}\n"),
            })
            .collect();
        let path = dir.join("corpus.txt");
        std::fs::write(&path, cut).unwrap();
        path
    }

    /// `lindera dictionary train` warns on stderr, not on stdout, when no gold token
    /// is a seed word, and still trains (#1259), as on the corpus of
    /// `cut_corpus`. The files as they are give no warning.
    #[test]
    fn train_warns_on_stderr_when_no_gold_token_is_a_seed_word() {
        let dir = tempfile::tempdir().unwrap();
        let corpus = training_dir().join("corpus.txt");

        let output = train_command(&corpus, &dir.path().join("model.dat"))
            .output()
            .unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(output.status.success(), "got: {stderr}");
        assert!(!stderr.contains("seed word"), "got: {stderr}");

        let cut_corpus = cut_corpus(dir.path());
        let model = dir.path().join("cut.dat");

        let output = train_command(&cut_corpus, &model).output().unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(output.status.success(), "got: {stderr}");
        assert!(
            stderr.contains(
                "Warning: 0 of the 14 gold tokens are seed words, and 14 are not although seed \
                 rows have their surface."
            ),
            "got: {stderr}"
        );
        assert!(
            stderr.contains(
                "\n  gold token: 外国\t名詞,一般,*,*,*,*\n  \
                 seed row:   外国\t名詞,一般,*,*,*,*,外国,ガイコク,ガイコク\n"
            ),
            "got: {stderr}"
        );
        assert!(!stdout.contains("seed word"), "got: {stdout}");
        assert!(model.is_file());
    }

    /// `lindera dictionary train` reports a stop near the optimum as converged, without
    /// a warning of the optimizer, and writes the model (#1300). On the
    /// corpus of `cut_corpus`, L1 with `--lambda 1` and the convergence test
    /// turned off (`--eta 0`) runs until the objective changes by less than
    /// its rounding; on macOS arm64 an iteration then left it unchanged, with
    /// a gradient 2.2e-8 times its initial norm, and `lindera dictionary train` warned
    /// that the optimizer could not make progress. Which way such a run
    /// stops depends on the platform.
    #[test]
    fn train_reports_a_stop_near_the_optimum_as_converged() {
        let dir = tempfile::tempdir().unwrap();
        let corpus = cut_corpus(dir.path());
        let model = dir.path().join("model.dat");

        let output = train_command(&corpus, &model)
            .args(["--regularization", "l1", "--lambda", "1", "--eta", "0"])
            .output()
            .unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(output.status.success(), "got: {stderr}");
        assert!(
            stdout.lines().any(|line| {
                line.starts_with("L-BFGS stopped after ") && line.ends_with(": converged")
            }),
            "got: {stdout}"
        );
        for warning in [
            "Warning: the optimizer could not make progress",
            "Warning: the line search failed",
        ] {
            assert!(!stderr.contains(warning), "got: {stderr}");
        }
        assert!(model.is_file());
    }

    /// `lindera train` and `lindera export`, deprecated, write what `lindera
    /// dictionary train` and `lindera dictionary export` write (#1483).
    #[test]
    fn deprecated_train_and_export_run_as_the_dictionary_commands() {
        let dir = tempfile::tempdir().unwrap();
        // One output for each form: the first argument tells them apart.
        let form = |command: &Command| {
            if command.get_args().next().unwrap() == "dictionary" {
                "new"
            } else {
                "old"
            }
        };
        let corpus = training_dir().join("corpus.txt");

        // The standard output of `train` has the path of the model and the
        // time the training took.
        let (output, old_stdout) = run_both_forms("train", |command| {
            let model = dir.path().join(format!("{}.dat", form(command)));
            command
                .args(&train_inputs_args(&corpus, &model)[2..])
                .args(["--max-iterations", "3", "--max-threads", "1"]);
        });
        assert!(output.status.success());
        let stable = |stdout: &str| -> Vec<String> {
            stdout
                .lines()
                .filter(|line| !line.starts_with("Training completed successfully in "))
                .map(|line| line.replace("old.dat", "new.dat"))
                .collect()
        };
        let new_stdout = String::from_utf8(output.stdout).unwrap();
        assert!(new_stdout.contains("Model saved to "), "got: {new_stdout}");
        assert_eq!(stable(&old_stdout), stable(&new_stdout));
        assert_eq!(
            std::fs::read(dir.path().join("old.dat")).unwrap(),
            std::fs::read(dir.path().join("new.dat")).unwrap()
        );

        // `export` lists the files it wrote: each form runs in a directory
        // of its own and writes to the same relative path.
        let output = assert_deprecated_name_runs_as_dictionary("export", |command| {
            let directory = dir.path().join(form(command));
            std::fs::create_dir(&directory).unwrap();
            let exported = Path::new("dictionary");
            command
                .current_dir(directory)
                .args(["--model", dir.path().join("new.dat").to_str().unwrap()])
                .args([
                    "--metadata",
                    training_dir().join("metadata.json").to_str().unwrap(),
                ])
                .args(["--output", exported.to_str().unwrap()]);
        });
        assert!(output.status.success());
        for file in ["lex.csv", "matrix.def", "unk.def", "char.def"] {
            assert_eq!(
                std::fs::read(dir.path().join("old/dictionary").join(file)).unwrap(),
                std::fs::read(dir.path().join("new/dictionary").join(file)).unwrap(),
                "{file} differs"
            );
        }
    }
}
