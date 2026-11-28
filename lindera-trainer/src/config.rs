use std::collections::{BTreeMap, HashMap};
use std::io::{BufReader, Read};
use std::path::Path;
use std::sync::Arc;

use anyhow::Result;

use super::feature_extractor::FeatureExtractor;
use super::feature_rewriter::DictionaryRewriter;
use super::lexicon_csv::read_lexicon_rows;
use lindera_dictionary::builder::character_definition::CharacterDefinitionBuilderOptions;
use lindera_dictionary::dictionary::Dictionary;
use lindera_dictionary::dictionary::character_definition::{
    CategoryId, CharacterDefinition, LookupTable,
};
use lindera_dictionary::dictionary::connection_cost_matrix::ConnectionCostMatrix;
use lindera_dictionary::dictionary::metadata::Metadata;
use lindera_dictionary::dictionary::prefix_dictionary::PrefixDictionary;
use lindera_dictionary::dictionary::unknown_dictionary::{
    UnknownDictionary, check_unknown_word_categories, parse_unk,
};
use lindera_dictionary::viterbi::{LexType, WordEntry, WordId};

/// Configuration for training.
pub struct TrainerConfig {
    pub(crate) dict: Dictionary,
    /// Default category of every code point: the first category of the last
    /// `char.def` line that covers it (MeCab's `default_type`), the `%t`
    /// value of a seed row. Since #1111 the character definition in `dict`
    /// lists the same category first for every code point, so the two
    /// agree; this table is the builder's direct record of it.
    pub(crate) default_categories: LookupTable<CategoryId>,
    pub(crate) surfaces: Vec<String>,
    /// Feature strings for each entry (parallel to surfaces)
    pub(crate) features: Vec<String>,
    /// User lexicon entries for additional vocabulary
    pub(crate) user_lexicon: HashMap<String, String>,
    pub(crate) feature_extractor: FeatureExtractor,
    pub(crate) dictionary_rewriter: DictionaryRewriter,
    /// Cost factor for converting CRF weights to i16 costs (MeCab's cost-factor)
    pub(crate) cost_factor: i32,
    /// Metadata from which encoding and schema information is derived
    pub(crate) metadata: Metadata,
    /// The `unk.def` entries in file order, as `(category, feature string)`
    /// pairs: every entry line, several per category included (#1110). The
    /// index of an entry is its unknown-word entry id in
    /// `dict.unknown_dictionary`, which is built from the same lines, and
    /// the order of its CRF label and of its exported `unk.def` line.
    ///
    /// A `Vec` rather than a map keyed by category, which kept only the last
    /// line of a category. It is cloned into
    /// `SerializableModel::unk_entries`, and a `Vec` serializes in its own
    /// order, so `model.dat` stays byte-reproducible (#974).
    pub(crate) unk_entries: Vec<(String, String)>,
    /// The cost column of `unk.def` by category name; a category with
    /// several entries keeps the cost of its last one. Only
    /// `Model::get_unknown_word_cost` reads it.
    pub(crate) unk_costs: HashMap<String, i32>,
    /// Raw content of the character definition file (char.def)
    /// Preserved from training input for export
    pub(crate) char_def_content: String,
    /// Raw content of the feature definition file (feature.def)
    /// Preserved from training input for export
    pub(crate) feature_def_content: String,
    /// Raw content of the rewrite rule definition file (rewrite.def)
    /// Preserved from training input for export
    pub(crate) rewrite_def_content: String,
}

impl TrainerConfig {
    /// Access system lexicon for morphological analysis
    pub fn system_lexicon(&self) -> &PrefixDictionary {
        self.dict.prefix_dictionary.as_ref()
    }

    /// Access dictionary (for compatibility)
    pub fn dict(&self) -> &Dictionary {
        &self.dict
    }

    /// Access unknown word handler for out-of-vocabulary processing
    pub fn unk_handler(
        &self,
    ) -> &lindera_dictionary::dictionary::unknown_dictionary::UnknownDictionary {
        &self.dict.unknown_dictionary
    }

    /// Returns the default category of a character, the value of the `%t`
    /// feature.
    ///
    /// # Arguments
    ///
    /// * `c` - The character, usually the first character of a surface.
    ///
    /// # Returns
    ///
    /// The id of the first category of the last `char.def` line that covers
    /// `c` (MeCab's `default_type`), the id of `DEFAULT` when no line covers
    /// it, or `None` when no line covers it and `char.def` does not use
    /// `DEFAULT`.
    pub(crate) fn default_category(&self, c: char) -> Option<u32> {
        self.default_categories
            .eval(c as u32)
            .first()
            .map(|category_id| category_id.0 as u32)
    }

    /// Returns the `%t` value of a word: the default category of the first
    /// character of its surface.
    ///
    /// A seed row and a user lexicon entry get theirs from here, so that an
    /// entry whose first character is in the same category as a seed row's
    /// gets the same `%t` features.
    ///
    /// # Arguments
    ///
    /// * `surface` - The surface of the word.
    ///
    /// # Returns
    ///
    /// The default category of the first character (see
    /// [`default_category`](Self::default_category)), or 0 (`DEFAULT`) when
    /// the surface is empty or the character has none.
    pub(crate) fn surface_category(&self, surface: &str) -> u32 {
        surface
            .chars()
            .next()
            .and_then(|first_char| self.default_category(first_char))
            .unwrap_or(0)
    }
}

impl TrainerConfig {
    /// Creates a new trainer configuration from readers.
    ///
    /// The seed lexicon is read as `lindera dictionary build` reads `lex.csv`: as CSV
    /// records, so a field may be quoted (mecab-ko-dic's `","` surface), and
    /// a line that starts with `#` is a row, not a comment (UniDic's `#`
    /// surface). Blank lines and records with fewer than five fields are
    /// skipped. The feature of a row is the text after its fourth field
    /// separator, as written. The rows keep their order, which gives their
    /// labels their ids (#1170).
    ///
    /// # Arguments
    ///
    /// * `lexicon_rdr` - Reader for the seed lexicon file (lex.csv)
    /// * `char_prop_rdr` - Reader for the character property file (char.def)
    /// * `unk_handler_rdr` - Reader for the unknown word file (unk.def)
    /// * `feature_templates_rdr` - Reader for the feature templates file (feature.def)
    /// * `rewrite_rules_rdr` - Reader for the rewrite rules file (rewrite.def)
    ///
    /// # Returns
    ///
    /// The configuration, or an error when a file cannot be read or parsed,
    /// such as a seed lexicon with a quoted field that spans lines. As in
    /// `mecab-dict-index` and `lindera dictionary build`, `char.def` and `unk.def` are
    /// checked against each other (#1195): a `char.def` range line that
    /// names a category not defined on an earlier line, a category defined
    /// twice, an `unk.def` line whose category `char.def` does not define and
    /// a `char.def` category without an `unk.def` line are errors. An
    /// `unk.def` line is named by its line in the file, comment and empty
    /// lines counted.
    pub fn from_readers<R1, R2, R3, R4, R5>(
        lexicon_rdr: R1,
        char_prop_rdr: R2,
        unk_handler_rdr: R3,
        feature_templates_rdr: R4,
        rewrite_rules_rdr: R5,
    ) -> Result<Self>
    where
        R1: Read,
        R2: Read,
        R3: Read,
        R4: Read,
        R5: Read,
    {
        // Parse lexicon to extract surfaces and features
        let mut surfaces = Vec::new();
        let mut features = Vec::new();
        let mut lexicon_content = String::new();
        {
            let mut lexicon_reader = BufReader::new(lexicon_rdr);
            std::io::Read::read_to_string(&mut lexicon_reader, &mut lexicon_content)?;
        }

        // Accept any dictionary format with at least 5 columns
        // Format: surface,left_id,right_id,cost,feature1,feature2,...
        // - IPADIC:    13 columns (pos + 8 feature fields)
        // - UniDic:    21+ columns (pos + 16+ feature fields)
        // - ko-dic:    8 columns (pos + 3 feature fields)
        // - CC-CEDICT: 8 columns (pos + 3 feature fields)
        // The rows are CSV records, read as `lindera dictionary build` reads `lex.csv`,
        // and their order gives the seed labels their ids (#1170).
        for row in read_lexicon_rows(&lexicon_content, "seed lexicon")? {
            surfaces.push(row.surface);
            features.push(row.feature);
        }

        // Create feature extractor from templates
        let mut feature_content = String::new();
        {
            let mut template_reader = BufReader::new(feature_templates_rdr);
            std::io::Read::read_to_string(&mut template_reader, &mut feature_content)?;
        }

        // Parse templates into unigram and bigram categories
        let mut unigram_templates = Vec::new();
        let mut bigram_templates = Vec::new();

        for line in feature_content.lines() {
            if line.trim().is_empty() || line.starts_with('#') {
                continue;
            }
            // Parse template format: MeCab-compatible feature.def
            // UNIGRAM U00:%F[0]  or  UNIGRAM:%F[0]
            // BIGRAM B00:%L[0]/%R[0]  or  BIGRAM:%L[0]/%R[0]
            if let Some(rest) = line.strip_prefix("UNIGRAM") {
                // Extract the template part after optional label (e.g., "U00:")
                let rest = rest.trim_start().trim_start_matches(':').trim_start();
                let template = if let Some(idx) = rest.find('%') {
                    &rest[idx..]
                } else {
                    rest
                };
                unigram_templates.push(template.to_string());
            } else if let Some(rest) = line.strip_prefix("BIGRAM") {
                // Extract the template part after optional label (e.g., "B00:")
                let rest = rest.trim_start().trim_start_matches(':').trim_start();
                let template = if let Some(idx) = rest.find('%') {
                    &rest[idx..]
                } else {
                    rest
                };
                if let Some((left, right)) = template.split_once('/') {
                    bigram_templates.push((left.to_string(), right.to_string()));
                }
            } else {
                // Default unigram template (bare template without prefix)
                unigram_templates.push(line.to_string());
            }
        }

        // Create feature extractor with parsed templates
        let feature_extractor =
            FeatureExtractor::from_templates(&unigram_templates, &bigram_templates);

        // Read rewrite rules content
        let mut rewrite_def_content = String::new();
        {
            let mut rewrite_reader = BufReader::new(rewrite_rules_rdr);
            std::io::Read::read_to_string(&mut rewrite_reader, &mut rewrite_def_content)?;
        }

        // Create dictionary rewriter with 3-section support
        let dictionary_rewriter =
            DictionaryRewriter::from_reader(std::io::Cursor::new(rewrite_def_content.as_bytes()))?;

        // Parse unk.def into its entries, in file order
        let mut unk_content = String::new();
        {
            let mut unk_reader = BufReader::new(unk_handler_rdr);
            std::io::Read::read_to_string(&mut unk_reader, &mut unk_content)?;
        }

        let mut unk_entries = Vec::new();
        let mut unk_costs = HashMap::new();
        // The entry lines alone, for the unknown-word dictionary: the
        // dictionary builder's `parse_unk` reads every line as an entry, and
        // must number the entries as `unk_entries` does.
        let mut unk_entry_lines = String::new();
        // The 1-based line in the file of each entry line, for the errors
        // of the category check below.
        let mut unk_line_numbers = Vec::new();
        for (index, line) in unk_content.lines().enumerate() {
            if line.trim().is_empty() || line.starts_with('#') {
                continue;
            }
            let parts: Vec<&str> = line.split(',').collect();
            // Format: category,left_id,right_id,cost,feature1,feature2,...
            // A shorter line is a format error, as in MeCab and `lindera
            // dictionary build`; skipping it would silently drop an unknown-word entry.
            if parts.len() < 5 {
                return Err(anyhow::anyhow!(
                    "unk.def line {}: expected at least 5 fields (category, left id, \
                     right id, cost, feature), got {}",
                    index + 1,
                    parts.len()
                ));
            }
            // The numbers are checked here as `parse_unk` checks them, so
            // that the error names the line in the file: `parse_unk` reads
            // the entry lines alone and would count those (#1175).
            for (column, value) in [("left id", parts[1]), ("right id", parts[2])] {
                value.parse::<u32>().map_err(|err| {
                    anyhow::anyhow!(
                        "unk.def line {}: invalid {column} `{value}`: {err}",
                        index + 1
                    )
                })?;
            }
            let cost = parts[3].parse::<i32>().map_err(|err| {
                anyhow::anyhow!(
                    "unk.def line {}: invalid cost `{}`: {err}",
                    index + 1,
                    parts[3]
                )
            })?;
            let category = parts[0].to_string();
            let features = parts[4..].join(",");
            unk_entries.push((category.clone(), features));
            unk_entry_lines.push_str(line);
            unk_entry_lines.push('\n');
            unk_line_numbers.push(index + 1);
            unk_costs.insert(category, cost);
        }

        // Read character properties content
        let mut char_def_content = String::new();
        {
            let mut char_prop_reader = BufReader::new(char_prop_rdr);
            std::io::Read::read_to_string(&mut char_prop_reader, &mut char_def_content)?;
        }

        // Build dictionary from readers (need to re-create readers from content strings)
        use std::io::Cursor;
        let (dict, default_categories) = Self::build_dictionary_from_readers(
            &surfaces,
            Cursor::new(char_def_content.as_bytes()),
            Cursor::new(unk_entry_lines.as_bytes()),
        )?;

        // Check the unk.def categories against the char.def ones, as
        // `lindera dictionary build` does with the exported files (#1195), so that a
        // mismatch fails before training rather than after it.
        check_unknown_word_categories(
            "unk.def",
            dict.character_definition.categories(),
            unk_line_numbers
                .iter()
                .copied()
                .zip(unk_entry_lines.lines()),
        )
        .map_err(|err| anyhow::anyhow!("failed to check unk.def: {err}"))?;

        Ok(Self {
            dict,
            default_categories,
            surfaces,
            features,
            user_lexicon: HashMap::new(), // Initialize empty user lexicon
            feature_extractor,
            dictionary_rewriter,
            cost_factor: 700,              // MeCab default cost-factor
            metadata: Metadata::default(), // Use default metadata for backward compatibility
            unk_entries,
            unk_costs,
            char_def_content,
            feature_def_content: feature_content,
            rewrite_def_content,
        })
    }

    /// Get the surfaces extracted from the lexicon
    pub fn surfaces(&self) -> &[String] {
        &self.surfaces
    }

    /// Returns the feature strings of the seed rows, as the seed lexicon
    /// writes them, in row order: the feature of the row whose surface is
    /// `surfaces()[i]` is `features()[i]`, rows with the same surface
    /// included.
    ///
    /// # Returns
    ///
    /// The feature strings.
    pub fn features(&self) -> &[String] {
        &self.features
    }

    /// Get the user lexicon mapping.
    ///
    /// This map only feeds [`TrainerConfig::get_features`]; dictionary export
    /// reads the user entries loaded via `Model::read_user_lexicon` instead
    /// (#981).
    ///
    /// # Returns
    ///
    /// The surface-to-features map.
    pub fn user_lexicon(&self) -> &HashMap<String, String> {
        &self.user_lexicon
    }

    /// Add user lexicon entry (user dictionary support).
    ///
    /// # Arguments
    ///
    /// * `surface` - Surface form of the entry.
    /// * `features` - Comma-joined feature string of the entry.
    #[deprecated(
        since = "5.3.0",
        note = "this map only feeds TrainerConfig::get_features; dictionary \
                export reads user entries loaded via Model::read_user_lexicon"
    )]
    pub fn add_user_lexicon_entry(&mut self, surface: String, features: String) {
        self.user_lexicon.insert(surface, features);
    }

    /// Returns the feature string of a surface form: the user lexicon's
    /// first, then that of the last seed row with the surface.
    ///
    /// The seed rows are not indexed by surface, to save their memory in
    /// training (#1286), so a lookup scans them from the end.
    ///
    /// # Arguments
    ///
    /// * `surface` - The surface form.
    ///
    /// # Returns
    ///
    /// The feature string, or `None` if neither has the surface.
    pub fn get_features(&self, surface: &str) -> Option<String> {
        self.user_lexicon.get(surface).cloned().or_else(|| {
            self.surfaces
                .iter()
                .rposition(|row_surface| row_surface == surface)
                .and_then(|row| self.features.get(row).cloned())
        })
    }

    /// Load user lexicon from CSV content.
    ///
    /// The content is read as the seed lexicon is (see
    /// [`TrainerConfig::from_readers`]): as CSV records, with no comment
    /// lines, and with the feature kept as written (#1170).
    ///
    /// # Arguments
    ///
    /// * `content` - User lexicon CSV content.
    ///
    /// # Returns
    ///
    /// `Ok(())`; records with fewer than five fields are skipped. An error
    /// when a quoted field spans lines.
    #[deprecated(
        since = "5.3.0",
        note = "this map only feeds TrainerConfig::get_features; dictionary \
                export reads user entries loaded via Model::read_user_lexicon"
    )]
    pub fn load_user_lexicon_from_content(&mut self, content: &str) -> Result<()> {
        for row in read_lexicon_rows(content, "user lexicon")? {
            self.user_lexicon.insert(row.surface, row.feature);
        }
        Ok(())
    }

    /// Creates a new trainer configuration from file paths.
    pub fn from_paths(
        lexicon_path: &Path,
        char_prop_path: &Path,
        unk_handler_path: &Path,
        feature_templates_path: &Path,
        rewrite_rules_path: &Path,
    ) -> Result<Self> {
        use std::fs::File;

        Self::from_readers(
            File::open(lexicon_path)?,
            File::open(char_prop_path)?,
            File::open(unk_handler_path)?,
            File::open(feature_templates_path)?,
            File::open(rewrite_rules_path)?,
        )
    }

    /// Get the metadata
    pub fn metadata(&self) -> &Metadata {
        &self.metadata
    }

    /// Builds a dictionary from raw file contents.
    ///
    /// # Arguments
    ///
    /// * `surfaces` - The seed surfaces, one per kept lexicon row, in row
    ///   order (see [`Self::build_prefix_dict_from_surfaces`]).
    /// * `char_prop_rdr` - Reader for the character property file (char.def).
    /// * `unk_handler_rdr` - Reader for the entry lines of the unknown word
    ///   file (unk.def), without comment or blank lines.
    ///
    /// # Returns
    ///
    /// The minimal dictionary used during training, and the default category
    /// table built from the same `char.def`.
    fn build_dictionary_from_readers<R2, R3>(
        surfaces: &[String],
        char_prop_rdr: R2,
        unk_handler_rdr: R3,
    ) -> Result<(Dictionary, LookupTable<CategoryId>)>
    where
        R2: Read,
        R3: Read,
    {
        // Read character properties
        let mut char_prop_content = String::new();
        let mut char_prop_reader = BufReader::new(char_prop_rdr);
        std::io::Read::read_to_string(&mut char_prop_reader, &mut char_prop_content)?;

        // Read unknown word definitions
        let mut unk_content = String::new();
        let mut unk_reader = BufReader::new(unk_handler_rdr);
        std::io::Read::read_to_string(&mut unk_reader, &mut unk_content)?;

        // Build character definition
        let (char_def, default_categories) = Self::build_char_def_from_content(&char_prop_content)?;

        // Build unknown dictionary
        let unknown_dict = Self::build_unknown_dict_from_content(&unk_content, &char_def)?;

        // Build prefix dictionary (lexicon)
        let prefix_dict = Self::build_prefix_dict_from_surfaces(surfaces)?;

        // Create minimal connection cost matrix
        let conn_matrix = Self::create_minimal_connection_matrix()?;

        let dict = Dictionary {
            prefix_dictionary: Arc::new(prefix_dict),
            connection_cost_matrix: Arc::new(conn_matrix),
            character_definition: Arc::new(char_def),
            unknown_dictionary: Arc::new(unknown_dict),
            metadata: Arc::new(Metadata::default()),
        };
        Ok((dict, default_categories))
    }

    /// Reads `char.def` with the dictionary builder, so training sees the
    /// same character categories as the dictionary built from the exported
    /// files.
    ///
    /// # Arguments
    ///
    /// * `content` - The text of `char.def`.
    ///
    /// # Returns
    ///
    /// The character definition, and the table of default categories (MeCab's
    /// `default_type` of every code point) used for the `%t` feature.
    fn build_char_def_from_content(
        content: &str,
    ) -> Result<(CharacterDefinition, LookupTable<CategoryId>)> {
        let mut builder = CharacterDefinitionBuilderOptions::default().builder();
        let char_def = builder
            .build_from_str(content)
            .map_err(|err| anyhow::anyhow!("failed to parse char.def: {err}"))?;
        Ok((char_def, builder.build_default_category_table()))
    }

    /// Reads `unk.def` with the dictionary builder's parser, so training
    /// sees the unknown-word entries of the dictionary built from the
    /// exported files: every entry of a category, in file order, under the
    /// category's id (#1110).
    ///
    /// # Arguments
    ///
    /// * `content` - The entry lines of `unk.def`, without comment or blank
    ///   lines: `parse_unk` reads every line as an entry.
    /// * `char_def` - The character definition whose categories the entries
    ///   are grouped by.
    ///
    /// # Returns
    ///
    /// The unknown-word dictionary; entry `i` is the `i`-th line of
    /// `content`. Its costs and context ids are the input's, which training
    /// does not read.
    fn build_unknown_dict_from_content(
        content: &str,
        char_def: &CharacterDefinition,
    ) -> Result<UnknownDictionary> {
        parse_unk(char_def.categories(), content, None)
            .map_err(|err| anyhow::anyhow!("failed to parse unk.def: {err}"))
    }

    /// Builds the training lexicon: a prefix dictionary over the seed
    /// surfaces whose word id is the entry's index in `surfaces` (#1164).
    ///
    /// `Trainer::build_lattice` turns a match into the CRF label
    /// `word_id + 1`, the label `Trainer::new` created for the same seed row,
    /// so the ids must follow `surfaces` exactly, rows that share a surface
    /// included (they become several entries of one key, in row order). A
    /// surface the trie cannot store (empty, or containing NUL) is left out:
    /// its row keeps its label but never becomes a candidate.
    ///
    /// # Arguments
    ///
    /// * `surfaces` - The seed surfaces, one per kept lexicon row, in row
    ///   order.
    ///
    /// # Returns
    ///
    /// The prefix dictionary. Its entries carry no cost and no context ids,
    /// which training does not read.
    fn build_prefix_dict_from_surfaces(surfaces: &[String]) -> Result<PrefixDictionary> {
        let mut word_entry_map: BTreeMap<String, Vec<WordEntry>> = BTreeMap::new();
        for (index, surface) in surfaces.iter().enumerate() {
            if surface.is_empty() || surface.contains('\0') {
                continue;
            }
            let word_id = u32::try_from(index)
                .map_err(|_| anyhow::anyhow!("the seed lexicon has more than u32::MAX rows"))?;
            word_entry_map
                .entry(surface.clone())
                .or_default()
                .push(WordEntry::new(
                    WordId::new(LexType::System, word_id),
                    0,
                    0,
                    0,
                ));
        }
        PrefixDictionary::from_word_entry_map(&word_entry_map)
            .map_err(|err| anyhow::anyhow!("failed to build the training lexicon: {err}"))
    }

    fn create_minimal_connection_matrix() -> Result<ConnectionCostMatrix> {
        // Create minimal 6x6 connection matrix for the basic categories
        let matrix_size = 6u16;
        let mut matrix_data = vec![0u8; 4]; // Header: forward_size(2) + backward_size(2)

        // Write matrix dimensions
        matrix_data[0..2].copy_from_slice(&matrix_size.to_le_bytes());
        matrix_data[2..4].copy_from_slice(&matrix_size.to_le_bytes());

        // Add connection costs (all zero for simplicity)
        let cost_data_size = (matrix_size as usize) * (matrix_size as usize) * 2; // 2 bytes per cost
        matrix_data.extend(vec![0u8; cost_data_size]);

        Ok(ConnectionCostMatrix::load(matrix_data)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn test_ipadic_format_13_columns() {
        // IPADIC format: 13 columns
        let seed_csv = "東京,0,0,5000,名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トーキョー\n\
                        行く,1,1,4000,動詞,自立,*,*,五段・カ行促音便,基本形,行く,イク,イク\n";
        let char_def = "DEFAULT 0 1 0\nHIRAGANA 1 1 0\n0x3042..0x3096 HIRAGANA\n";
        let unk_def = "DEFAULT,0,0,1500,名詞,一般,*,*,*,*,*,*,*\n\
                       HIRAGANA,0,0,1500,名詞,一般,*,*,*,*,*,*,*\n";
        let feature_def = "UNIGRAM:%F[0]\nUNIGRAM:%F[1]\n";
        let rewrite_def = "*\tUNK\n";

        let config = TrainerConfig::from_readers(
            Cursor::new(seed_csv),
            Cursor::new(char_def),
            Cursor::new(unk_def),
            Cursor::new(feature_def),
            Cursor::new(rewrite_def),
        )
        .unwrap();

        assert_eq!(config.surfaces().len(), 2);
        assert!(config.surfaces().contains(&"東京".to_string()));
        assert!(config.surfaces().contains(&"行く".to_string()));

        // Verify features are correctly extracted (9 fields after surface,left_id,right_id,cost)
        let tokyo_features = config.get_features("東京").unwrap();
        assert_eq!(
            tokyo_features,
            "名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トーキョー"
        );
    }

    /// The seed rows are CSV records: mecab-ko-dic's quoted `","` surface is
    /// `,`, and UniDic's `#` row is a row, not a comment. The surfaces, and
    /// so the labels, follow the seed rows in order (#1170).
    #[test]
    fn seed_rows_with_quoted_and_hash_surfaces_keep_their_order() {
        let seed_csv = "東京,0,0,0,名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トーキョー\n\
                        \",\",0,0,0,記号,読点,*,*,*,*,*,*,*\n\
                        #,0,0,0,記号,一般,*,*,*,*,#,#,#\n\
                        中国,0,0,0,名詞,固有名詞,地域,国,*,*,中国,チュウゴク,チューゴク\n";
        let char_def = "DEFAULT 0 1 0\n";
        let unk_def = "DEFAULT,0,0,1500,名詞,一般,*,*,*,*,*,*,*\n";
        let feature_def = "UNIGRAM:%F[0]\n";
        let rewrite_def = "*\tUNK\n";

        let config = TrainerConfig::from_readers(
            Cursor::new(seed_csv),
            Cursor::new(char_def),
            Cursor::new(unk_def),
            Cursor::new(feature_def),
            Cursor::new(rewrite_def),
        )
        .unwrap();

        assert_eq!(config.surfaces(), ["東京", ",", "#", "中国"]);
        assert_eq!(config.features[1], "記号,読点,*,*,*,*,*,*,*");
        assert_eq!(config.features[2], "記号,一般,*,*,*,*,#,#,#");
        assert_eq!(
            config.get_features(","),
            Some("記号,読点,*,*,*,*,*,*,*".to_string())
        );
    }

    /// A quoted field that is never closed, as in a `lex.csv` exported before
    /// #1170 (`",1,1,0,0,記号,...`), is an error instead of swallowing the
    /// rows after it.
    #[test]
    fn seed_row_with_an_unclosed_quote_is_an_error() {
        let seed_csv = "東京,0,0,0,名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トーキョー\n\
                        \",1,1,0,0,記号,読点,*,*,*,*,*,*,*\n\
                        中国,0,0,0,名詞,固有名詞,地域,国,*,*,中国,チュウゴク,チューゴク\n";

        let err = match TrainerConfig::from_readers(
            Cursor::new(seed_csv),
            Cursor::new("DEFAULT 0 1 0\n"),
            Cursor::new("DEFAULT,0,0,1500,名詞,一般,*,*,*,*,*,*,*\n"),
            Cursor::new("UNIGRAM:%F[0]\n"),
            Cursor::new("*\tUNK\n"),
        ) {
            Ok(_) => panic!("an unclosed quote must be an error"),
            Err(err) => err.to_string(),
        };
        assert!(
            err.contains("seed lexicon line 2: a quoted field spans lines"),
            "{err}"
        );
    }

    /// The deprecated user lexicon reader reads the rows as CSV records too.
    #[test]
    #[allow(deprecated)]
    fn deprecated_user_lexicon_reader_reads_csv_records() {
        let mut config = TrainerConfig::from_readers(
            Cursor::new("東京,0,0,0,名詞\n"),
            Cursor::new("DEFAULT 0 1 0\n"),
            Cursor::new("DEFAULT,0,0,1500,名詞,一般,*,*,*,*,*,*,*\n"),
            Cursor::new("UNIGRAM:%F[0]\n"),
            Cursor::new("*\tUNK\n"),
        )
        .unwrap();

        config
            .load_user_lexicon_from_content("\",\",0,0,0,記号,読点\n#,0,0,0,記号,一般\n")
            .unwrap();

        assert_eq!(config.get_features(","), Some("記号,読点".to_string()));
        assert_eq!(config.get_features("#"), Some("記号,一般".to_string()));
    }

    #[test]
    fn test_ko_dic_format_8_columns() {
        // ko-dic format: 8 columns
        let seed_csv = "한국,0,0,5000,NNG,Korea,F,han-guk\n\
                        안녕,1,1,4000,NNG,hello,F,an-nyeong\n";
        let char_def = "DEFAULT 0 1 0\nHANGUL 1 1 0\n0xAC00..0xD7A3 HANGUL\n";
        let unk_def = "DEFAULT,0,0,1500,NNG,unknown,F,*\nHANGUL,0,0,1500,NNG,unknown,F,*\n";
        let feature_def = "UNIGRAM:%F[0]\n";
        let rewrite_def = "*\tUNK\n";

        let config = TrainerConfig::from_readers(
            Cursor::new(seed_csv),
            Cursor::new(char_def),
            Cursor::new(unk_def),
            Cursor::new(feature_def),
            Cursor::new(rewrite_def),
        )
        .unwrap();

        assert_eq!(config.surfaces().len(), 2);
        assert!(config.surfaces().contains(&"한국".to_string()));
        assert!(config.surfaces().contains(&"안녕".to_string()));

        // Verify features (4 fields after surface,left_id,right_id,cost)
        let korea_features = config.get_features("한국").unwrap();
        assert_eq!(korea_features, "NNG,Korea,F,han-guk");
    }

    #[test]
    fn test_cc_cedict_format_8_columns() {
        // CC-CEDICT format: 8 columns
        let seed_csv = "中国,0,0,5000,n,China,*,zhong1guo2\n\
                        你好,1,1,4000,x,hello,*,ni3hao3\n";
        let char_def = "DEFAULT 0 1 0\nHANZI 1 1 0\n0x4E00..0x9FFF HANZI\n";
        let unk_def = "DEFAULT,0,0,1500,n,unknown,*,*\nHANZI,0,0,1500,n,unknown,*,*\n";
        let feature_def = "UNIGRAM:%F[0]\n";
        let rewrite_def = "*\tUNK\n";

        let config = TrainerConfig::from_readers(
            Cursor::new(seed_csv),
            Cursor::new(char_def),
            Cursor::new(unk_def),
            Cursor::new(feature_def),
            Cursor::new(rewrite_def),
        )
        .unwrap();

        assert_eq!(config.surfaces().len(), 2);
        assert!(config.surfaces().contains(&"中国".to_string()));
        assert!(config.surfaces().contains(&"你好".to_string()));

        // Verify features (4 fields after surface,left_id,right_id,cost)
        let china_features = config.get_features("中国").unwrap();
        assert_eq!(china_features, "n,China,*,zhong1guo2");
    }

    #[test]
    fn test_unidic_format_21_columns() {
        // UniDic format: 21 columns (simplified example)
        let seed_csv = "東京,0,0,5000,名詞,固有名詞,地名,一般,*,*,トウキョウ,東京,東京,東京,東京,東京,トウキョウ,トーキョー,東京,東京,1\n";
        let char_def = "DEFAULT 0 1 0\nKANJI 0 0 2\n0x4E00..0x9FFF KANJI\n";
        let unk_def = "DEFAULT,0,0,1500,名詞,普通名詞,一般,*,*,*,*,*,*,*,*,*,*,*,*,*,*\n\
                       KANJI,0,0,1500,名詞,普通名詞,一般,*,*,*,*,*,*,*,*,*,*,*,*,*,*\n";
        let feature_def = "UNIGRAM:%F[0]\nUNIGRAM:%F[1]\n";
        let rewrite_def = "*\tUNK\n";

        let config = TrainerConfig::from_readers(
            Cursor::new(seed_csv),
            Cursor::new(char_def),
            Cursor::new(unk_def),
            Cursor::new(feature_def),
            Cursor::new(rewrite_def),
        )
        .unwrap();

        assert_eq!(config.surfaces().len(), 1);
        assert!(config.surfaces().contains(&"東京".to_string()));

        // Verify features (17 fields after surface,left_id,right_id,cost)
        let tokyo_features = config.get_features("東京").unwrap();
        assert_eq!(
            tokyo_features,
            "名詞,固有名詞,地名,一般,*,*,トウキョウ,東京,東京,東京,東京,東京,トウキョウ,トーキョー,東京,東京,1"
        );
    }

    #[test]
    fn test_mixed_column_counts() {
        // Test that we can handle files with varying column counts
        let seed_csv = "東京,0,0,5000,名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トーキョー\n\
                        한국,1,1,4000,NNG,Korea,F,han-guk\n\
                        中国,2,2,3000,n,China,*,zhong1guo2\n";
        let char_def = "DEFAULT 0 1 0\n";
        let unk_def = "DEFAULT,0,0,1500,*,*,*,*\n";
        let feature_def = "UNIGRAM:%F[0]\n";
        let rewrite_def = "*\tUNK\n";

        let config = TrainerConfig::from_readers(
            Cursor::new(seed_csv),
            Cursor::new(char_def),
            Cursor::new(unk_def),
            Cursor::new(feature_def),
            Cursor::new(rewrite_def),
        )
        .unwrap();

        assert_eq!(config.surfaces().len(), 3);

        // Each row has different number of feature fields, all should be accepted
        assert_eq!(
            config.get_features("東京").unwrap(),
            "名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トーキョー"
        );
        assert_eq!(config.get_features("한국").unwrap(), "NNG,Korea,F,han-guk");
        assert_eq!(config.get_features("中国").unwrap(), "n,China,*,zhong1guo2");
    }

    /// `features()` follows the seed rows one for one, rows with the same
    /// surface included, and `get_features` returns the last such row's
    /// feature unless the user lexicon has the surface, as when the rows were
    /// kept in a map by surface (#1286).
    #[test]
    #[allow(deprecated)]
    fn features_follow_the_rows_and_the_last_row_of_a_surface_wins() {
        let seed_csv = "橋,0,0,0,名詞,一般,*,*,*,*,橋,ハシ,ハシ\n\
                        箸,0,0,0,名詞,一般,*,*,*,*,箸,ハシ,ハシ\n\
                        橋,0,0,0,名詞,固有名詞,地域,一般,*,*,橋,ハシ,ハシ\n";
        let mut config = TrainerConfig::from_readers(
            Cursor::new(seed_csv),
            Cursor::new("DEFAULT 0 1 0\n"),
            Cursor::new("DEFAULT,0,0,1500,名詞,一般,*,*,*,*,*,*,*\n"),
            Cursor::new("UNIGRAM:%F[0]\n"),
            Cursor::new("*\tUNK\n"),
        )
        .unwrap();

        assert_eq!(config.surfaces(), ["橋", "箸", "橋"]);
        assert_eq!(
            config.features(),
            [
                "名詞,一般,*,*,*,*,橋,ハシ,ハシ",
                "名詞,一般,*,*,*,*,箸,ハシ,ハシ",
                "名詞,固有名詞,地域,一般,*,*,橋,ハシ,ハシ",
            ]
        );
        assert_eq!(
            config.get_features("橋").as_deref(),
            Some("名詞,固有名詞,地域,一般,*,*,橋,ハシ,ハシ")
        );
        assert_eq!(config.get_features("端"), None);

        config.add_user_lexicon_entry("橋".to_string(), "名詞,サ変接続".to_string());
        assert_eq!(config.get_features("橋").as_deref(), Some("名詞,サ変接続"));
    }

    #[test]
    fn test_trainer_config_creation() {
        // Test that TrainerConfig can be created with minimal valid data
        let lexicon_data = "外国,0,0,5000,名詞,一般,*,*,*,*,外国,ガイコク,ガイコク\n人,1,1,5000,名詞,接尾,一般,*,*,*,人,ジン,ジン\n";
        let char_data = "# char.def placeholder\n";
        let unk_data = "# unk.def placeholder\n";
        let feature_data = "UNIGRAM:%F[0]\nLEFT:%L[0]\nRIGHT:%R[0]\n";
        let rewrite_data = "# rewrite.def placeholder\n";

        let result = TrainerConfig::from_readers(
            Cursor::new(lexicon_data.as_bytes()),
            Cursor::new(char_data.as_bytes()),
            Cursor::new(unk_data.as_bytes()),
            Cursor::new(feature_data.as_bytes()),
            Cursor::new(rewrite_data.as_bytes()),
        );

        // Config creation should now succeed with the fixed implementation
        assert!(result.is_ok());
        let config = result.unwrap();
        // Verify that surfaces were extracted correctly using the getter
        assert_eq!(config.surfaces().len(), 2);
        assert!(config.surfaces().contains(&"外国".to_string()));
        assert!(config.surfaces().contains(&"人".to_string()));
    }

    #[test]
    fn test_unk_entries_ipadic() {
        // Test that unk_entries are correctly extracted for IPADIC format
        let lexicon_data = "東京,0,0,5000,名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トーキョー\n";
        let char_data = "DEFAULT 0 1 0\nHIRAGANA 1 1 0\n";
        let unk_data = "DEFAULT,0,0,1500,名詞,一般,*,*,*,*,*,*,*\nHIRAGANA,1,1,2000,名詞,代名詞,一般,*,*,*,*,*,*\n";
        let feature_data = "UNIGRAM:%F[0]\n";
        let rewrite_data = "*\tUNK\n";

        let config = TrainerConfig::from_readers(
            Cursor::new(lexicon_data),
            Cursor::new(char_data),
            Cursor::new(unk_data),
            Cursor::new(feature_data),
            Cursor::new(rewrite_data),
        )
        .unwrap();

        // Verify unk_entries extracted correctly
        assert_eq!(
            config.unk_entries,
            vec![
                ("DEFAULT".to_string(), "名詞,一般,*,*,*,*,*,*,*".to_string()),
                (
                    "HIRAGANA".to_string(),
                    "名詞,代名詞,一般,*,*,*,*,*,*".to_string()
                ),
            ]
        );
    }

    #[test]
    fn test_unk_entries_ko_dic() {
        // Test that unk_entries work for Korean dictionary format
        let lexicon_data = "한국,0,0,5000,NNG,Korea,F,han-guk\n";
        let char_data = "DEFAULT 0 1 0\n";
        let unk_data = "DEFAULT,0,0,1500,NNG,unknown,F,*\n";
        let feature_data = "UNIGRAM:%F[0]\n";
        let rewrite_data = "*\tUNK\n";

        let config = TrainerConfig::from_readers(
            Cursor::new(lexicon_data),
            Cursor::new(char_data),
            Cursor::new(unk_data),
            Cursor::new(feature_data),
            Cursor::new(rewrite_data),
        )
        .unwrap();

        assert_eq!(
            config.unk_entries,
            vec![("DEFAULT".to_string(), "NNG,unknown,F,*".to_string())]
        );
    }

    #[test]
    fn test_unk_entries_cc_cedict() {
        // Test that unk_entries work for Chinese dictionary format
        let lexicon_data = "中国,0,0,5000,n,China,*,zhong1guo2\n";
        let char_data = "DEFAULT 0 1 0\n";
        let unk_data = "DEFAULT,0,0,1500,n,unknown,*,*\n";
        let feature_data = "UNIGRAM:%F[0]\n";
        let rewrite_data = "*\tUNK\n";

        let config = TrainerConfig::from_readers(
            Cursor::new(lexicon_data),
            Cursor::new(char_data),
            Cursor::new(unk_data),
            Cursor::new(feature_data),
            Cursor::new(rewrite_data),
        )
        .unwrap();

        assert_eq!(
            config.unk_entries,
            vec![("DEFAULT".to_string(), "n,unknown,*,*".to_string())]
        );
    }

    /// #1110: every `unk.def` line is an entry, several per category and in
    /// file order (here not the `char.def` order), and the unknown-word
    /// dictionary numbers them the same way. Comment and blank lines
    /// (`resources/training/unk.def` starts with a comment) and a line
    /// without features are not entries; `parse_unk` would read the first
    /// two as malformed entries.
    #[test]
    fn test_unk_def_line_without_a_feature_is_an_error() {
        // MeCab and `lindera dictionary build` reject such a line; training must not
        // silently drop the entry.
        let result = TrainerConfig::from_readers(
            Cursor::new("東京,0,0,5000,名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トーキョー\n"),
            Cursor::new("DEFAULT 0 1 0\nALPHA 1 1 0\n0x0041..0x005A ALPHA\n"),
            Cursor::new("DEFAULT,1,1,0,名詞,一般,*,*,*,*,*\nALPHA,1,1,0\n"),
            Cursor::new("UNIGRAM:%F[0]\n"),
            Cursor::new("*\tUNK\n"),
        );
        let message = match result {
            Ok(_) => panic!("a four-field unk.def line was accepted"),
            Err(err) => err.to_string(),
        };
        assert!(message.contains("unk.def line 2"), "{message}");
    }

    /// #1175: a context id or a cost that is not a number is an error naming
    /// the line in the file, counting the comment line before it, not the
    /// entry number that `parse_unk` would report.
    #[test]
    fn test_unk_def_number_that_does_not_parse_names_the_line_in_the_file() {
        for (line, column) in [
            ("ALPHA,x,1,0,名詞,一般,*,*,*,*,*", "left id `x`"),
            ("ALPHA,1,-1,0,名詞,一般,*,*,*,*,*", "right id `-1`"),
            ("ALPHA,1,1,1.5,名詞,一般,*,*,*,*,*", "cost `1.5`"),
        ] {
            let result = TrainerConfig::from_readers(
                Cursor::new(
                    "東京,0,0,5000,名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トーキョー\n",
                ),
                Cursor::new("DEFAULT 0 1 0\nALPHA 1 1 0\n0x0041..0x005A ALPHA\n"),
                Cursor::new(format!(
                    "# entries\nDEFAULT,1,1,0,名詞,一般,*,*,*,*,*\n{line}\n"
                )),
                Cursor::new("UNIGRAM:%F[0]\n"),
                Cursor::new("*\tUNK\n"),
            );
            let message = match result {
                Ok(_) => panic!("unk.def line was accepted: {line:?}"),
                Err(err) => err.to_string(),
            };
            assert!(
                message.contains(&format!("unk.def line 3: invalid {column}")),
                "{line:?}: {message}"
            );
        }
    }

    #[test]
    fn test_unk_entries_keep_every_line_in_file_order() {
        let config = TrainerConfig::from_readers(
            Cursor::new("東京,0,0,5000,名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トーキョー\n"),
            Cursor::new(
                "DEFAULT 0 1 0\nKANJI 0 0 2\nALPHA 1 1 0\n\
                 0x4E00..0x9FFF KANJI\n0x0041..0x005A ALPHA\n",
            ),
            Cursor::new(
                "# Unknown word definitions\n\
                 ALPHA,1,1,0,名詞,固有名詞,一般,*,*,*,*\n\
                 \n\
                 DEFAULT,1,1,0,名詞,一般,*,*,*,*,*\n\
                 KANJI,2,2,0,名詞,一般,*,*,*,*,*\n\
                 KANJI,3,3,0,名詞,固有名詞,人名,一般,*,*,*\n",
            ),
            Cursor::new("UNIGRAM:%F[0]\n"),
            Cursor::new("*\tUNK\n"),
        )
        .unwrap();

        assert_eq!(
            config.unk_entries,
            vec![
                (
                    "ALPHA".to_string(),
                    "名詞,固有名詞,一般,*,*,*,*".to_string()
                ),
                ("DEFAULT".to_string(), "名詞,一般,*,*,*,*,*".to_string()),
                ("KANJI".to_string(), "名詞,一般,*,*,*,*,*".to_string()),
                (
                    "KANJI".to_string(),
                    "名詞,固有名詞,人名,一般,*,*,*".to_string()
                ),
            ]
        );
        let char_def = config.dict.character_definition.as_ref();
        let unknown = config.dict.unknown_dictionary.as_ref();
        let ids = |name: &str| match char_def.category_id_by_name(name) {
            Some(id) => unknown.lookup_word_ids(id).to_vec(),
            None => panic!("no category {name}"),
        };
        assert_eq!(ids("DEFAULT"), vec![1]);
        assert_eq!(ids("KANJI"), vec![2, 3]);
        assert_eq!(ids("ALPHA"), vec![0]);
        for (id, (_, feature)) in config.unk_entries.iter().enumerate() {
            assert_eq!(
                unknown
                    .word_details(id as u32)
                    .map(|fields| fields.join(",")),
                Some(feature.clone()),
                "entry {id}"
            );
        }
    }

    /// A configuration with `char_data` as its `char.def` and one `unk.def`
    /// line for each category it defines, as every category needs one
    /// (#1195).
    fn config_with_char_def(char_data: &str) -> TrainerConfig {
        let unk_def: String = char_data
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with("0x"))
            .filter_map(|line| line.split_whitespace().next())
            .map(|category| format!("{category},0,0,1500,名詞,一般,*,*,*,*,*,*,*\n"))
            .collect();
        TrainerConfig::from_readers(
            Cursor::new("一,0,0,5000,名詞,数,*,*,*,*,一,イチ,イチ\n"),
            Cursor::new(char_data),
            Cursor::new(unk_def),
            Cursor::new("UNIGRAM:%F[0]\n"),
            Cursor::new("*\tUNK\n"),
        )
        .unwrap()
    }

    #[test]
    fn test_default_category_follows_mecab() {
        // IPADIC-style char.def: the trainer reads it with the dictionary
        // builder, so single-code-point and overlapping lines count and the
        // last line wins (#1095). %t uses the first category of that line,
        // MeCab's default_type.
        let config = config_with_char_def(
            "DEFAULT 0 1 0\n\
             SPACE 0 1 0\n\
             KANJI 0 0 2\n\
             SYMBOL 1 1 0\n\
             ALPHA 1 1 0\n\
             KANJINUMERIC 1 1 0\n\
             0x0020 SPACE\n\
             0x00D0 SPACE\n\
             0x00C0..0x00FF ALPHA\n\
             0x3005 KANJI\n\
             0x4E00..0x9FA5 KANJI\n\
             0x4E00 KANJINUMERIC KANJI\n\
             0x3000..0x303F SYMBOL\n",
        );
        let char_def = config.dict.character_definition.as_ref();
        let id = |name: &str| char_def.category_id_by_name(name).map(|id| id.0 as u32);

        assert_eq!(config.default_category('一'), id("KANJINUMERIC"));
        assert_eq!(config.default_category('丁'), id("KANJI"));
        assert_eq!(config.default_category(' '), id("SPACE"));
        assert_eq!(config.default_category('Ð'), id("ALPHA"));
        assert_eq!(config.default_category('々'), id("SYMBOL"));
        assert_eq!(config.default_category('a'), id("DEFAULT"));
    }

    #[test]
    fn test_default_category_without_default_category() {
        let config = config_with_char_def("HIRAGANA 1 1 0\n0x3042..0x3096 HIRAGANA\n");

        assert_eq!(config.default_category('あ'), Some(0));
        assert_eq!(config.default_category('a'), None);
    }

    /// #1195: `char.def` and `unk.def` are checked as `lindera dictionary build`
    /// checks them, so that a mismatch fails before training instead of in
    /// the build of the exported files: an undefined category on a range
    /// line used to panic in training, a category without an `unk.def` line
    /// left its characters without unknown words, and an `unk.def` line of
    /// an undefined category was exported. An `unk.def` line is named by its
    /// line in the file, with the comment and empty lines that the trainer
    /// skips.
    #[test]
    fn test_from_readers_checks_char_def_against_unk_def() {
        let char_def = "DEFAULT 0 1 0\nHIRAGANA 1 1 0\n0x3042..0x3096 HIRAGANA\n";
        let unk_def = "DEFAULT,0,0,1500,名詞,一般,*,*,*,*,*,*,*\n\
                       HIRAGANA,0,0,1500,名詞,一般,*,*,*,*,*,*,*\n";
        for (char_def, unk_def, message) in [
            (
                format!("{char_def}0x3041 FOO\n"),
                unk_def.to_string(),
                "char.def: line 4: category FOO is not defined",
            ),
            (
                char_def.to_string(),
                "DEFAULT,0,0,1500,名詞,一般,*,*,*,*,*,*,*\n".to_string(),
                "unk.def: no line for category HIRAGANA, which char.def defines",
            ),
            (
                char_def.to_string(),
                format!("# unknown words\n\n{unk_def}FOO,0,0,1500,名詞,一般,*,*,*,*,*,*,*\n"),
                "unk.def: line 5: category FOO is not defined in char.def",
            ),
        ] {
            let result = TrainerConfig::from_readers(
                Cursor::new("これ,0,0,1000,連体詞,*,*,*,*,*,これ,コレ,コレ\n"),
                Cursor::new(char_def.as_str()),
                Cursor::new(unk_def.as_str()),
                Cursor::new("UNIGRAM:%F[0]\n"),
                Cursor::new("*\tUNK\n"),
            );
            let err = match result {
                Ok(_) => panic!("accepted: {char_def:?}, {unk_def:?}"),
                Err(err) => err.to_string(),
            };
            assert!(err.contains(message), "{err}");
        }
    }
}
