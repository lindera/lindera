// As in main.rs: messages on stderr go through `lindera_crf::console`, not
// `eprint!` and `eprintln!`, which panic when stderr has no reader (#1338) or
// is full and non-blocking (#1329).
#![deny(clippy::print_stderr)]

use env_logger::{Builder, Env};
use lindera::error::LinderaError;

/// The version of this crate, shown by `lindera --version`.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The log filter used when `RUST_LOG` is not set: warnings and errors.
const DEFAULT_LOG_FILTER: &str = "warn";

/// Returns the version of this crate.
///
/// # Returns
///
/// The version, such as `7.0.0`.
pub fn get_version() -> &'static str {
    VERSION
}

/// Returns a logger builder that reads its filter and write style from
/// `env`, with [`DEFAULT_LOG_FILTER`] when the filter variable is not set.
///
/// The logger writes to stderr, env_logger's default target, so that stdout
/// carries only the output of the command.
///
/// # Arguments
///
/// * `env` - The environment variables to read the filter and the write
///   style from.
///
/// # Returns
///
/// The builder.
fn logger_builder(env: Env) -> Builder {
    Builder::from_env(env.default_filter_or(DEFAULT_LOG_FILTER))
}

/// Installs the logger that writes the records of the `log` crate, such as
/// the warnings of the library crates, to stderr.
///
/// `RUST_LOG` sets the filter, for example `error` to hide the warnings or
/// `debug` for more detail; without it, warnings and errors are written.
/// `RUST_LOG_STYLE` sets whether the output is colored (`auto` by default).
///
/// # Panics
///
/// Panics if a logger has already been installed in this process, so call it
/// once, at the start of `main`.
pub fn init_logger() {
    logger_builder(Env::default()).init();
}

/// The text the command writes to stderr for the error that ends it.
///
/// The first line is `Error: LinderaError { kind: <kind>, source: <message> }`,
/// which is how the command has always written an error without a cause.
/// Under `Caused by:` come the causes of the message that are not in the
/// text written before them, numbered when there are several, as `anyhow`
/// writes them. A `LinderaError` writes its source in its own message and
/// gives it as its cause as well, so a `LinderaError` inside another would
/// otherwise be written twice; a cause that adds to the message, such as the
/// I/O error under a context, is written (#1621).
///
/// # Arguments
///
/// * `err` - The error a subcommand returned.
///
/// # Returns
///
/// The text, which ends with a newline.
pub fn error_report(err: &LinderaError) -> String {
    use std::error::Error;
    use std::fmt::Write;

    let message = err.source().map(ToString::to_string).unwrap_or_default();
    let mut report = format!(
        "Error: LinderaError {{ kind: {:?}, source: {message} }}",
        err.kind()
    );
    // What has been written, which a cause that only repeats it is in.
    let mut written = message;
    let mut causes = Vec::new();
    let mut next = err.source().and_then(Error::source);
    while let Some(cause) = next {
        let text = cause.to_string();
        if !written.contains(&text) {
            written.push('\n');
            written.push_str(&text);
            causes.push(text);
        }
        next = cause.source();
    }
    match causes.as_slice() {
        [] => {}
        [cause] => {
            let _ = write!(report, "\n\nCaused by:\n    {cause}");
        }
        _ => {
            report.push_str("\n\nCaused by:");
            for (index, cause) in causes.iter().enumerate() {
                let _ = write!(report, "\n    {index}: {cause}");
            }
        }
    }
    report.push('\n');
    report
}

#[cfg(test)]
mod tests {
    use env_logger::Env;

    use super::logger_builder;

    #[test]
    fn logger_writes_warnings_without_a_filter_variable() {
        // No environment sets this variable, so the default filter applies.
        let env = Env::new().filter("LINDERA_CLI_TEST_UNSET_LOG_FILTER");
        assert_eq!(logger_builder(env).build().filter(), log::LevelFilter::Warn);
    }

    /// The text of an error (#1621): each message once, and the causes that
    /// add to it.
    mod error_report {
        use std::io;

        use lindera::error::{LinderaError, LinderaErrorKind};

        use crate::error_report;

        fn no_such_file() -> io::Error {
            io::Error::new(io::ErrorKind::NotFound, "No such file or directory")
        }

        /// An error without a cause is written as the command always wrote
        /// it, which the tests of the command and the documentation show.
        #[test]
        fn an_error_without_a_cause_is_one_line() {
            let err = LinderaErrorKind::Content.with_error(anyhow::anyhow!("--dict is needed"));
            assert_eq!(
                error_report(&err),
                "Error: LinderaError { kind: Content, source: --dict is needed }\n"
            );
        }

        /// A `LinderaError` inside another is in the text of the outer one,
        /// so its message is not written again as a cause.
        #[test]
        fn a_cause_in_the_message_is_not_written_again() {
            let inner = LinderaErrorKind::Dictionary
                .with_error(anyhow::anyhow!("embedded://nosuch: no dictionary"));
            let err = LinderaErrorKind::Args.with_error(inner);
            let report = error_report(&err);
            assert_eq!(
                report,
                "Error: LinderaError { kind: Args, source: LinderaError(kind=Dictionary, \
                 source=embedded://nosuch: no dictionary) }\n"
            );
            assert_eq!(report.matches("no dictionary").count(), 1, "{report}");
        }

        /// A cause that the message does not hold, as the I/O error under a
        /// context, is written under `Caused by:`.
        #[test]
        fn a_cause_that_adds_to_the_message_is_written() {
            let err: LinderaError = LinderaErrorKind::Io
                .with_error(no_such_file())
                .add_context("cannot read /no/file");
            assert_eq!(
                error_report(&err),
                "Error: LinderaError { kind: Io, source: cannot read /no/file }\n\
                 \n\
                 Caused by:\n    \
                 No such file or directory\n"
            );
        }

        /// Several causes are numbered, as `anyhow` numbers them.
        #[test]
        fn several_causes_are_numbered() {
            let err: LinderaError = LinderaErrorKind::Io
                .with_error(no_such_file())
                .add_context("cannot read /no/file")
                .add_context("cannot load the dictionary");
            assert_eq!(
                error_report(&err),
                "Error: LinderaError { kind: Io, source: cannot load the dictionary }\n\
                 \n\
                 Caused by:\n    \
                 0: cannot read /no/file\n    \
                 1: No such file or directory\n"
            );
        }

        /// Under an error that holds another, the causes the outer text
        /// holds are left out and the others are written.
        #[test]
        fn only_the_causes_out_of_the_message_are_written() {
            let inner: LinderaError = LinderaErrorKind::Io
                .with_error(no_such_file())
                .add_context("cannot read /no/file");
            let err = LinderaErrorKind::Args.with_error(inner);
            assert_eq!(
                error_report(&err),
                "Error: LinderaError { kind: Args, source: LinderaError(kind=Io, \
                 source=cannot read /no/file) }\n\
                 \n\
                 Caused by:\n    \
                 No such file or directory\n"
            );
        }
    }
}
