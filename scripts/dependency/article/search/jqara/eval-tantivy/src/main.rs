//! A copy of `eval/src/main.rs` of lindera-tantivy (commit c6e2436) for the article on dependency
//! parsing, with one addition: the ways that add a constant for each token of the question that a
//! candidate has, and for each pair of words of the question that it has close to each other,
//! with no dependency analysis of the candidate (see [`Kind`]). The tests of the original are
//! left out.
//!
//! Measures the ways to rank with the dependency pairs of `examples/dependency_pairs.rs` on
//! JQaRA (<https://huggingface.co/datasets/hotchpotch/JQaRA>), to choose their weights.
//!
//! JQaRA has, for each question, a list of candidate passages from Wikipedia, each judged
//! relevant (it has the answer) or not: 1,667 questions with 100 candidates in its split
//! test, and 1,737 with 50 in its split dev. As its own evaluator does, this program ranks
//! the candidates of each question among themselves, each as its title and its text joined
//! by a space, in an index of its own, and measures nDCG@10 and MRR@10.
//!
//! The index has the three fields of the example, with IPADIC: `text`, the content words
//! in their base forms, and `pairs_a` and `pairs_b`, the pairs of the token filter
//! `japanese_dependency_pair` (`form: word` and `form: word_particle`). For each candidate,
//! the program computes once the BM25 of the words of the question, the numbers of the
//! pairs A and B of the question that it has, and the BM25 of these pairs in the fields of
//! pairs. Each way to rank is computed from these values:
//!
//! - the words alone;
//! - the words, plus a constant for each pair (the example);
//! - the words, plus the BM25 of the pairs times a weight;
//! - the words, times 1 plus a weight for each pair.
//!
//! As in the example, a candidate without a word of the question is not found: it ranks
//! after the candidates that are, in every way. Candidates of the same score are ordered by
//! a hash of their `passage_row_id`: JQaRA lists the relevant candidates of a question near
//! the top, so the order of the list would favor them.
//!
//! The weights of each way are those with the best nDCG@10 on dev. The program reports
//! them on test, with the p-value of a paired randomization test of the nDCG@10 of each
//! question against the words alone.
//!
//! Run it with the two Parquet files of JQaRA:
//!
//! ```shell
//! cargo run --release --manifest-path eval/Cargo.toml -- \
//!     dev-00000-of-00001.parquet test-00000-of-00001.parquet
//! ```

use std::collections::{BTreeSet, HashMap};
use std::error::Error;
use std::fs::File;
use std::path::Path;
use std::time::Instant;

use lindera::LinderaResult;
use lindera::analysis::token_filter::japanese_base_form::JapaneseBaseFormTokenFilter;
use lindera::analysis::token_filter::japanese_dependency::JapaneseDependencyTokenFilter;
use lindera::analysis::token_filter::japanese_dependency_pair::{
    JapaneseDependencyPairTokenFilter, PairForm,
};
use lindera::analysis::token_filter::{BoxTokenFilter, TokenFilter};
use lindera::dictionary::load_dictionary;
use lindera::mode::Mode;
use lindera::segmenter::Segmenter;
use lindera::token::Token;
use lindera_tantivy::tokenizer::LinderaTokenizer;
use parquet::file::reader::{FileReader, SerializedFileReader};
use parquet::record::Field as ParquetField;
use tantivy::collector::TopDocs;
use tantivy::query::{BooleanQuery, ConstScoreQuery, Occur, Query, TermQuery};
use tantivy::schema::{
    Field, INDEXED, IndexRecordOption, STORED, Schema, TextFieldIndexing, TextOptions, Value,
};
use tantivy::tokenizer::TokenStream;
use tantivy::{Index, Searcher, TantivyDocument, Term, doc};

/// The first levels of `part_of_speech` of the content words of IPADIC, as in the example.
const CONTENT_WORDS: [&str; 3] = ["名詞", "動詞", "形容詞"];

/// The number of rounds of the randomization test.
const ROUNDS: usize = 10_000;

/// The weights that each way tries, for the pairs A and for the pairs B.
const CONSTANTS: [f32; 6] = [0.0, 0.25, 0.5, 1.0, 2.0, 4.0];
const BM25_WEIGHTS: [f32; 6] = [0.0, 0.1, 0.25, 0.5, 1.0, 2.0];
const RELATIVE_WEIGHTS: [f32; 6] = [0.0, 0.05, 0.1, 0.25, 0.5, 1.0];

/// The weights of the example, 1.0 for a pair A and 2.0 for a pair B.
const EXAMPLE: Way = Way::Constant(1.0, 2.0);

/// The windows of the proximity: two words are close when the difference of their positions in
/// the candidate, counted in the tokens of the field `text`, is at most this. The last one is any
/// distance: the two words in the same candidate.
const WINDOWS: [u32; 6] = [1, 2, 4, 8, 16, u32::MAX];

/// A candidate passage of a question.
struct Candidate {
    /// Its `passage_row_id`.
    row_id: String,
    /// Its title and its text, joined by a space.
    text: String,
    /// Whether it is judged relevant.
    relevant: bool,
}

/// A question of JQaRA with its candidates.
struct Question {
    /// Its text.
    text: String,
    /// Its candidates, in the order of the dataset.
    candidates: Vec<Candidate>,
}

/// Reads the questions of a Parquet file of JQaRA, in the order of their first rows.
fn read_questions(path: &Path) -> Result<Vec<Question>, Box<dyn Error>> {
    let reader = SerializedFileReader::new(File::open(path)?)?;
    let mut questions: Vec<Question> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    for row in reader.get_row_iter(None)? {
        let row = row?;
        let mut values: HashMap<&str, &ParquetField> = HashMap::new();
        for (name, field) in row.get_column_iter() {
            values.insert(name.as_str(), field);
        }
        let string = |name: &str| -> Result<String, Box<dyn Error>> {
            match values.get(name) {
                Some(ParquetField::Str(value)) => Ok(value.clone()),
                other => Err(format!("column {name}: {other:?}").into()),
            }
        };
        let relevant = match values.get("label") {
            Some(ParquetField::Long(label)) => *label == 1,
            other => return Err(format!("column label: {other:?}").into()),
        };
        let candidate = Candidate {
            row_id: string("passage_row_id")?,
            text: format!("{} {}", string("title")?, string("text")?),
            relevant,
        };
        let id = string("q_id")?;
        let position = *index.entry(id).or_insert_with(|| {
            questions.push(Question {
                text: String::new(),
                candidates: Vec::new(),
            });
            questions.len() - 1
        });
        if questions[position].candidates.is_empty() {
            questions[position].text = string("question")?;
        }
        questions[position].candidates.push(candidate);
    }
    Ok(questions)
}

/// A token filter that keeps the content words, as in the example.
#[derive(Clone)]
struct ContentWords;

impl TokenFilter for ContentWords {
    fn name(&self) -> &'static str {
        "content_words"
    }

    fn apply(&self, tokens: &mut Vec<Token<'_>>) -> LinderaResult<()> {
        tokens.retain_mut(|token| {
            token
                .get("part_of_speech")
                .is_some_and(|part_of_speech| CONTENT_WORDS.contains(&part_of_speech))
        });
        Ok(())
    }
}

/// The tokenizers of the three fields, built once and cloned for each index.
#[derive(Clone)]
struct Analyzers {
    text: LinderaTokenizer,
    pairs_a: LinderaTokenizer,
    pairs_b: LinderaTokenizer,
}

impl Analyzers {
    fn new() -> LinderaResult<Self> {
        let segmenter = || -> LinderaResult<Segmenter> {
            Ok(Segmenter::new(
                Mode::Normal,
                load_dictionary("embedded://ipadic")?,
                None,
            ))
        };
        let mut text = LinderaTokenizer::from_segmenter(segmenter()?);
        text.append_token_filter(BoxTokenFilter::from(JapaneseBaseFormTokenFilter::new()));
        text.append_token_filter(BoxTokenFilter::from(ContentWords));
        let pairs = |form| -> LinderaResult<LinderaTokenizer> {
            let mut tokenizer = LinderaTokenizer::from_segmenter(segmenter()?);
            tokenizer.append_token_filter(BoxTokenFilter::from(
                JapaneseDependencyTokenFilter::from_embedded("ipadic")?,
            ));
            tokenizer.append_token_filter(BoxTokenFilter::from(
                JapaneseDependencyPairTokenFilter::new(form),
            ));
            Ok(tokenizer)
        };
        Ok(Self {
            text,
            pairs_a: pairs(PairForm::Word)?,
            pairs_b: pairs(PairForm::WordParticle)?,
        })
    }
}

/// What the ways to rank need of a candidate.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Features {
    /// BM25 of the words of the question in `text`; 0 when it has none of them.
    words: f32,
    /// The number of the pairs A of the question that it has.
    count_a: f32,
    /// The number of the pairs B of the question that it has.
    count_b: f32,
    /// BM25 of the pairs A of the question in `pairs_a`.
    bm25_a: f32,
    /// BM25 of the pairs B of the question in `pairs_b`.
    bm25_b: f32,
    /// For each window, the number of the pairs A of the question whose two words it has close
    /// to each other ([`Kind::Dependency`]).
    near_dependency: [f32; WINDOWS.len()],
    /// For each window, the number of the pairs of adjacent tokens of the question that it has
    /// close to each other ([`Kind::Adjacent`]).
    near_adjacent: [f32; WINDOWS.len()],
    /// The number of the different tokens of the question that it has.
    tokens: f32,
}

/// The least difference of a position of `a` and one of `b`, both in order, or `None` when one
/// of them is empty.
fn least_distance(a: &[u32], b: &[u32]) -> Option<u32> {
    let (mut i, mut j, mut least) = (0, 0, None);
    while i < a.len() && j < b.len() {
        let distance = a[i].abs_diff(b[j]);
        if least.is_none_or(|l| distance < l) {
            least = Some(distance);
        }
        if a[i] < b[j] {
            i += 1;
        } else {
            j += 1;
        }
    }
    least
}

/// For each window, the number of `word_pairs` whose two words a candidate with the tokens at
/// `positions` has within the window.
fn near_counts(
    positions: &HashMap<&str, Vec<u32>>,
    word_pairs: &BTreeSet<(String, String)>,
) -> [f32; WINDOWS.len()] {
    let mut counts = [0.0; WINDOWS.len()];
    for (a, b) in word_pairs {
        let (Some(a), Some(b)) = (positions.get(a.as_str()), positions.get(b.as_str())) else {
            continue;
        };
        if let Some(distance) = least_distance(a, b) {
            for (w, window) in WINDOWS.iter().enumerate() {
                if distance <= *window {
                    counts[w] += 1.0;
                }
            }
        }
    }
    counts
}

/// An unordered pair of two different words.
fn word_pair(a: &str, b: &str) -> Option<(String, String)> {
    match a.cmp(b) {
        std::cmp::Ordering::Less => Some((a.to_string(), b.to_string())),
        std::cmp::Ordering::Greater => Some((b.to_string(), a.to_string())),
        std::cmp::Ordering::Equal => None,
    }
}

/// A question, analyzed and scored.
struct Scored {
    /// The features of its candidates.
    features: Vec<Features>,
    /// Whether each candidate is relevant.
    relevant: Vec<bool>,
    /// The key that orders the candidates of the same score.
    ties: Vec<u64>,
    /// Whether the question has a pair A and a pair B.
    has_pairs: (bool, bool),
}

/// FNV-1a, a hash that does not change from run to run, for the order of the ties.
fn fnv1a(text: &str) -> u64 {
    text.bytes().fold(0xcbf29ce484222325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
    })
}

/// The texts of the tokens that the tokenizer of `field` gives for `text`.
fn tokens(index: &Index, field: Field, text: &str) -> tantivy::Result<Vec<String>> {
    let mut tokenizer = index.tokenizer_for_field(field)?;
    let mut stream = tokenizer.token_stream(text);
    let mut tokens = Vec::new();
    while stream.advance() {
        tokens.push(stream.token().text.clone());
    }
    Ok(tokens)
}

/// The score of each of the `n` candidates for `query`, 0 for those it does not find.
fn scores(
    searcher: &Searcher,
    query: &dyn Query,
    id: Field,
    n: usize,
) -> tantivy::Result<Vec<f32>> {
    let mut scores = vec![0.0; n];
    for (score, address) in searcher.search(query, &TopDocs::with_limit(n).order_by_score())? {
        let document: TantivyDocument = searcher.doc(address)?;
        let position = document
            .get_first(id)
            .and_then(|value| value.as_u64())
            .ok_or_else(|| {
                tantivy::TantivyError::InternalError("a candidate without its number".to_string())
            })? as usize;
        scores[position] = score;
    }
    Ok(scores)
}

/// Indexes the candidates of `question` and computes their features.
fn score_question(analyzers: &Analyzers, question: &Question) -> tantivy::Result<Scored> {
    let options = |tokenizer: &str| {
        TextOptions::default().set_indexing_options(
            TextFieldIndexing::default()
                .set_tokenizer(tokenizer)
                .set_index_option(IndexRecordOption::WithFreqs),
        )
    };
    let mut schema_builder = Schema::builder();
    let id = schema_builder.add_u64_field("id", INDEXED | STORED);
    let text = schema_builder.add_text_field("text", options("text"));
    let pairs_a = schema_builder.add_text_field("pairs_a", options("pairs_a"));
    let pairs_b = schema_builder.add_text_field("pairs_b", options("pairs_b"));
    let index = Index::create_in_ram(schema_builder.build());
    index.tokenizers().register("text", analyzers.text.clone());
    index
        .tokenizers()
        .register("pairs_a", analyzers.pairs_a.clone());
    index
        .tokenizers()
        .register("pairs_b", analyzers.pairs_b.clone());

    let mut writer = index.writer_with_num_threads(1, 20_000_000)?;
    for (position, candidate) in question.candidates.iter().enumerate() {
        writer.add_document(doc!(
            id => position as u64,
            text => candidate.text.as_str(),
            pairs_a => candidate.text.as_str(),
            pairs_b => candidate.text.as_str(),
        ))?;
    }
    writer.commit()?;
    let searcher = index.reader()?.searcher();
    let n = question.candidates.len();

    let words = tokens(&index, text, &question.text)?;
    let pairs_of = |field| -> tantivy::Result<BTreeSet<String>> {
        Ok(tokens(&index, field, &question.text)?.into_iter().collect())
    };
    let (query_a, query_b) = (pairs_of(pairs_a)?, pairs_of(pairs_b)?);
    let term = |field, text: &str| -> Box<dyn Query> {
        Box::new(TermQuery::new(
            Term::from_field_text(field, text),
            IndexRecordOption::WithFreqs,
        ))
    };
    // BM25 of the terms in `field`, each a clause of its own.
    let bm25 = |field, terms: &mut dyn Iterator<Item = &String>| {
        BooleanQuery::new(
            terms
                .map(|text| (Occur::Should, term(field, text)))
                .collect(),
        )
    };
    // The number of the terms in `field` that a candidate has.
    let count = |field, terms: &BTreeSet<String>| {
        BooleanQuery::new(
            terms
                .iter()
                .map(|text| -> (Occur, Box<dyn Query>) {
                    (
                        Occur::Should,
                        Box::new(ConstScoreQuery::new(term(field, text), 1.0)),
                    )
                })
                .collect(),
        )
    };

    // The pairs of words of the question, for the proximity: the two words of each pair A, and
    // each two adjacent tokens of the question in the field `text`.
    let of_dependency: BTreeSet<(String, String)> = query_a
        .iter()
        .filter_map(|pair| pair.split_once('>'))
        .filter_map(|(word, head)| word_pair(word, head))
        .collect();
    let of_adjacent: BTreeSet<(String, String)> = words
        .windows(2)
        .filter_map(|two| word_pair(&two[0], &two[1]))
        .collect();
    let different: BTreeSet<&String> = words.iter().collect();
    let mut near_dependency = Vec::with_capacity(n);
    let mut near_adjacent = Vec::with_capacity(n);
    let mut of_tokens = Vec::with_capacity(n);
    for candidate in &question.candidates {
        let of_candidate = tokens(&index, text, &candidate.text)?;
        let mut positions: HashMap<&str, Vec<u32>> = HashMap::new();
        for (position, token) in of_candidate.iter().enumerate() {
            positions.entry(token).or_default().push(position as u32);
        }
        near_dependency.push(near_counts(&positions, &of_dependency));
        near_adjacent.push(near_counts(&positions, &of_adjacent));
        of_tokens.push(
            different
                .iter()
                .filter(|token| positions.contains_key(&token[..]))
                .count() as f32,
        );
    }
    if std::env::var("PROXIMITY_DEBUG").is_ok_and(|text| question.text.contains(&text)) {
        eprintln!("question: {}", question.text);
        eprintln!("  tokens: {words:?}");
        eprintln!("  pairs A: {query_a:?}");
        eprintln!("  word pairs of the dependency pairs: {of_dependency:?}");
        eprintln!("  word pairs of adjacent tokens: {of_adjacent:?}");
    }

    let by_words = scores(&searcher, &bm25(text, &mut words.iter()), id, n)?;
    let count_a = scores(&searcher, &count(pairs_a, &query_a), id, n)?;
    let count_b = scores(&searcher, &count(pairs_b, &query_b), id, n)?;
    let bm25_a = scores(&searcher, &bm25(pairs_a, &mut query_a.iter()), id, n)?;
    let bm25_b = scores(&searcher, &bm25(pairs_b, &mut query_b.iter()), id, n)?;
    let features = (0..n)
        .map(|i| Features {
            words: by_words[i],
            count_a: count_a[i],
            count_b: count_b[i],
            bm25_a: bm25_a[i],
            bm25_b: bm25_b[i],
            near_dependency: near_dependency[i],
            near_adjacent: near_adjacent[i],
            tokens: of_tokens[i],
        })
        .collect();
    Ok(Scored {
        features,
        relevant: question.candidates.iter().map(|c| c.relevant).collect(),
        ties: question
            .candidates
            .iter()
            .map(|c| fnv1a(&c.row_id))
            .collect(),
        has_pairs: (!query_a.is_empty(), !query_b.is_empty()),
    })
}

/// Scores the questions on all the cores, in their order.
fn score_all(questions: &[Question]) -> Result<Vec<Scored>, Box<dyn Error>> {
    let analyzers = Analyzers::new()?;
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
    let mut results: Vec<Option<Scored>> = (0..questions.len()).map(|_| None).collect();
    std::thread::scope(|scope| -> Result<(), Box<dyn Error>> {
        let handles: Vec<_> = (0..workers)
            .map(|worker| {
                let analyzers = analyzers.clone();
                scope.spawn(move || -> tantivy::Result<Vec<(usize, Scored)>> {
                    let mut scored = Vec::new();
                    for (i, question) in questions.iter().enumerate() {
                        if i % workers == worker {
                            scored.push((i, score_question(&analyzers, question)?));
                        }
                    }
                    Ok(scored)
                })
            })
            .collect();
        for handle in handles {
            let scored = handle.join().map_err(|_| "a worker panicked")??;
            for (i, question) in scored {
                results[i] = Some(question);
            }
        }
        Ok(())
    })?;
    Ok(results.into_iter().map(|result| result.unwrap()).collect())
}

/// Which pairs of words of the question the proximity counts.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    /// The two words of each pair A of the question: the dependency analysis of the question,
    /// and none of the candidate.
    Dependency,
    /// Each two adjacent tokens of the question in the field `text`: no dependency analysis.
    Adjacent,
}

impl Kind {
    /// The counts of the kind of a candidate.
    fn counts(self, f: &Features) -> &[f32; WINDOWS.len()] {
        match self {
            Kind::Dependency => &f.near_dependency,
            Kind::Adjacent => &f.near_adjacent,
        }
    }

    /// The name of the kind, for the output.
    fn name(self) -> &'static str {
        match self {
            Kind::Dependency => "dependency pairs of the question",
            Kind::Adjacent => "adjacent tokens",
        }
    }
}

/// A way to rank the candidates, with its weights for the pairs A and B.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    /// The words, plus a constant for each pair of words of the question that the candidate has
    /// within a window: the kind, the index of the window, and the constant.
    Near(Kind, usize, f32),
    /// [`Way::Constant`] and [`Way::Near`] together: the constants of the pairs A and B, then the
    /// kind, the index of the window, and the constant of the proximity.
    Both(f32, f32, Kind, usize, f32),
    /// The words, plus a constant for each different token of the question that the candidate
    /// has.
    Tokens(f32),
    /// [`Way::Tokens`] and [`Way::Constant`] together: the constant of the tokens, then those of
    /// the pairs A and B.
    TokensPairs(f32, f32, f32),
    /// [`Way::Tokens`] and [`Way::Near`] together: the constant of the tokens, then the kind, the
    /// index of the window, and the constant of the proximity.
    TokensNear(f32, Kind, usize, f32),
    /// [`Way::TokensNear`] and [`Way::Constant`] together: the constant of the tokens, the kind,
    /// the index of the window and the constant of the proximity, then the constants of the
    /// pairs A and B.
    All(f32, Kind, usize, f32, f32, f32),
    /// BM25 of the words.
    Words,
    /// The words, plus a constant for each pair A and each pair B.
    Constant(f32, f32),
    /// The words, plus the BM25 of the pairs A and B times a weight.
    Bm25(f32, f32),
    /// The words, times 1 plus a weight for each pair A and each pair B.
    Relative(f32, f32),
}

impl Way {
    /// The score of a candidate.
    fn score(self, f: &Features) -> f32 {
        match self {
            Way::Words => f.words,
            Way::Near(kind, w, c) => f.words + c * kind.counts(f)[w],
            Way::Both(a, b, kind, w, c) => {
                f.words + a * f.count_a + b * f.count_b + c * kind.counts(f)[w]
            }
            Way::Tokens(t) => f.words + t * f.tokens,
            Way::TokensPairs(t, a, b) => f.words + t * f.tokens + a * f.count_a + b * f.count_b,
            Way::TokensNear(t, kind, w, c) => f.words + t * f.tokens + c * kind.counts(f)[w],
            Way::All(t, kind, w, c, a, b) => {
                f.words + t * f.tokens + c * kind.counts(f)[w] + a * f.count_a + b * f.count_b
            }
            Way::Constant(a, b) => f.words + a * f.count_a + b * f.count_b,
            Way::Bm25(a, b) => f.words + a * f.bm25_a + b * f.bm25_b,
            Way::Relative(a, b) => f.words * (1.0 + a * f.count_a + b * f.count_b),
        }
    }

    /// The name of the way, for the output.
    fn name(self) -> &'static str {
        match self {
            Way::Words => "words alone",
            Way::Near(..) => "words + constant per near pair",
            Way::Both(..) => "words + constant per pair + constant per near pair",
            Way::Tokens(..) => "words + constant per token",
            Way::TokensPairs(..) => "words + constant per token + constant per pair",
            Way::TokensNear(..) => "words + constant per token + constant per near pair",
            Way::All(..) => "words + constant per token + constant per near pair + constant per pair",
            Way::Constant(..) => "words + constant per pair",
            Way::Bm25(..) => "words + weight × BM25 of the pairs",
            Way::Relative(..) => "words × (1 + weight per pair)",
        }
    }

    /// The weights of the way, for the output.
    fn weights(self) -> String {
        match self {
            Way::Words => "-".to_string(),
            Way::Near(kind, w, c) => {
                format!("{}, window {}, constant {c}", kind.name(), window_name(w))
            }
            Way::Both(a, b, kind, w, c) => format!(
                "A {a}, B {b}, {}, window {}, constant {c}",
                kind.name(),
                window_name(w)
            ),
            Way::Tokens(t) => format!("token {t}"),
            Way::TokensPairs(t, a, b) => format!("token {t}, A {a}, B {b}"),
            Way::TokensNear(t, kind, w, c) => format!(
                "token {t}, {}, window {}, constant {c}",
                kind.name(),
                window_name(w)
            ),
            Way::All(t, kind, w, c, a, b) => format!(
                "token {t}, {}, window {}, constant {c}, A {a}, B {b}",
                kind.name(),
                window_name(w)
            ),
            Way::Constant(a, b) | Way::Bm25(a, b) | Way::Relative(a, b) => {
                format!("A {a}, B {b}")
            }
        }
    }
}

/// The name of the window of index `w`, for the output.
fn window_name(w: usize) -> String {
    match WINDOWS[w] {
        u32::MAX => "any".to_string(),
        window => window.to_string(),
    }
}

/// The way of `ways` with the best mean nDCG@10 on `questions`, the first among equals.
fn best_of(questions: &[Scored], ways: impl Iterator<Item = Way>) -> (Way, f64) {
    let mut best = (Way::Words, f64::MIN);
    for way in ways {
        let value = mean(&ndcg_per_question(questions, way));
        if value > best.1 {
            best = (way, value);
        }
    }
    best
}

/// Prints the ways of the proximity and of the tokens, chosen on `dev`, with their nDCG@10 on
/// `test` and the p-values against the words alone, against `pairs` (the way [`Way::Constant`]
/// chosen on dev) and against another way, named in the last column.
fn print_additions(dev: &[Scored], test: &[Scored], pairs: Way) {
    let words = ndcg_per_question(test, Way::Words);
    let of_pairs = ndcg_per_question(test, pairs);
    println!(
        "| Way | Weights | nDCG@10 on dev | nDCG@10 on test | MRR@10 on test | p against the words alone | p against the pairs alone | p against the way without the last addition |"
    );
    println!("| --- | --- | --- | --- | --- | --- | --- | --- |");
    let row = |(way, dev_value): (Way, f64), other: Option<&[f64]>| {
        let ndcg = ndcg_per_question(test, way);
        let mrr: Vec<f64> = test.iter().map(|q| mrr_at_10(&ranked(q, way))).collect();
        let p = |other: &[f64]| format!("{:.4}", randomization_test(&ndcg, other, ROUNDS));
        println!(
            "| {} | {} | {dev_value:.4} | {:.4} | {:.4} | {} | {} | {} |",
            way.name(),
            way.weights(),
            mean(&ndcg),
            mean(&mrr),
            p(&words),
            p(&of_pairs),
            other.map_or("-".to_string(), p)
        );
        ndcg
    };
    let grid = || CONSTANTS.iter().copied();
    row((pairs, mean(&ndcg_per_question(dev, pairs))), None);
    for kind in [Kind::Dependency, Kind::Adjacent] {
        let near = best_of(
            dev,
            (0..WINDOWS.len()).flat_map(|w| grid().map(move |c| Way::Near(kind, w, c))),
        );
        let Way::Near(_, w, _) = near.0 else { unreachable!() };
        let of_near = row(near, None);
        row(
            best_of(
                dev,
                grid().flat_map(|a| {
                    grid().flat_map(move |b| grid().map(move |c| Way::Both(a, b, kind, w, c)))
                }),
            ),
            Some(&of_near),
        );
        for w in 0..WINDOWS.len() {
            let (way, dev_value) = best_of(dev, grid().map(|c| Way::Near(kind, w, c)));
            println!(
                "  window {}: {} dev {dev_value:.4} test {:.4}",
                window_name(w),
                way.weights(),
                mean(&ndcg_per_question(test, way))
            );
        }
    }
    let tokens = best_of(dev, grid().map(Way::Tokens));
    let Way::Tokens(t) = tokens.0 else { unreachable!() };
    let of_tokens = row(tokens, None);
    row(
        best_of(dev, grid().flat_map(|a| grid().map(move |b| Way::TokensPairs(t, a, b)))),
        Some(&of_tokens),
    );
    row(
        best_of(
            dev,
            grid().flat_map(|t| {
                grid().flat_map(move |a| grid().map(move |b| Way::TokensPairs(t, a, b)))
            }),
        ),
        Some(&of_tokens),
    );
    for kind in [Kind::Dependency, Kind::Adjacent] {
        let near = best_of(
            dev,
            grid().flat_map(|t| {
                (0..WINDOWS.len())
                    .flat_map(move |w| grid().map(move |c| Way::TokensNear(t, kind, w, c)))
            }),
        );
        let Way::TokensNear(t, _, w, c) = near.0 else { unreachable!() };
        let of_near = row(near, Some(&of_tokens));
        // The pairs on the tokens and the proximity, against the two without the pairs.
        let all = best_of(
            dev,
            grid().flat_map(|a| grid().map(move |b| Way::All(t, kind, w, c, a, b))),
        );
        let of_all = ndcg_per_question(test, all.0);
        println!(
            "  with the pairs: {} dev {:.4} test {:.4} p against the tokens and the proximity {:.4}",
            all.0.weights(),
            all.1,
            mean(&of_all),
            randomization_test(&of_all, &of_near, ROUNDS)
        );
        for w in 0..WINDOWS.len() {
            let (way, dev_value) = best_of(
                dev,
                grid().flat_map(|t| grid().map(move |c| Way::TokensNear(t, kind, w, c))),
            );
            println!(
                "  window {}: {} dev {dev_value:.4} test {:.4}",
                window_name(w),
                way.weights(),
                mean(&ndcg_per_question(test, way))
            );
        }
    }
}

/// Whether each candidate is relevant, in the order that `way` ranks them.
fn ranked(scored: &Scored, way: Way) -> Vec<bool> {
    let mut order: Vec<usize> = (0..scored.features.len()).collect();
    order.sort_by(|&i, &j| {
        let found = |k: usize| scored.features[k].words > 0.0;
        found(j)
            .cmp(&found(i))
            .then_with(|| {
                way.score(&scored.features[j])
                    .total_cmp(&way.score(&scored.features[i]))
            })
            .then_with(|| scored.ties[i].cmp(&scored.ties[j]))
    });
    order.into_iter().map(|i| scored.relevant[i]).collect()
}

/// nDCG@10 with binary gains: the DCG of the first ten, over that of an ideal order.
fn ndcg_at_10(ranked: &[bool]) -> f64 {
    let dcg = |relevant: &mut dyn Iterator<Item = bool>| -> f64 {
        relevant
            .take(10)
            .enumerate()
            .filter(|(_, relevant)| *relevant)
            .map(|(i, _)| 1.0 / ((i + 2) as f64).log2())
            .sum()
    };
    let total = ranked.iter().filter(|relevant| **relevant).count();
    let ideal = dcg(&mut (0..ranked.len()).map(|i| i < total));
    if ideal == 0.0 {
        return 0.0;
    }
    dcg(&mut ranked.iter().copied()) / ideal
}

/// MRR@10: one over the place of the first relevant candidate in the first ten, or 0.
fn mrr_at_10(ranked: &[bool]) -> f64 {
    ranked
        .iter()
        .take(10)
        .position(|relevant| *relevant)
        .map_or(0.0, |i| 1.0 / (i + 1) as f64)
}

/// The mean of `values`.
fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

/// The nDCG@10 of each question, ranked by `way`.
fn ndcg_per_question(questions: &[Scored], way: Way) -> Vec<f64> {
    questions
        .iter()
        .map(|q| ndcg_at_10(&ranked(q, way)))
        .collect()
}

/// SplitMix64, a small generator of pseudo-random numbers with a fixed seed, so that the
/// test gives the same p-value from run to run.
struct SplitMix64(u64);

impl SplitMix64 {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
}

/// The two-sided p-value of a paired randomization test of the mean of `a - b`: each
/// round flips the sign of each difference at random.
fn randomization_test(a: &[f64], b: &[f64], rounds: usize) -> f64 {
    let differences: Vec<f64> = a.iter().zip(b).map(|(x, y)| x - y).collect();
    let observed = mean(&differences).abs();
    let mut random = SplitMix64(0x5eed);
    let mut as_extreme = 0;
    for _ in 0..rounds {
        let sum: f64 = differences
            .iter()
            .map(|d| if random.next() & 1 == 0 { *d } else { -*d })
            .sum();
        if (sum / differences.len() as f64).abs() >= observed - 1e-12 {
            as_extreme += 1;
        }
    }
    (as_extreme + 1) as f64 / (rounds + 1) as f64
}

/// The way of the family of `make` whose weights give the best mean nDCG@10 on
/// `questions`, the first on the grid among equals.
fn best(questions: &[Scored], grid: &[f32], make: fn(f32, f32) -> Way) -> (Way, f64) {
    let mut best = (make(grid[0], grid[0]), f64::MIN);
    for &a in grid {
        for &b in grid {
            let way = make(a, b);
            let value = mean(&ndcg_per_question(questions, way));
            if value > best.1 {
                best = (way, value);
            }
        }
    }
    best
}

/// Prints the numbers of a split: questions, candidates, relevant candidates, and the
/// questions and candidates with pairs.
fn describe(name: &str, questions: &[Scored], seconds: f64) {
    let candidates: usize = questions.iter().map(|q| q.features.len()).sum();
    let relevant: usize = questions
        .iter()
        .map(|q| q.relevant.iter().filter(|r| **r).count())
        .sum();
    let with_a = questions.iter().filter(|q| q.has_pairs.0).count();
    let with_b = questions.iter().filter(|q| q.has_pairs.1).count();
    let matching = |pick: fn(&Features) -> f32| -> usize {
        questions
            .iter()
            .flat_map(|q| q.features.iter())
            .filter(|f| pick(f) > 0.0)
            .count()
    };
    println!(
        "{name}: {} questions, {candidates} candidates, {relevant} relevant, analyzed in {seconds:.0} s",
        questions.len()
    );
    println!(
        "  questions with a pair A: {with_a}, with a pair B: {with_b}; candidates with a pair A of their question: {}, with a pair B: {}",
        matching(|f| f.count_a),
        matching(|f| f.count_b)
    );
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 3 {
        return Err("usage: lindera-tantivy-eval <dev.parquet> <test.parquet>".into());
    }
    let mut splits = Vec::new();
    for (name, path) in [("dev", &args[1]), ("test", &args[2])] {
        let questions = read_questions(Path::new(path))?;
        let start = Instant::now();
        let scored = score_all(&questions)?;
        describe(name, &scored, start.elapsed().as_secs_f64());
        splits.push(scored);
    }
    let (dev, test) = (&splits[0], &splits[1]);

    let chosen = [
        (Way::Words, mean(&ndcg_per_question(dev, Way::Words))),
        best(dev, &CONSTANTS, Way::Constant),
        best(dev, &BM25_WEIGHTS, Way::Bm25),
        best(dev, &RELATIVE_WEIGHTS, Way::Relative),
    ];
    let baseline = ndcg_per_question(test, Way::Words);

    println!();
    println!(
        "| Way | Weights | nDCG@10 on dev | nDCG@10 on test | MRR@10 on test | p against the words alone |"
    );
    println!("| --- | --- | --- | --- | --- | --- |");
    let rows = chosen
        .iter()
        .map(|&(way, dev_value)| (way, Some(dev_value)))
        .chain([(EXAMPLE, None)]);
    for (way, dev_value) in rows {
        let ndcg = ndcg_per_question(test, way);
        let mrr: Vec<f64> = test.iter().map(|q| mrr_at_10(&ranked(q, way))).collect();
        let p = if way == Way::Words {
            "-".to_string()
        } else {
            format!("{:.4}", randomization_test(&ndcg, &baseline, ROUNDS))
        };
        let dev_value = dev_value.map_or("-".to_string(), |v| format!("{v:.4}"));
        let name = if way == EXAMPLE && dev_value == "-" {
            format!("{} (the example)", way.name())
        } else {
            way.name().to_string()
        };
        println!(
            "| {name} | {} | {dev_value} | {:.4} | {:.4} | {p} |",
            way.weights(),
            mean(&ndcg),
            mean(&mrr)
        );
    }
    println!();
    println!("The additions:");
    print_additions(dev, test, best(dev, &CONSTANTS, Way::Constant).0);
    Ok(())
}
