//! Trains the chunker and the parser of lindera-dependency on a training file,
//! with the defaults of the released IPADIC model, and writes what they
//! learned through the public API, for `verify_training.py` to compute the
//! formulas of the article from, with code of its own.
//!
//!     verify-training <train.lattice> <output directory>
//!
//! The chunker: `chunker_texts.tsv` has, for every text the training reads
//! (each sentence, and the texts made from it), one line per word with the
//! answer (B or I), the label the model gives, and the feature strings; a
//! blank line ends a text. `chunker_weights.tsv` has the two weights of each
//! feature string, and `chunker_transitions.tsv` the nine transitions.
//!
//! The parser, with the hashed table of the pairs (the released model) and
//! with a weight for each pair: `parser_<name>_instances.tsv` has one line
//! per training decision with the answer (+1 or -1), the score of the model
//! and the feature strings; `parser_<name>_features.tsv` the weight of each
//! feature; `parser_hashed_pairs.f32` the table of the pairs, as
//! little-endian `f32`; `parser_<name>_summary.tsv` the bias and the sums of
//! the squares of the weights.
//!
//! The texts of the chunker are made here as `train_raw` of the crate makes
//! them (the words without spaces, cut where the schema cuts sentences, and
//! the two texts made from a sentence): that part is rewritten, not called,
//! because it is private.

use std::collections::BTreeSet;
use std::error::Error;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;

use lindera_dependency::chunker::{self, Chunker, Label};
use lindera_dependency::lattice::{self, LatticeMorpheme};
use lindera_dependency::morpheme::is_space;
use lindera_dependency::parser::{self, Classifier, PairWeights, Pairs};
use lindera_dependency::{Schema, Sentence};

fn letter(begin: bool) -> char {
    if begin { 'B' } else { 'I' }
}

fn chunker_part(sentences: &[Sentence<LatticeMorpheme>], out: &Path) -> Result<(), Box<dyn Error>> {
    let options = chunker::TrainOptions::default();
    let trained = chunker::train(sentences, &options)?;
    eprintln!(
        "chunker: iterations {}, converged {}, feature strings {}, weights {}",
        trained.iterations,
        trained.converged,
        trained.model.feature_count(),
        trained.model.weight_count()
    );
    let schema = Schema::ipadic();
    let chunker = Chunker::new(trained.model.clone());

    let mut texts = BufWriter::new(File::create(out.join("chunker_texts.tsv"))?);
    let mut strings = BTreeSet::new();
    let mut count = 0usize;
    for sentence in sentences {
        if sentence.morphemes.is_empty() {
            continue;
        }
        let mut starts = vec![false; sentence.morphemes.len()];
        for bunsetsu in &sentence.bunsetsu {
            starts[bunsetsu.morphemes.start] = true;
        }
        let words: Vec<usize> = (0..sentence.morphemes.len())
            .filter(|&index| !is_space(&sentence.morphemes[index]))
            .collect();
        if words.is_empty() {
            continue;
        }
        let mut gold = Vec::with_capacity(words.len());
        let mut next = 0;
        for &word in &words {
            gold.push(starts[next..=word].contains(&true));
            next = word + 1;
        }
        let kept: Vec<&LatticeMorpheme> = words.iter().map(|&index| &sentence.morphemes[index]).collect();

        let mut cuts = schema.sentence_starts(&kept);
        cuts.push(kept.len());
        let mut from = 0;
        for to in cuts {
            let part = &kept[from..to];
            let mut labels = gold[from..to].to_vec();
            labels[0] = true;
            from = to;

            let mut ends = vec![part.len()];
            if part.len() > 1 && schema.is_period(&part[part.len() - 1]) {
                ends.push(part.len() - 1);
            }
            let begins: Vec<usize> = (0..labels.len()).filter(|&index| index == 0 || labels[index]).collect();
            for number in 1..begins.len().saturating_sub(1) {
                let bunsetsu = &part[begins[number]..begins[number + 1]];
                let mut end = bunsetsu.len();
                while end > 0 && schema.is_particle(bunsetsu, end - 1) {
                    end -= 1;
                }
                if end == 0 || end == bunsetsu.len() {
                    continue;
                }
                ends.push(begins[number] + end);
                break;
            }

            for end in ends {
                let features = chunker.features(&part[..end]);
                let predicted = chunker.labels(&features);
                for (position, strings_here) in features.iter().enumerate() {
                    write!(texts, "{}\t{}", letter(labels[position]), letter(predicted[position] == Label::Begin))?;
                    for string in strings_here {
                        write!(texts, "\t{string}")?;
                        strings.insert(string.clone());
                    }
                    writeln!(texts)?;
                }
                writeln!(texts)?;
                count += 1;
            }
        }
    }
    texts.flush()?;

    let mut weights = BufWriter::new(File::create(out.join("chunker_weights.tsv"))?);
    for string in &strings {
        let [begin, inside] = trained.model.feature(string).unwrap_or([0.0, 0.0]);
        writeln!(weights, "{string}\t{begin:?}\t{inside:?}")?;
    }
    weights.flush()?;
    let mut transitions = BufWriter::new(File::create(out.join("chunker_transitions.tsv"))?);
    for from in 0..3 {
        for to in 0..3 {
            writeln!(transitions, "{from}\t{to}\t{:?}", trained.model.transition(from, to))?;
        }
    }
    transitions.flush()?;
    eprintln!("chunker: texts {count}, feature strings of the texts {}", strings.len());
    Ok(())
}

fn parser_part(sentences: &[Sentence<LatticeMorpheme>], out: &Path, name: &str, pairs: Pairs) -> Result<(), Box<dyn Error>> {
    let options = parser::TrainOptions {
        pairs,
        ..parser::TrainOptions::default()
    };
    let trained = parser::train(sentences, &options)?;
    let model = &trained.model;
    eprintln!(
        "parser {name}: sentences {}, instances {}, passes {}, converged {}, updates {}, features {}, unit {:?}",
        trained.sentences,
        trained.instances,
        trained.passes,
        trained.converged,
        trained.updates,
        model.feature_count(),
        model.unit()
    );

    let mut instances = BufWriter::new(File::create(out.join(format!("parser_{name}_instances.tsv")))?);
    let mut names = BTreeSet::new();
    for sentence in sentences {
        for instance in parser::instances(&options.schema, &options.features, sentence)? {
            let mut ids: Vec<u32> = instance.features.iter().filter_map(|feature| model.id(feature)).collect();
            ids.sort_unstable();
            ids.dedup();
            let score = model.score(&ids);
            write!(instances, "{}\t{score:?}", if instance.label { "+1" } else { "-1" })?;
            for feature in &instance.features {
                write!(instances, "\t{feature}")?;
                names.insert(feature.clone());
            }
            writeln!(instances)?;
        }
    }
    instances.flush()?;

    // The weight of a feature: the score of a decision that has it alone, less the bias.
    let bias = model.score(&[]);
    let mut features = BufWriter::new(File::create(out.join(format!("parser_{name}_features.tsv")))?);
    let mut feature_squares = 0.0f64;
    for feature in &names {
        let weight = model.id(feature).map_or(0.0, |id| model.score(&[id]) - bias);
        feature_squares += weight * weight;
        writeln!(features, "{feature}\t{weight:?}")?;
    }
    features.flush()?;

    let (pair_squares, pair_weights) = match model.pairs() {
        PairWeights::Exact(pairs) => (
            pairs.iter().map(|(_, weight)| f64::from(*weight) * f64::from(*weight)).sum::<f64>(),
            pairs.len(),
        ),
        PairWeights::Hashed { weights, .. } => {
            let mut bytes = Vec::with_capacity(weights.len() * 4);
            for weight in weights {
                bytes.extend_from_slice(&weight.to_le_bytes());
            }
            fs::write(out.join(format!("parser_{name}_pairs.f32")), bytes)?;
            (
                weights.iter().map(|weight| f64::from(*weight) * f64::from(*weight)).sum::<f64>(),
                weights.iter().filter(|weight| **weight != 0.0).count(),
            )
        }
    };
    let mut summary = File::create(out.join(format!("parser_{name}_summary.tsv")))?;
    writeln!(summary, "bias\t{bias:?}")?;
    writeln!(summary, "bias_of_the_model\t{:?}", model.bias())?;
    writeln!(summary, "unit\t{:?}", model.unit())?;
    writeln!(summary, "feature_squares\t{feature_squares:?}")?;
    writeln!(summary, "pair_squares\t{pair_squares:?}")?;
    writeln!(summary, "pair_weights\t{pair_weights}")?;
    writeln!(summary, "instances\t{}", trained.instances)?;
    writeln!(summary, "passes\t{}", trained.passes)?;
    writeln!(summary, "updates\t{}", trained.updates)?;
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().collect();
    let out = Path::new(&arguments[2]);
    fs::create_dir_all(out)?;
    let sentences = lattice::parse(&fs::read_to_string(&arguments[1])?)?;
    eprintln!("sentences: {}", sentences.len());
    chunker_part(&sentences, out)?;
    parser_part(&sentences, out, "hashed", Pairs::Hashed { bits: 22 })?;
    parser_part(&sentences, out, "exact", Pairs::Exact { min_support: 1 })?;
    Ok(())
}
