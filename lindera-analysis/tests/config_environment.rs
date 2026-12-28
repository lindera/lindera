//! Which builders read the environment variables that name a configuration
//! file. The variables are those of a process, which the tests of a file
//! share, so each case runs in a process of its own.

use std::process::{Command, Output};

use lindera_analysis::tokenizer::TokenizerBuilder;

/// The variable that names the configuration file.
const FILE: &str = "LINDERA_CONFIG_FILE";
/// The former name of [`FILE`].
const DEPRECATED: &str = "LINDERA_CONFIG_PATH";
/// Set for the process of a case.
const CHILD: &str = "LINDERA_CONFIG_ENVIRONMENT_CHILD";
/// A configuration file with a filter.
const WITH_A_FILTER: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/uppercase-config.yaml"
);
/// A configuration file that does not exist.
const MISSING: &str = "/no/such/lindera.yml";

/// What the process of a case does: makes the builder the variable asks for,
/// and prints it.
#[test]
fn environment_child() {
    let Some(maker) = std::env::var_os(CHILD) else {
        return;
    };
    let builder = if maker == "new" {
        TokenizerBuilder::new()
    } else {
        TokenizerBuilder::from_config(serde_json::json!({}))
    };
    println!("made {:?}", builder.unwrap());
}

/// Runs [`environment_child`] with one of the variables set, or none.
fn child(maker: &str, variable: Option<(&str, &str)>) -> Output {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args(["--exact", "environment_child", "--nocapture"])
        .env(CHILD, maker)
        .env_remove(FILE)
        .env_remove(DEPRECATED);
    if let Some((name, value)) = variable {
        command.env(name, value);
    }
    command.output().unwrap()
}

/// The builder a process printed, which must have ended well.
fn made(output: &Output) -> String {
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{stdout}");
    let (_, made) = stdout.split_once("made ").expect("no builder");
    made.lines().next().unwrap_or_default().to_string()
}

/// `from_config` makes the same builder whatever the variables are, without a
/// warning, where `new` reads the file, warns or fails (#1721).
#[test]
fn from_config_does_not_read_the_environment() {
    let empty = made(&child("from_config", None));
    assert_eq!(made(&child("new", None)), empty);

    for variable in [
        (FILE, WITH_A_FILTER),
        (FILE, MISSING),
        (DEPRECATED, WITH_A_FILTER),
    ] {
        let output = child("from_config", Some(variable));
        assert_eq!(made(&output), empty, "{variable:?}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!stderr.contains(DEPRECATED), "{variable:?}: {stderr}");
    }

    // The variables do reach the process: `new` differs with each of them.
    for variable in [(FILE, WITH_A_FILTER), (DEPRECATED, WITH_A_FILTER)] {
        let output = child("new", Some(variable));
        assert!(made(&output).contains("uppercase"), "{variable:?}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(
            stderr.contains(DEPRECATED),
            variable.0 == DEPRECATED,
            "{variable:?}: {stderr}"
        );
    }
    let output = child("new", Some((FILE, MISSING)));
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Failed to open tokenizer config file"),
        "{stderr}"
    );
}
