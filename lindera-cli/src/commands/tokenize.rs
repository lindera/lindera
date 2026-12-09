mod parallel;

use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Read, Write};
use std::path::PathBuf;
use std::str::FromStr;

use lindera::LinderaResult;
use lindera::analysis::character_filter::CharacterFilterLoader;
use lindera::analysis::token_filter::TokenFilterLoader;
use lindera::analysis::tokenizer::TokenizerBuilder;
use lindera::error::{LinderaError, LinderaErrorKind};
use lindera::mode::Mode;
use lindera::space_penalty::SpacePenaltyConfig;
use lindera::token::Token;
use lindera_cli::get_version;

use super::{io_err, stdout_err};

#[derive(Debug, clap::Args)]
#[clap(
    author,
    about = "Tokenize text using a morphological analysis dictionary",
    version = get_version(),
)]
pub struct TokenizeArgs {
    #[clap(
        short = 'd',
        long = "dict",
        required = true,
        help = "Dictionary URI or directory path (e.g., embedded://ipadic, /path/to/dictionary; lindera dictionary download prints the path of a downloaded one)"
    )]
    dict: String,
    #[clap(
        short = 'o',
        long = "output",
        default_value = "mecab",
        help = "Output format (mecab|wakati|json)"
    )]
    output: String,
    #[clap(
        short = 'u',
        long = "user-dict",
        help = "User dictionary path or URI (optional)"
    )]
    user_dict: Option<String>,
    #[clap(
        short = 'm',
        long = "mode",
        default_value = "normal",
        help = "Tokenization mode (normal|decompose)"
    )]
    mode: Mode,
    #[clap(
        short = 'c',
        long = "char-filter",
        help = "Character filter: <name>, or <name>:<JSON of its arguments>, such as 'unicode_normalize:{\"kind\":\"nfkc\"}'"
    )]
    character_filters: Option<Vec<String>>,
    #[clap(
        short = 't',
        long = "token-filter",
        help = "Token filter: <name>, or <name>:<JSON of its arguments>, such as lowercase or 'length:{\"min\":2}'"
    )]
    token_filters: Option<Vec<String>>,
    #[clap(
        long = "keep-whitespace",
        help = "Keep whitespace tokens in output. Whitespace then also stays in the lattice, so the other tokens can differ from the default output, in which whitespace is dropped and, unless the dictionary's metadata.json turns it off (SudachiDict does), skipped in the lattice as MeCab does"
    )]
    keep_whitespace: bool,
    #[clap(
        long = "disable-skip-whitespace",
        help = "Keep whitespace in the lattice as a node of its own (a whitespace dictionary entry or the SPACE unknown word) instead of skipping it, while still dropping it from the output (the behavior before whitespace skipping). By default the words on either side of whitespace connect directly, as in MeCab, for every dictionary whose metadata.json does not turn skipping off (SudachiDict does). No effect with --keep-whitespace"
    )]
    disable_skip_whitespace: bool,
    #[clap(
        long = "max-grouping-len",
        help = "Cap on unknown-word grouping, in characters beyond the first (MeCab's max-grouping-size; MeCab defaults to 24). Applied at each position: a run (characters that each share a char.def category with the one before, as in MeCab) longer than the cap is not grouped there; the single-character candidate (plus the length ladder and dictionary words) remains and the remaining tail is grouped again once it fits, so no unknown token exceeds cap+1 characters. 0 or omitted: unbounded"
    )]
    max_grouping_len: Option<usize>,
    #[clap(
        long = "disable-unknown-word-ladder",
        help = "Disable the MeCab/Vibrato-inspired unknown-word length ladder (char.def's LENGTH field), leaving out these candidates as before v6; other changes since then, such as unknown words that start inside a grouped run, still apply. Enabled by default"
    )]
    disable_unknown_word_ladder: bool,
    #[clap(
        long = "break-characters",
        value_name = "CHARS",
        conflicts_with = "disable_break_characters",
        help = "Break characters, each character of CHARS (default: ・). No unknown word crosses a boundary between a break character and another character, in any mode, and in decompose mode no system-dictionary word does either (user-dictionary words and words of break characters only stay). Without it, an unknown katakana word runs through ・ with the dictionaries that put ・ in the katakana category (IPADIC, UniDic, ko-dic, CC-CEDICT and Jieba; not SudachiDict): レノン・ジョン is one word while ジョン・レノン splits after ジョン, as in MeCab"
    )]
    break_characters: Option<String>,
    #[clap(
        long = "disable-break-characters",
        help = "Use no break characters: split at ・ only where MeCab does (see --break-characters)"
    )]
    disable_break_characters: bool,
    #[clap(
        long = "disable-space-penalty",
        conflicts_with = "space_penalty_rules",
        help = "Disable the left-space penalty (mecab-ko's left-space-penalty-factor) that a dictionary shipping rules in its metadata.json applies by default (ko-dic). A candidate that starts right after whitespace and whose first part-of-speech tag is listed gets the cost added; disabling it together with --disable-skip-whitespace turns off both changes since v6.0 in how Korean is read around spaces (this penalty and whitespace skipping), but not the other output changes since then, such as the split of sentence-final punctuation runs"
    )]
    disable_space_penalty: bool,
    #[clap(
        long = "space-penalty-rules",
        value_name = "JSON",
        help = "Use explicit left-space penalty rules instead of the dictionary's, e.g. '{\"rules\":[{\"pos\":[\"JKS\",\"JX\"],\"cost\":6000}]}'"
    )]
    space_penalty_rules: Option<String>,
    #[clap(
        long = "mmap",
        help = "Use memory-mapped file loading for the dictionary directory's word list. Ignored for embedded:// dictionaries and when the mmap feature is disabled. Rebuilding or truncating the dictionary directory while a process holds it mapped can cause a SIGBUS on the next lookup."
    )]
    use_mmap: bool,
    #[clap(
        short = 'N',
        long = "nbest",
        default_value = "1",
        help = "Number of N-best results (default: 1)"
    )]
    nbest: usize,
    #[clap(
        long = "nbest-unique",
        help = "Deduplicate N-best results with the same word boundaries (keeps only the lowest-cost POS variant)"
    )]
    nbest_unique: bool,
    #[clap(
        long = "nbest-cost-threshold",
        help = "Maximum cost difference from the best N-best result, over the whole line (e.g. 10000)"
    )]
    nbest_cost_threshold: Option<i64>,
    #[clap(
        long = "max-threads",
        default_value = "1",
        value_parser = clap::builder::RangedU64ValueParser::<usize>::new().range(1..),
        help = "Number of threads that tokenize, 1 or more (default: 1). The output is the same for every number: each line is still tokenized on its own, and the output is written in input order. With 2 or more, a thread of its own reads the input in chunks of lines, and every tokenizing thread holds a copy of the user dictionary"
    )]
    max_threads: usize,
    #[clap(
        help = "Input text file (default: stdin). Each line is tokenized on its own, with only its line terminator (\\n or \\r\\n) removed, so whitespace at the start or end of a line is handled as elsewhere in the line and offsets index the line"
    )]
    input_file: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy)]
/// Formatter type
pub enum Format {
    Mecab,
    Wakati,
    Json,
}

impl FromStr for Format {
    type Err = LinderaError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "mecab" => Ok(Format::Mecab),
            "wakati" => Ok(Format::Wakati),
            "json" => Ok(Format::Json),
            _ => Err(LinderaErrorKind::Args.with_error(anyhow::anyhow!("Invalid format: {s}"))),
        }
    }
}

/// Writes tokens to the given writer in the requested output format.
///
/// The error is returned as it is, so that the caller can tell a standard
/// output without a reader from other errors (see `stdout_err`).
///
/// # Arguments
///
/// * `writer` - The destination for the formatted output (the output buffer of a line, or of a chunk of lines on several threads).
/// * `format` - The output format to render the tokens in.
/// * `tokens` - The tokens produced for one input line.
/// * `details_buf` - A scratch buffer reused across tokens for joining detail fields.
///
/// # Returns
///
/// `Ok(())` on success, or the error of the write.
fn write_output<W: Write>(
    writer: &mut W,
    format: Format,
    tokens: Vec<Token>,
    details_buf: &mut String,
) -> io::Result<()> {
    match format {
        Format::Mecab => mecab_output(writer, tokens, details_buf),
        Format::Json => json_output(writer, tokens),
        Format::Wakati => wakati_output(writer, tokens),
    }
}

/// Writes the N-best results of one input line: for each, an `NBEST <rank>
/// (cost=<cost>)` header and its tokens in the requested output format.
///
/// # Arguments
///
/// * `writer` - The destination for the formatted output (the output buffer of a line, or of a chunk of lines on several threads).
/// * `format` - The output format to render the tokens in.
/// * `results` - The results, best first, each with its tokens and its cost.
/// * `details_buf` - A scratch buffer reused across tokens for joining detail fields.
///
/// # Returns
///
/// `Ok(())` on success, or the error of the write.
fn write_nbest_output<W: Write>(
    writer: &mut W,
    format: Format,
    results: Vec<(Vec<Token>, i64)>,
    details_buf: &mut String,
) -> io::Result<()> {
    for (rank, (tokens, cost)) in results.into_iter().enumerate() {
        writeln!(writer, "NBEST {} (cost={})", rank + 1, cost)?;
        write_output(writer, format, tokens, details_buf)?;
    }
    Ok(())
}

/// Writes tokens in the MeCab format: one `surface\tdetails` line per token,
/// terminated by an `EOS` line.
///
/// # Arguments
///
/// * `writer` - The destination for the formatted output.
/// * `tokens` - The tokens produced for one input line.
/// * `details_buf` - A scratch buffer reused across tokens for joining detail fields.
///
/// # Returns
///
/// `Ok(())` on success, or the error of the write.
fn mecab_output<W: Write>(
    writer: &mut W,
    mut tokens: Vec<Token>,
    details_buf: &mut String,
) -> io::Result<()> {
    for token in tokens.iter_mut() {
        details_buf.clear();
        // details_iter reads the details in one pass, without the fresh
        // Vec<&str> that details() collects on every call (#942) or the
        // per-token cache it loads (#1399); the joined string reuses
        // details_buf.
        for (i, detail) in token.details_iter().enumerate() {
            if i > 0 {
                details_buf.push(',');
            }
            details_buf.push_str(detail);
        }
        // Written as they are, without the formatting machinery that
        // `writeln!` goes through.
        writer.write_all(token.surface.as_bytes())?;
        writer.write_all(b"\t")?;
        writer.write_all(details_buf.as_bytes())?;
        writer.write_all(b"\n")?;
    }
    writer.write_all(b"EOS\n")?;

    Ok(())
}

/// Writes tokens as a pretty-printed JSON array of token objects.
///
/// # Arguments
///
/// * `writer` - The destination for the formatted output.
/// * `tokens` - The tokens produced for one input line.
///
/// # Returns
///
/// `Ok(())` on success, or the error of the write. An error of `serde_json`
/// is converted with `io::Error::from`, which gives back the `io::Error` of
/// a failed write as it was; serializing the token values fails for no other
/// reason.
fn json_output<W: Write>(writer: &mut W, mut tokens: Vec<Token>) -> io::Result<()> {
    let mut json_tokens = Vec::new();
    for token in tokens.iter_mut() {
        let token_value = token.as_value();
        json_tokens.push(token_value);
    }

    serde_json::to_writer_pretty(&mut *writer, &json_tokens).map_err(io::Error::from)?;
    writer.write_all(b"\n")?;

    Ok(())
}

/// Writes tokens in the wakati format: surfaces separated by single spaces on
/// one line. The line is written even without tokens (an empty line, as
/// MeCab writes it), so the output has one line per input line, or per
/// N-best result.
///
/// # Arguments
///
/// * `writer` - The destination for the formatted output.
/// * `tokens` - The tokens produced for one input line.
///
/// # Returns
///
/// `Ok(())` on success, or the error of the write.
fn wakati_output<W: Write>(writer: &mut W, tokens: Vec<Token>) -> io::Result<()> {
    for (i, token) in tokens.iter().enumerate() {
        if i > 0 {
            writer.write_all(b" ")?;
        }
        writer.write_all(token.surface.as_bytes())?;
    }
    writer.write_all(b"\n")?;

    Ok(())
}

/// Removes the line terminator that `BufRead::read_line` leaves at the end of
/// a line: a final `\n` and, only then, one `\r` before it (the rule of
/// `str::lines`).
///
/// Whitespace at the start or end of the line is kept, so it is tokenized
/// as elsewhere in the line (by default, whitespace of the `SPACE` category
/// is skipped and dropped by the segmenter, and U+3000 is a token with
/// IPADIC) and token offsets index the input line. A last line without `\n` is returned
/// unchanged, and any other `\r` stays part of the line. Unlike MeCab, which
/// removes only the `\n` and outputs the `\r` of a CRLF line as an unknown
/// word, the `\r` of a CRLF line is removed, so text with Windows line
/// endings does not end every line with a `\r` token.
///
/// # Arguments
///
/// * `line` - One line as read by `BufRead::read_line`.
///
/// # Returns
///
/// The line without its line terminator.
fn strip_line_terminator(line: &str) -> &str {
    match line.strip_suffix('\n') {
        Some(line) => line.strip_suffix('\r').unwrap_or(line),
        None => line,
    }
}

pub fn tokenize(args: TokenizeArgs) -> LinderaResult<()> {
    let mut builder = TokenizerBuilder::new()?;

    // Set dictionary directory URI. URIs and paths are passed through
    // unchanged; a bare dictionary name (e.g. `ipadic`) is rejected with a
    // hint to `embedded://ipadic` and to the downloaded directory.
    let dict_uri = crate::dictionary_registry::resolve_dictionary_arg(
        args.dict.as_str(),
        "--dict",
        &crate::dictionary_registry::embedded_dictionary_names(),
        crate::dictionary_registry::dictionaries_dir,
    )?;
    builder.set_segmenter_dictionary(dict_uri.as_str());

    // Set user dictionary URI
    if let Some(user_dic_uri) = args.user_dict {
        builder.set_segmenter_user_dictionary(user_dic_uri.as_str());
    }

    // Mode
    builder.set_segmenter_mode(&args.mode);

    // Keep whitespace (default is to skip and drop it, as MeCab does)
    if args.keep_whitespace {
        builder.set_segmenter_keep_whitespace(true);
    }

    // Whitespace skipping in the lattice (default: enabled)
    if args.disable_skip_whitespace {
        builder.set_segmenter_skip_whitespace(false);
    }

    // Unknown-word grouping cap (default: unbounded)
    if let Some(max_grouping_len) = args.max_grouping_len {
        builder.set_segmenter_max_grouping_len(max_grouping_len);
    }

    // Unknown-word length ladder (default: enabled)
    if args.disable_unknown_word_ladder {
        builder.set_segmenter_unknown_word_ladder(false);
    }

    // Break characters: `・` by default (#1353).
    if args.disable_break_characters {
        builder.set_segmenter_break_characters(Some(""));
    }
    if let Some(chars) = args.break_characters.as_deref() {
        builder.set_segmenter_break_characters(Some(chars));
    }

    // Left-space penalty: on by default with the rules the dictionary ships
    // (ko-dic). `--disable-space-penalty` turns it off and
    // `--space-penalty-rules` replaces the rules (clap rejects both together).
    if args.disable_space_penalty {
        builder.set_segmenter_space_penalty_from_dictionary(false);
    }
    if let Some(rules) = args.space_penalty_rules.as_deref() {
        let config: SpacePenaltyConfig = serde_json::from_str(rules).map_err(|err| {
            LinderaErrorKind::Args
                .with_error(anyhow::anyhow!("invalid --space-penalty-rules JSON: {err}"))
        })?;
        builder.set_segmenter_space_penalty(Some(&config));
    }

    // Memory-mapped dictionary loading (ignored for embedded:// dictionaries)
    if args.use_mmap {
        builder.set_segmenter_use_mmap(true);
    }

    // Tokenizer. The error of the builder is passed on as it is: wrapping it
    // in one of the command added a level that said nothing (#1621).
    let mut tokenizer = builder.build()?;

    // output format
    let output_format = Format::from_str(args.output.as_str())?;

    // Character flters
    for filter in args.character_filters.iter().flatten() {
        let character_filter = CharacterFilterLoader::load_from_cli_flag(filter)?;
        tokenizer.append_character_filter(character_filter);
    }

    // Token filters
    for filter in args.token_filters.iter().flatten() {
        let token_filter = TokenFilterLoader::load_from_cli_flag(filter)?;
        tokenizer.append_token_filter(token_filter);
    }

    // On several threads, `parallel` reads, tokenizes and writes (#1402);
    // on one, the loop below does.
    if args.max_threads > 1 {
        let input: Box<dyn Read + Send> = match args.input_file {
            Some(input_file) => Box::new(File::open(input_file).map_err(io_err)?),
            None => Box::new(io::stdin()),
        };
        let settings = parallel::Settings {
            format: output_format,
            nbest: args.nbest,
            nbest_unique: args.nbest_unique,
            nbest_cost_threshold: args.nbest_cost_threshold,
        };
        return parallel::tokenize_lines(tokenizer, input, settings, args.max_threads);
    }

    // input file
    let mut reader: Box<dyn BufRead> = if let Some(input_file) = args.input_file {
        Box::new(BufReader::new(File::open(input_file).map_err(io_err)?))
    } else {
        Box::new(BufReader::new(io::stdin()))
    };

    let nbest = args.nbest;
    let nbest_unique = args.nbest_unique;
    let nbest_cost_threshold = args.nbest_cost_threshold;

    // Reusable analysis session: keeps the lattice, the backtrace scratch,
    // and the character-filtered text buffer alive across lines, so token
    // surfaces stay borrowed (no per-token String) even when character
    // filters are configured (#942).
    let mut worker = tokenizer.into_worker();

    // Buffer all output on a locked stdout: the default line-buffered stdout
    // would otherwise issue one write syscall per output line.
    let stdout = io::stdout();
    let mut writer = BufWriter::new(stdout.lock());

    // Reused across every line/token to avoid per-line and per-token
    // reallocations.
    let mut text = String::new();
    let mut details_buf = String::new();
    // The output of a line is formatted into a buffer first, as the threads
    // of `parallel` format it, so that the formatting functions have one
    // instance: an instance for each writer gives the functions they call
    // two callers, which changes what fat LTO inlines (#1402).
    let mut line_output = Vec::new();

    loop {
        // read the text to be tokenized from stdin
        text.clear();
        let size = reader.read_line(&mut text).map_err(io_err)?;
        if size == 0 {
            // EOS
            break;
        }

        // Remove only the line terminator, not the whitespace at the ends of
        // the line, which is part of the input (#1115).
        let line = strip_line_terminator(&text);

        // Writing to a `Vec` does not fail.
        line_output.clear();
        if nbest >= 2 {
            let results = worker.tokenize_nbest(line, nbest, nbest_unique, nbest_cost_threshold)?;
            write_nbest_output(&mut line_output, output_format, results, &mut details_buf)
                .map_err(io_err)?;
        } else {
            let tokens = worker.tokenize(line)?;
            write_output(&mut line_output, output_format, tokens, &mut details_buf)
                .map_err(io_err)?;
        }

        // A write that fails because the standard output has no reader ends
        // the loop with an error that `main` turns into exit code 0, so the
        // rest of the input is not read (#1316).
        writer.write_all(&line_output).map_err(stdout_err)?;
    }

    // Surface write errors instead of letting the implicit flush on drop
    // swallow them.
    writer.flush().map_err(stdout_err)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::{TokenizeArgs, strip_line_terminator};

    /// `TokenizeArgs` is a `clap::Args` group; parse it through a throwaway
    /// command so the flag rules can be checked without the whole CLI.
    #[derive(Debug, Parser)]
    struct Cli {
        #[clap(flatten)]
        args: TokenizeArgs,
    }

    #[test]
    fn strip_line_terminator_removes_lf_and_crlf() {
        assert_eq!(strip_line_terminator("東京\n"), "東京");
        assert_eq!(strip_line_terminator("東京\r\n"), "東京");
        assert_eq!(strip_line_terminator("\n"), "");
        assert_eq!(strip_line_terminator("\r\n"), "");
    }

    #[test]
    fn strip_line_terminator_keeps_a_line_without_lf() {
        // The last line of the input may have no terminator; a `\r` that is
        // not followed by `\n` is part of the line.
        assert_eq!(strip_line_terminator("東京"), "東京");
        assert_eq!(strip_line_terminator(""), "");
        assert_eq!(strip_line_terminator("東京\r"), "東京\r");
        assert_eq!(strip_line_terminator("東\r京\n"), "東\r京");
    }

    #[test]
    fn strip_line_terminator_removes_one_cr_only() {
        assert_eq!(strip_line_terminator("東京\r\r\n"), "東京\r");
        assert_eq!(strip_line_terminator("東京\n\n"), "東京\n");
    }

    #[test]
    fn strip_line_terminator_keeps_whitespace_at_the_ends() {
        assert_eq!(strip_line_terminator("  東京 \n"), "  東京 ");
        assert_eq!(strip_line_terminator("\t東京\t\r\n"), "\t東京\t");
        assert_eq!(
            strip_line_terminator("\u{3000}東京\u{3000}\n"),
            "\u{3000}東京\u{3000}"
        );
        assert_eq!(
            strip_line_terminator("\u{a0}東京\u{a0}\n"),
            "\u{a0}東京\u{a0}"
        );
        assert_eq!(strip_line_terminator("   \n"), "   ");
    }

    #[test]
    fn disable_skip_whitespace_flag() {
        let base = ["lindera", "--dict", "embedded://ko-dic"];
        let cli = Cli::try_parse_from(base.iter()).unwrap();
        assert!(!cli.args.disable_skip_whitespace);
        let cli =
            Cli::try_parse_from(base.iter().chain(["--disable-skip-whitespace"].iter())).unwrap();
        assert!(cli.args.disable_skip_whitespace);
    }

    /// `--max-threads` defaults to 1, the loop on one thread, takes 1 or
    /// more, and has no short form: `-t` stays `--token-filter` (#1402).
    #[test]
    fn max_threads_flag() {
        let base = ["lindera", "--dict", "embedded://ipadic"];
        let cli = Cli::try_parse_from(base.iter()).unwrap();
        assert_eq!(cli.args.max_threads, 1);
        let cli = Cli::try_parse_from(base.iter().chain(["--max-threads", "4"].iter())).unwrap();
        assert_eq!(cli.args.max_threads, 4);
        assert!(Cli::try_parse_from(base.iter().chain(["--max-threads", "0"].iter())).is_err());
        let cli = Cli::try_parse_from(base.iter().chain(["-t", "lowercase"].iter())).unwrap();
        assert_eq!(cli.args.max_threads, 1);
        assert_eq!(cli.args.token_filters, Some(vec!["lowercase".to_string()]));
    }

    #[test]
    fn disable_space_penalty_conflicts_with_explicit_rules() {
        let rules = r#"{"rules":[{"pos":["JKS"],"cost":6000}]}"#;
        let base = ["lindera", "--dict", "embedded://ko-dic"];

        let cli =
            Cli::try_parse_from(base.iter().chain(["--disable-space-penalty"].iter())).unwrap();
        assert!(cli.args.disable_space_penalty);
        assert!(cli.args.space_penalty_rules.is_none());

        let cli = Cli::try_parse_from(base.iter().chain(["--space-penalty-rules", rules].iter()))
            .unwrap();
        assert!(!cli.args.disable_space_penalty);
        assert_eq!(cli.args.space_penalty_rules.as_deref(), Some(rules));

        let err = Cli::try_parse_from(
            base.iter()
                .chain(["--disable-space-penalty", "--space-penalty-rules", rules].iter()),
        )
        .unwrap_err();
        assert_eq!(err.kind(), clap::error::ErrorKind::ArgumentConflict);
    }
}
