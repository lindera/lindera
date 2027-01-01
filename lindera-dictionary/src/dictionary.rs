pub mod character_definition;
pub mod connection_cost_matrix;
pub mod context_id_map;
pub mod lexicon_format;
pub mod metadata;
pub mod prefix_dictionary;
pub mod schema;
pub mod unknown_dictionary;

use std::path::Path;
use std::sync::Arc;

use byteorder::{ByteOrder, LittleEndian};
use once_cell::sync::Lazy;
use rkyv::{Archive, Deserialize as RkyvDeserialize, Serialize as RkyvSerialize};
use serde::{Deserialize, Serialize};

use crate::LinderaResult;
use crate::builder::connection_cost_matrix::MatrixSize;
use crate::dictionary::character_definition::CharacterDefinition;
use crate::dictionary::connection_cost_matrix::ConnectionCostMatrix;
use crate::dictionary::context_id_map::ContextIdMap;
use crate::dictionary::metadata::Metadata;
use crate::dictionary::prefix_dictionary::{PrefixDictionary, UserPrefixDictionary};
use crate::dictionary::unknown_dictionary::UnknownDictionary;
use crate::error::LinderaErrorKind;
#[cfg(feature = "mmap")]
use crate::util::mmap_file;
use crate::util::{Data, JoinedDetails, detail_field_count, read_file};
use crate::viterbi::WordEntry;

/// The single field the unknown-word sentinel consists of.
///
/// Kept as a constant so [`UNK`] and [`DetailFields::unk`] cannot drift apart.
const UNK_FIELD: &str = "UNK";

pub static UNK: Lazy<Vec<&str>> = Lazy::new(|| vec![UNK_FIELD]);

/// The detail fields of one dictionary entry, borrowed from the dictionary's
/// own bytes.
///
/// Yielding borrows rather than a `Vec` is what lets a caller materialize an
/// entry's details in a single allocation: the fields are handed out straight
/// from the packed record, with no intermediate collection (#966). The
/// iterator is [`ExactSizeIterator`], so a caller can size its buffer exactly
/// before consuming anything.
///
/// Obtained from [`Dictionary::word_details_iter`],
/// [`Dictionary::unknown_word_details_iter`],
/// [`UserDictionary::word_details_iter`], or
/// [`UnknownDictionary::word_details_iter`].
pub struct DetailFields<'a> {
    /// The fields not yet yielded, still joined with NUL.
    rest: &'a str,
    /// How many fields `rest` has yet to yield, for `ExactSizeIterator`.
    remaining: usize,
}

impl<'a> DetailFields<'a> {
    /// Builds the field list of a validated NUL-joined blob.
    ///
    /// # Arguments
    ///
    /// * `joined` - The entry's joined fields, already UTF-8 validated.
    ///
    /// # Returns
    ///
    /// The fields in schema order; always at least one, since an empty blob
    /// splits into a single empty field.
    #[inline]
    fn from_joined(joined: &'a str) -> Self {
        Self::from_joined_with_count(joined, detail_field_count(joined.as_bytes()))
    }

    /// Builds the field list of a validated NUL-joined blob whose field
    /// count is already known.
    ///
    /// # Arguments
    ///
    /// * `joined` - The entry's joined fields, already UTF-8 validated.
    /// * `count` - The number of fields `joined` splits into.
    ///
    /// # Returns
    ///
    /// The fields in schema order.
    #[inline]
    fn from_joined_with_count(joined: &'a str, count: usize) -> Self {
        Self {
            rest: joined,
            remaining: count,
        }
    }

    /// The unknown-word sentinel: a single `"UNK"` field.
    ///
    /// This is what every accessor falls back to for a malformed entry. It is
    /// built by splitting the sentinel itself, so the fallback runs through
    /// the same machinery as a real entry instead of needing its own variant.
    ///
    /// # Returns
    ///
    /// A one-field iterator yielding `"UNK"`.
    #[inline]
    pub fn unk() -> Self {
        Self::from_joined(UNK_FIELD)
    }

    /// An entry with no fields at all.
    ///
    /// Distinct from [`DetailFields::unk`]: this is what
    /// [`Dictionary::word_details_iter`] yields for an out-of-range word id,
    /// where the allocating accessor has always returned an empty vector.
    ///
    /// # Returns
    ///
    /// An iterator that yields nothing.
    #[inline]
    pub fn empty() -> Self {
        Self {
            rest: "",
            remaining: 0,
        }
    }
}

impl<'a> Iterator for DetailFields<'a> {
    type Item = &'a str;

    /// Yields the next detail field.
    ///
    /// # Returns
    ///
    /// The next field in schema order, or `None` once all are consumed.
    #[inline]
    fn next(&mut self) -> Option<&'a str> {
        if self.remaining == 0 {
            return None;
        }
        self.remaining -= 1;
        // The NUL is searched for here rather than kept in a `str::Split`:
        // a `Split` carries its needle in its state, and a caller that gets
        // the iterator from a function that is not inlined, as
        // `Token::details_iter` does, no longer sees that the needle is one
        // byte, so every field went through a `memcmp` call. A needle
        // written in `next` is a constant wherever `next` runs (#1399).
        match self.rest.split_once('\0') {
            Some((field, rest)) => {
                self.rest = rest;
                Some(field)
            }
            None => Some(std::mem::take(&mut self.rest)),
        }
    }

    /// Reports the exact number of fields left, so collecting into a `Vec`
    /// reserves in one shot.
    ///
    /// # Returns
    ///
    /// `(remaining, Some(remaining))`.
    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl ExactSizeIterator for DetailFields<'_> {}

/// Turns what a packed dictionary found for a word id into its fields.
///
/// Shared by [`Dictionary`] and [`UserDictionary`], whose storage layout is
/// identical and whose only behavioural difference is what a word id with no
/// slot in the index yields.
///
/// # Arguments
///
/// * `found` - The lookup's result, from the dictionary's `joined_details`.
/// * `missing` - Builds the fallback for a word id with no slot in the index.
///
/// # Returns
///
/// The entry's fields; `missing()` when the id has no slot, and
/// [`DetailFields::unk`] when the entry itself is malformed.
#[inline]
fn packed_details_iter<'a>(
    found: JoinedDetails<'a>,
    missing: fn() -> DetailFields<'a>,
) -> DetailFields<'a> {
    // A malformed entry always falls back to the sentinel in both
    // dictionaries; only a word id with no slot at all is subject to
    // `missing`.
    match found {
        JoinedDetails::NoSlot => missing(),
        JoinedDetails::Malformed => DetailFields::unk(),
        JoinedDetails::Fields(joined, count) => DetailFields::from_joined_with_count(joined, count),
    }
}

/// `prefix_dictionary` and `connection_cost_matrix` are `Arc`-wrapped so that
/// `Dictionary::clone()` is O(1) regardless of load method (embedded, mmap,
/// or plain filesystem read) -- these two components dominate a dictionary's
/// memory footprint (tens to hundreds of MB), and nothing in this codebase
/// mutates them after construction.
#[derive(Clone)]
pub struct Dictionary {
    pub prefix_dictionary: Arc<PrefixDictionary>,
    pub connection_cost_matrix: Arc<ConnectionCostMatrix>,
    pub character_definition: Arc<CharacterDefinition>,
    pub unknown_dictionary: Arc<UnknownDictionary>,
    pub metadata: Arc<Metadata>,
}

impl Dictionary {
    /// Retrieve the detail fields (POS, etc.) for an unknown word entry.
    ///
    /// # Arguments
    ///
    /// * `word_id` - The unknown-word entry id.
    ///
    /// # Returns
    ///
    /// A freshly allocated vector of the entry's fields, or the [`UNK`]
    /// sentinel when the id is out of range or the entry is malformed. Prefer
    /// [`Dictionary::unknown_word_details_iter`] on per-token paths, which
    /// yields the same fields without allocating.
    pub fn unknown_word_details(&self, word_id: usize) -> Vec<&str> {
        self.unknown_word_details_iter(word_id).collect()
    }

    /// Yields the detail fields of an unknown-word entry, borrowed from the
    /// dictionary's own bytes.
    ///
    /// # Arguments
    ///
    /// * `word_id` - The unknown-word entry id.
    ///
    /// # Returns
    ///
    /// The entry's fields, or the [`UNK`] sentinel when the id is out of
    /// range or the entry is malformed -- the fallback
    /// [`Dictionary::unknown_word_details`] has always applied.
    #[inline]
    pub fn unknown_word_details_iter<'a>(&'a self, word_id: usize) -> DetailFields<'a> {
        self.unknown_dictionary
            .word_details_iter(word_id as u32)
            .unwrap_or_else(DetailFields::unk)
    }

    /// Retrieve the detail fields (POS, etc.) for a system dictionary entry.
    ///
    /// # Arguments
    ///
    /// * `word_id` - The system word id.
    ///
    /// # Returns
    ///
    /// A freshly allocated vector of the entry's fields; empty when `word_id`
    /// is out of range, and the [`UNK`] sentinel when the entry is malformed.
    /// Prefer [`Dictionary::word_details_iter`] on per-token paths, which
    /// yields the same fields without allocating.
    pub fn word_details(&self, word_id: usize) -> Vec<&str> {
        self.word_details_iter(word_id).collect()
    }

    /// Yields the detail fields of a system dictionary entry, borrowed from
    /// the dictionary's own bytes.
    ///
    /// # Arguments
    ///
    /// * `word_id` - The system word id.
    ///
    /// # Returns
    ///
    /// The entry's fields; [`DetailFields::empty`] when `word_id` is out of
    /// range, and [`DetailFields::unk`] when the entry is malformed. Those
    /// two fallbacks differ, and both are what
    /// [`Dictionary::word_details`] has always returned.
    #[inline]
    pub fn word_details_iter<'a>(&'a self, word_id: usize) -> DetailFields<'a> {
        packed_details_iter(
            self.prefix_dictionary.joined_details(word_id),
            DetailFields::empty,
        )
    }

    /// Load dictionary from a directory containing dictionary files.
    ///
    /// When the `mmap` feature is compiled in, the connection-cost matrix
    /// and word list are routed through memory-mapped reads by default
    /// (#879); use [`Dictionary::load_from_path_with_options`] with
    /// `use_mmap = false` to force eager reads.
    pub fn load_from_path(dict_path: &Path) -> LinderaResult<Self> {
        Self::load_from_path_with_options(dict_path, cfg!(feature = "mmap"))
    }

    /// Load dictionary from a directory with options
    ///
    /// `use_mmap` (when the `mmap` feature is enabled) routes
    /// `connection_cost_matrix` and `prefix_dictionary` through memory-mapped
    /// reads instead of plain file reads. What that buys differs per
    /// component:
    ///
    /// - `ConnectionCostMatrix` reads its costs **in place**, with no copy and
    ///   no anonymous memory: `matrix.mtx` already stores the values in the
    ///   layout it reads, as little-endian bytes at any address. Loading it
    ///   is O(1) and the pages are faulted in lazily during tokenization.
    ///   (Costs are borrowed from a plain read's buffer as well; it is the
    ///   buffer itself that a plain read has to allocate and fill.)
    /// - `PrefixDictionary`'s `vals_data`/`words_idx_data`/`words_data` are
    ///   likewise mmap-backed and read lazily at lookup time.
    /// - `PrefixDictionary`'s double-array trie (`da`) is still eagerly
    ///   deserialized into owned daachorse structures, so for that component
    ///   `use_mmap` only avoids the initial file-read syscall/allocation.
    ///
    /// `metadata`, `character_definition` and `unknown_dictionary` are always
    /// plain-read regardless of this flag. Separately, `Dictionary::clone()`
    /// is O(1) regardless of `use_mmap`, since
    /// `prefix_dictionary`/`connection_cost_matrix` are `Arc`-wrapped.
    ///
    /// Without the `mmap` feature, `use_mmap` is ignored: every component is
    /// plain-read.
    pub fn load_from_path_with_options(dict_path: &Path, use_mmap: bool) -> LinderaResult<Self> {
        // Verify that the dictionary directory exists
        if !dict_path.exists() {
            return Err(LinderaErrorKind::Io.with_error(anyhow::anyhow!(
                "Dictionary path does not exist: {}",
                dict_path.display()
            )));
        }

        if !dict_path.is_dir() {
            return Err(LinderaErrorKind::Io.with_error(anyhow::anyhow!(
                "Dictionary path is not a directory: {}",
                dict_path.display()
            )));
        }

        Self::load_with(|name, in_place| {
            let path = dict_path.join(name);
            #[cfg(feature = "mmap")]
            if use_mmap && in_place {
                return Ok(mmap_file(&path)?.into());
            }
            // Only the `mmap` branch reads the two; without the feature every
            // component is plain-read, whatever they say (#1370).
            #[cfg(not(feature = "mmap"))]
            let _ = (use_mmap, in_place);
            Ok(read_file(&path)?.into())
        })
    }

    /// Loads a dictionary from the contents of its files, for a program that
    /// has them but no directory with them: the assets of an app, the
    /// resources of an archive, files embedded in the program.
    ///
    /// Where there is a directory, prefer [`Dictionary::load_from_path`]: it
    /// maps the large files into memory (with the `mmap` feature), while the
    /// contents given here stay in memory as a whole.
    ///
    /// # Arguments
    ///
    /// * `files` - The name of each file with its content, such as a
    ///   `HashMap<String, Vec<u8>>` or an array of pairs. The names are those
    ///   in the directory of a built dictionary, without the directory:
    ///   `metadata.json`, `dict.trie` and so on. A file that the dictionary
    ///   is not loaded from, such as `NOTICE.txt`, is ignored. A `Vec<u8>` is
    ///   moved into the dictionary and a `&'static [u8]` is read in place, so
    ///   neither copies the large files. Another type is converted when its
    ///   file is read, and not at all for a file that is ignored.
    ///
    /// # Returns
    ///
    /// The dictionary, or an error if a file is missing or cut, which the
    /// error names, if the dictionary has another format version than this
    /// build reads, or if a content is malformed.
    ///
    /// # Example
    ///
    /// ```no_run
    /// use std::collections::HashMap;
    /// use std::fs;
    ///
    /// use lindera_dictionary::dictionary::Dictionary;
    ///
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let mut files = HashMap::new();
    /// for entry in fs::read_dir("/path/to/lindera-ipadic")? {
    ///     let entry = entry?;
    ///     let name = entry.file_name().to_string_lossy().into_owned();
    ///     files.insert(name, fs::read(entry.path())?);
    /// }
    /// let dictionary = Dictionary::load_from_bytes(files)?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn load_from_bytes<K, D>(files: impl IntoIterator<Item = (K, D)>) -> LinderaResult<Self>
    where
        K: AsRef<str>,
        D: Into<Data>,
    {
        // A content is converted when its file is asked for. The conversion can
        // be a copy, as it is for the bytes of JavaScript in WebAssembly, and
        // would be for nothing with a file that is ignored (#1751).
        let mut files: Vec<(K, D)> = files.into_iter().collect();
        Self::load_with(|name, _| {
            match files.iter().position(|(given, _)| given.as_ref() == name) {
                Some(index) => Ok(files.swap_remove(index).1.into()),
                None => Err(LinderaErrorKind::NotFound.with_error(anyhow::anyhow!(
                    "The files of the dictionary have no {name}"
                ))),
            }
        })
    }

    /// Puts a dictionary together from the files that `read` gives. Every way
    /// to load a built dictionary ends here, so the names of the files and
    /// the check of the format are in this one place.
    ///
    /// # Arguments
    ///
    /// * `read` - Returns the content of the file with the name it is given.
    ///   Its second argument tells whether the dictionary keeps the content
    ///   and reads it in place, which makes a memory map worthwhile; the
    ///   other files are small and are decoded while loading.
    ///
    /// # Returns
    ///
    /// The dictionary, or the first error of `read`, of the check of the
    /// format, or of a component.
    fn load_with(mut read: impl FnMut(&str, bool) -> LinderaResult<Data>) -> LinderaResult<Self> {
        // The format check comes first: the remaining artifacts are headerless
        // raw arrays, so a stale dictionary decodes into garbage rather than
        // failing, and the error would surface far from its cause.
        let metadata = Metadata::load(&read("metadata.json", false)?)?;
        metadata.validate_format_version()?;

        let character_definition = CharacterDefinition::load(&read("char_def.bin", false)?)?;
        let connection_cost_matrix = ConnectionCostMatrix::load(read("matrix.mtx", true)?)?;
        let prefix_dictionary = PrefixDictionary::load(
            read("dict.trie", true)?,
            read("dict.valsidx", true)?,
            read("dict.vals", true)?,
            read("dict.wordsidx", true)?,
            read("dict.words", true)?,
        )?;
        let unknown_dictionary = UnknownDictionary::load(&read("unk.bin", false)?)?;

        Ok(Dictionary {
            prefix_dictionary: Arc::new(prefix_dictionary),
            connection_cost_matrix: Arc::new(connection_cost_matrix),
            character_definition: Arc::new(character_definition),
            unknown_dictionary: Arc::new(unknown_dictionary),
            metadata: Arc::new(metadata),
        })
    }
}

/// `dict` archives with the exact field sequence the pre-v6
/// `PrefixDictionary` used, which is what keeps previously-built user
/// dictionary `.bin` files loading across the v6 system-dictionary format
/// break -- rkyv 0.8 archives structurally, without type names. See
/// [`UserPrefixDictionary`]'s type-level comment before touching either type.
#[derive(Clone, Serialize, Deserialize, Archive, RkyvSerialize, RkyvDeserialize)]

pub struct UserDictionary {
    pub dict: UserPrefixDictionary,
}

impl UserDictionary {
    /// Relabel this dictionary's context IDs with a system dictionary's permutation.
    ///
    /// User dictionaries are always compiled in the *original* context-ID space, which
    /// keeps a built `.bin` portable across remapped and un-remapped system
    /// dictionaries. When one is attached to a system dictionary built with
    /// `connection_id_mapping`, its `left_id`/`right_id` must be moved into the same
    /// space, or every connection cost it participates in would address the wrong
    /// matrix cell — silently, since the IDs stay in range.
    ///
    /// Entries live in `vals_data` as a flat 10-byte (`WordEntry::SERIALIZED_LEN`) stride
    /// with `left_id` at offset 6 and `right_id` at offset 8 (little endian), so this
    /// rewrites those two `u16`s in place. IDs outside the permutation are left
    /// untouched, matching the builder's behaviour for malformed IDs.
    ///
    /// # Arguments
    ///
    /// * `map` - The permutation persisted in the system dictionary's metadata.
    pub fn remap_context_ids(&mut self, map: &ContextIdMap) {
        const LEFT_ID_OFFSET: usize = 6;
        const RIGHT_ID_OFFSET: usize = 8;

        let mut vals = self.dict.vals_data.to_vec();
        for entry in vals.as_chunks_mut::<{ WordEntry::SERIALIZED_LEN }>().0 {
            let left = LittleEndian::read_u16(&entry[LEFT_ID_OFFSET..][..2]);
            let right = LittleEndian::read_u16(&entry[RIGHT_ID_OFFSET..][..2]);
            LittleEndian::write_u16(&mut entry[LEFT_ID_OFFSET..][..2], map.map_left(left));
            LittleEndian::write_u16(&mut entry[RIGHT_ID_OFFSET..][..2], map.map_right(right));
        }
        self.dict.vals_data = Data::Vec(vals);
    }

    /// Checks that every entry's context IDs address a cell of a system
    /// dictionary's connection matrix.
    ///
    /// A user dictionary is usually built without the system dictionary it
    /// will be used with (`lindera dictionary build --user` reads only `metadata.json`
    /// unless `--system-dict` names one), so an entry whose left or right
    /// context ID lies outside that dictionary's matrix can build, and then
    /// indexes past the matrix, a panic, when it matches the input. MeCab
    /// rejects such an entry when it compiles the user dictionary and records
    /// the matrix size in the result; a Lindera user dictionary has no room
    /// for the size, so its entries are checked when the two dictionaries are
    /// combined (`Segmenter::try_new` in `lindera-segmenter`). A build that
    /// knows the system dictionary
    /// ([`DictionaryBuilder::with_system_matrix`](crate::builder::DictionaryBuilder::with_system_matrix))
    /// checks the rows already, and names them by CSV line and surface.
    ///
    /// The bounds are those `lindera dictionary build` applies to a system dictionary:
    /// a left context ID must be below the matrix's backward size and a
    /// right context ID below its forward size. Call this before
    /// [`Self::remap_context_ids`], while the IDs are still the ones written
    /// in the user dictionary; the remap leaves an out-of-range ID unchanged,
    /// so the result would be the same, but the error would show remapped
    /// IDs.
    ///
    /// # Arguments
    ///
    /// * `matrix` - The connection matrix of the system dictionary.
    ///
    /// # Returns
    ///
    /// `Ok(())` when every entry is in range, or a
    /// [`LinderaErrorKind::Content`] error for the first entry that is not.
    /// The error names the entry by its word id and detail fields, since the
    /// surface is kept only in the automaton, and gives the offending ID and
    /// the matrix size.
    pub fn check_context_ids(&self, matrix: &ConnectionCostMatrix) -> LinderaResult<()> {
        let matrix_size = MatrixSize::from_matrix(matrix);
        for chunk in self
            .dict
            .vals_data
            .as_chunks::<{ WordEntry::SERIALIZED_LEN }>()
            .0
        {
            let entry = WordEntry::deserialize(chunk, false);
            if let Err(message) = matrix_size.check_context_ids(entry.left_id(), entry.right_id()) {
                let word_id = entry.word_id().id();
                let details = self
                    .word_details_iter(word_id as usize)
                    .collect::<Vec<_>>()
                    .join(",");
                return Err(LinderaErrorKind::Content.with_error(anyhow::anyhow!(
                    "user dictionary entry {word_id} ({details}): {message}"
                )));
            }
        }
        Ok(())
    }

    pub fn load(user_dict_data: &[u8]) -> LinderaResult<UserDictionary> {
        let mut aligned = rkyv::util::AlignedVec::<16>::new();
        aligned.extend_from_slice(user_dict_data);
        rkyv::from_bytes::<UserDictionary, rkyv::rancor::Error>(&aligned).map_err(|err| {
            LinderaErrorKind::Deserialize.with_error(anyhow::anyhow!(err.to_string()))
        })
    }

    /// Retrieve the detail fields (POS, etc.) for a user dictionary entry.
    ///
    /// # Arguments
    ///
    /// * `word_id` - The user-dictionary word id.
    ///
    /// # Returns
    ///
    /// A freshly allocated vector of the entry's fields, or the [`UNK`]
    /// sentinel when the id is out of range or the entry is malformed --
    /// note this differs from [`Dictionary::word_details`], which returns an
    /// empty vector for an out-of-range id. Prefer
    /// [`UserDictionary::word_details_iter`] on per-token paths, which yields
    /// the same fields without allocating.
    pub fn word_details(&self, word_id: usize) -> Vec<&str> {
        self.word_details_iter(word_id).collect()
    }

    /// Yields the detail fields of a user dictionary entry, borrowed from the
    /// dictionary's own bytes.
    ///
    /// # Arguments
    ///
    /// * `word_id` - The user-dictionary word id.
    ///
    /// # Returns
    ///
    /// The entry's fields, or [`DetailFields::unk`] when the id is out of
    /// range or the entry is malformed. Unlike
    /// [`Dictionary::word_details_iter`], an out-of-range id yields the
    /// sentinel rather than nothing; that divergence is pre-existing.
    #[inline]
    pub fn word_details_iter<'a>(&'a self, word_id: usize) -> DetailFields<'a> {
        packed_details_iter(self.dict.joined_details(word_id), DetailFields::unk)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use daachorse::DoubleArrayAhoCorasickBuilder;

    use super::{DetailFields, Dictionary, UNK, UserDictionary};
    use crate::builder::DictionaryBuilder;
    use crate::builder::user_dictionary::UserDictionaryBuilderOptions;
    use crate::dictionary::connection_cost_matrix::zero_matrix;
    use crate::dictionary::metadata::{DICTIONARY_FORMAT_VERSION, Metadata};
    use crate::dictionary::prefix_dictionary::UserPrefixDictionary;
    use crate::error::LinderaErrorKind;
    use crate::util::Data;
    use crate::viterbi::WordEntry;

    /// Packs `entries` the way `builder::user_dictionary` writes them: each
    /// entry a 4-byte LE length followed by its NUL-joined fields, and the
    /// index one LE `u32` offset per entry.
    ///
    /// Returns `(words_idx_data, words_data)`, for a test to corrupt before
    /// building the dictionary with [`user_dictionary_from_parts`].
    fn packed_entries(entries: &[&[&str]]) -> (Vec<u8>, Vec<u8>) {
        let mut words_idx_data = Vec::new();
        let mut words_data = Vec::new();
        for fields in entries {
            words_idx_data.extend_from_slice(&(words_data.len() as u32).to_le_bytes());
            let joined = fields.join("\0");
            words_data.extend_from_slice(&(joined.len() as u32).to_le_bytes());
            words_data.extend_from_slice(joined.as_bytes());
        }
        (words_idx_data, words_data)
    }

    /// Builds a user dictionary over the given detail records.
    fn user_dictionary_from_parts(words_idx_data: Vec<u8>, words_data: Vec<u8>) -> UserDictionary {
        // The automaton is irrelevant to `word_details`, but the type needs a
        // real one; a single dummy key keeps the build valid.
        let da = match DoubleArrayAhoCorasickBuilder::new().build_with_values([("x", 0u32)]) {
            Ok(da) => da,
            Err(err) => panic!("failed to build test automaton: {err}"),
        };
        match UserPrefixDictionary::load(
            da.serialize(),
            Vec::<u8>::new(),
            words_idx_data,
            words_data,
        ) {
            Ok(dict) => UserDictionary { dict },
            Err(err) => panic!("failed to load test user dictionary: {err}"),
        }
    }

    /// Builds a user dictionary whose words blob holds `entries`.
    fn user_dictionary(entries: &[&[&str]]) -> UserDictionary {
        let (words_idx_data, words_data) = packed_entries(entries);
        user_dictionary_from_parts(words_idx_data, words_data)
    }

    /// Fields come back in order with the exact count that was written.
    #[test]
    fn user_word_details_returns_fields_in_order() {
        let dict = user_dictionary(&[&["カスタム名詞", "*", "リンデラ"], &["動詞", "自立", "*"]]);

        assert_eq!(dict.word_details(0), vec!["カスタム名詞", "*", "リンデラ"]);
        assert_eq!(dict.word_details(1), vec!["動詞", "自立", "*"]);
    }

    /// A single-field entry has no separator, so the capacity must still be 1.
    #[test]
    fn user_word_details_handles_single_field() {
        let dict = user_dictionary(&[&["ONLY"]]);
        assert_eq!(dict.word_details(0), vec!["ONLY"]);
    }

    /// Empty fields are preserved rather than collapsed.
    #[test]
    fn user_word_details_preserves_empty_fields() {
        let dict = user_dictionary(&[&["", "a", "", "b", ""]]);
        assert_eq!(dict.word_details(0), vec!["", "a", "", "b", ""]);
    }

    /// Out-of-range ids fall back to the `UNK` sentinel -- note this differs
    /// from `Dictionary::word_details`, which returns an empty vector.
    #[test]
    fn user_word_details_out_of_range_returns_unk() {
        let dict = user_dictionary(&[&["名詞", "一般"]]);
        assert_eq!(dict.word_details(1), UNK.to_vec());
        assert_eq!(dict.word_details(usize::MAX / 4), UNK.to_vec());
    }

    /// Invalid UTF-8 falls back to the `UNK` sentinel rather than panicking.
    #[test]
    fn user_word_details_invalid_utf8_returns_unk() {
        let (words_idx_data, mut words_data) = packed_entries(&[&["ok", "fields"]]);
        let last = words_data.len() - 1;
        words_data[last] = 0xff;
        let dict = user_dictionary_from_parts(words_idx_data, words_data);
        assert_eq!(dict.word_details(0), UNK.to_vec());
    }

    /// The field count recorded by the first read is the one later reads
    /// report, and an entry with more fields than a byte can count still
    /// reports its exact length (#1393).
    #[test]
    fn user_word_details_iter_reports_the_recorded_count() {
        let names: Vec<String> = (0..300).map(|i| format!("f{i}")).collect();
        let many: Vec<&str> = names.iter().map(String::as_str).collect();
        let few = ["名詞", "一般", "*"];
        let dict = user_dictionary(&[&many, &few]);

        for read in 0..2 {
            let details = dict.word_details_iter(0);
            assert_eq!(details.len(), 300, "300 fields, read {read}");
            assert_eq!(details.collect::<Vec<_>>(), many, "300 fields, read {read}");

            let details = dict.word_details_iter(1);
            assert_eq!(details.len(), 3, "3 fields, read {read}");
            assert_eq!(details.collect::<Vec<_>>(), few, "3 fields, read {read}");
        }
    }

    /// The iterator and the allocating accessor must agree field for field --
    /// the latter is now implemented as `collect()` over the former, so this
    /// pins that the delegation did not change what callers see.
    #[test]
    fn user_word_details_iter_matches_word_details() {
        let dict = user_dictionary(&[
            &["カスタム名詞", "*", "リンデラ"],
            &["動詞", "自立", "*"],
            &["ONLY"],
        ]);

        for word_id in 0..3 {
            let via_iter: Vec<&str> = dict.word_details_iter(word_id).collect();
            assert_eq!(via_iter, dict.word_details(word_id), "word_id {word_id}");
        }
    }

    /// `DetailFields` reports its length before anything is consumed, which
    /// is what lets a caller size its buffer in one shot. If this stopped
    /// being exact, `Token::ensure_details` would silently start
    /// reallocating.
    #[test]
    fn user_word_details_iter_reports_an_exact_length() {
        let dict = user_dictionary(&[&["a", "b", "c"], &["only"]]);

        let mut fields = dict.word_details_iter(0);
        assert_eq!(fields.len(), 3);
        assert_eq!(fields.next(), Some("a"));
        assert_eq!(fields.len(), 2, "len must track consumption");
        assert_eq!(fields.count(), 2);

        assert_eq!(dict.word_details_iter(1).len(), 1);
        // The out-of-range sentinel is one field, not zero.
        assert_eq!(dict.word_details_iter(99).len(), 1);
    }

    /// A word id whose index entry points past `words_data` used to panic on
    /// an unchecked slice. It now falls back to the sentinel, matching what
    /// `UnknownDictionary` has always done and the repo's no-panic rule.
    #[test]
    fn user_word_details_corrupt_offset_falls_back_instead_of_panicking() {
        let (mut words_idx_data, words_data) = packed_entries(&[&["名詞", "一般"]]);

        // Point word id 0's index entry far past the end of `words_data`.
        let past_end = (words_data.len() as u32) + 1_000;
        words_idx_data[0..4].copy_from_slice(&past_end.to_le_bytes());
        let dict = user_dictionary_from_parts(words_idx_data, words_data);

        assert_eq!(dict.word_details(0), UNK.to_vec());
        assert_eq!(dict.word_details_iter(0).collect::<Vec<_>>(), vec!["UNK"]);
    }

    /// Builds a user dictionary from CSV rows with the builder's defaults:
    /// a 3-field row is a simple entry with context IDs 0, a row of 12 or
    /// more fields a detailed entry with its own IDs.
    fn built_user_dictionary(csv: &str) -> UserDictionary {
        match UserDictionaryBuilderOptions::default()
            .builder()
            .build_from_reader(csv.as_bytes())
        {
            Ok(dictionary) => dictionary,
            Err(err) => panic!("failed to build test user dictionary: {err}"),
        }
    }

    /// IDs up to the last cell of each axis pass: left IDs index the
    /// backward axis (3 here) and right IDs the forward axis (2).
    #[test]
    fn check_context_ids_accepts_ids_inside_the_matrix() {
        let matrix = zero_matrix(2, 3);
        let dict = built_user_dictionary(
            "東京,2,1,0,名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トウキョウ\n\
             京都,0,0,0,名詞,固有名詞,地域,一般,*,*,京都,キョウト,キョウト\n\
             大阪,名詞,オオサカ\n",
        );

        assert!(dict.check_context_ids(&matrix).is_ok());
    }

    /// A left ID equal to the backward size is the first one outside the
    /// matrix; the error names the entry, the ID and the matrix size.
    #[test]
    fn check_context_ids_rejects_a_left_id_at_the_backward_size() {
        let matrix = zero_matrix(2, 3);
        let dict = built_user_dictionary(
            "東京,3,1,0,名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トウキョウ\n",
        );

        let err = dict.check_context_ids(&matrix).unwrap_err().to_string();
        assert!(
            err.contains(
                "user dictionary entry 0 (名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トウキョウ): \
                 left context id 3 is out of range for the connection matrix \
                 (matrix.def size 2 3; left context ids must be below 3)"
            ),
            "{err}"
        );
    }

    /// A right ID equal to the forward size is rejected the same way.
    #[test]
    fn check_context_ids_rejects_a_right_id_at_the_forward_size() {
        let matrix = zero_matrix(2, 3);
        let dict = built_user_dictionary(
            "東京,2,2,0,名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トウキョウ\n",
        );

        let err = dict.check_context_ids(&matrix).unwrap_err().to_string();
        assert!(err.contains("right context id 2 is out of range"), "{err}");
        assert!(err.contains("right context ids must be below 2"), "{err}");
    }

    /// The error names the offending entry, not the first one: word ids
    /// follow the rows sorted by surface, so `京都` is entry 0 and `東京`
    /// entry 1. The IDs of the issue report (60000) are far outside.
    #[test]
    fn check_context_ids_names_the_offending_entry() {
        let matrix = zero_matrix(2, 3);
        let dict = built_user_dictionary(
            "東京,60000,60000,0,名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トウキョウ\n\
             京都,0,0,0,名詞,固有名詞,地域,一般,*,*,京都,キョウト,キョウト\n",
        );

        let err = dict.check_context_ids(&matrix).unwrap_err().to_string();
        assert!(
            err.contains("user dictionary entry 1 (名詞,固有名詞,地域,一般,*,*,東京,"),
            "{err}"
        );
        assert!(err.contains("left context id 60000"), "{err}");
    }

    /// `DetailFields::empty` yields nothing and `DetailFields::unk` yields
    /// exactly the sentinel, and the two are distinct -- `Dictionary` uses
    /// the first for an out-of-range id where `UserDictionary` uses the
    /// second.
    #[test]
    fn detail_fields_constructors() {
        assert_eq!(
            DetailFields::empty().collect::<Vec<_>>(),
            Vec::<&str>::new()
        );
        assert_eq!(DetailFields::empty().len(), 0);
        assert_eq!(DetailFields::unk().collect::<Vec<_>>(), UNK.to_vec());
        assert_eq!(DetailFields::unk().len(), 1);
    }

    /// Builds a small dictionary, and returns the name and the content of
    /// every file in its directory.
    fn built_files() -> Vec<(String, Vec<u8>)> {
        build(
            Metadata::default(),
            "東京,0,0,0,名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トウキョウ\n",
        )
    }

    /// Builds a dictionary from a `lex.csv`, and returns the name and the
    /// content of every file in its directory.
    fn build(metadata: Metadata, lexicon: &str) -> Vec<(String, Vec<u8>)> {
        let source = tempfile::tempdir().unwrap();
        for (name, content) in [
            (
                "char.def",
                "DEFAULT 0 1 0\nKANJI 0 0 2\n0x4E00..0x9FFF KANJI\n",
            ),
            (
                "unk.def",
                "DEFAULT,0,0,10000,補助記号,一般,*,*,*,*,*,*,*\n\
                 KANJI,0,0,10000,名詞,一般,*,*,*,*,*,*,*\n",
            ),
            ("lex.csv", lexicon),
            ("matrix.def", "1 1\n0 0 0\n"),
        ] {
            std::fs::write(source.path().join(name), content).unwrap();
        }
        let output = tempfile::tempdir().unwrap();
        DictionaryBuilder::new(metadata)
            .build_dictionary(source.path(), output.path())
            .unwrap();
        std::fs::read_dir(output.path())
            .unwrap()
            .map(|entry| {
                let entry = entry.unwrap();
                let name = entry.file_name().into_string().unwrap();
                (name, std::fs::read(entry.path()).unwrap())
            })
            .collect()
    }

    /// The message of the error that loading `files` fails with, and its kind.
    fn load_error(files: Vec<(String, Vec<u8>)>) -> (LinderaErrorKind, String) {
        match Dictionary::load_from_bytes(files) {
            Ok(_) => panic!("the dictionary was loaded"),
            Err(err) => (err.kind(), err.to_string()),
        }
    }

    /// A dictionary is loaded from every file that a build writes, and from
    /// no other: each is read once, `metadata.json` first.
    #[test]
    fn load_with_reads_each_file_of_a_build_once() {
        let files = built_files();
        let mut read = Vec::new();
        Dictionary::load_with(|name, _| {
            read.push(name.to_string());
            let (_, content) = files.iter().find(|(given, _)| given == name).unwrap();
            Ok(content.clone().into())
        })
        .unwrap();
        assert_eq!(read[0], "metadata.json");

        let mut names: Vec<&String> = files.iter().map(|(name, _)| name).collect();
        names.sort();
        read.sort();
        assert_eq!(read.iter().collect::<Vec<_>>(), names);
    }

    /// The files other than `metadata.json` have no header, so a dictionary
    /// of another format version has to fail before any of them is read.
    #[test]
    fn load_with_checks_the_format_before_it_reads_the_other_files() {
        let metadata = Metadata {
            format_version: DICTIONARY_FORMAT_VERSION - 1,
            ..Default::default()
        };
        let mut read = Vec::new();
        let result = Dictionary::load_with(|name, _| {
            read.push(name.to_string());
            Ok(serde_json::to_vec(&metadata).unwrap().into())
        });
        assert_eq!(read, ["metadata.json"]);
        assert_eq!(
            result.err().unwrap().to_string(),
            metadata.validate_format_version().unwrap_err().to_string()
        );
    }

    /// Whichever file is missing, the error names it.
    #[test]
    fn load_from_bytes_names_a_missing_file() {
        let files = built_files();
        assert_eq!(files.len(), 9);
        let mut wrong = Vec::new();
        for (missing, _) in &files {
            let mut given = files.clone();
            given.retain(|(name, _)| name != missing);
            let (kind, message) = load_error(given);
            if kind != LinderaErrorKind::NotFound || !message.contains(&format!("no {missing}")) {
                wrong.push((missing, kind, message));
            }
        }
        assert!(wrong.is_empty(), "{wrong:?}");
    }

    /// The files of a dictionary with several entries, two of them with the
    /// same surface.
    fn files_with_several_words() -> Vec<(String, Vec<u8>)> {
        build(
            Metadata::default(),
            "東京,0,0,0,名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トウキョウ\n\
             東,0,0,0,名詞,一般,*,*,*,*,東,ヒガシ,ヒガシ\n\
             東,0,0,0,名詞,固有名詞,人名,姓,*,*,東,アズマ,アズマ\n\
             京都,0,0,0,名詞,固有名詞,地域,一般,*,*,京都,キョウト,キョート\n",
        )
    }

    /// The files of a dictionary whose builder left rows out of the lexicon,
    /// one of them the last, as it does in SudachiDict. The details of such a
    /// row are written all the same, so there are more of them than there are
    /// entries.
    fn files_with_rows_left_out() -> Vec<(String, Vec<u8>)> {
        let metadata = Metadata {
            skip_invalid_cost_or_id: true,
            ..Metadata::default()
        };
        build(
            metadata,
            "東京,0,0,0,名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トウキョウ\n\
             東,-1,-1,0,名詞,一般,*,*,*,*,東,ヒガシ,ヒガシ\n\
             京都,0,0,0,名詞,固有名詞,地域,一般,*,*,京都,キョウト,キョート\n\
             京,-1,-1,0,名詞,一般,*,*,*,*,京,キョウ,キョー\n",
        )
    }

    /// Whether an error of loading says that the file `name` is cut.
    fn names_the_cut_file(name: &str, kind: LinderaErrorKind, message: &str) -> bool {
        let expected = match name {
            "metadata.json" => "source=Failed to deserialize metadata.json file".to_string(),
            _ => format!("source={name} is cut or damaged: "),
        };
        kind == LinderaErrorKind::Deserialize && message.contains(&expected)
    }

    /// The dictionary loads whole, and with any of its files cut it fails with
    /// an error that names the file. An interrupted copy leaves an empty file
    /// or the start of one, of any length (#1768).
    fn assert_every_cut_is_named(files: Vec<(String, Vec<u8>)>) {
        assert_eq!(files.len(), 9);
        let files: Vec<(String, &'static [u8])> = files
            .into_iter()
            .map(|(name, content)| (name, &*content.leak()))
            .collect();
        Dictionary::load_from_bytes(files.clone()).unwrap();
        let mut wrong = Vec::new();
        for (index, (name, whole)) in files.iter().enumerate() {
            let len = whole.len();
            let lengths = (0..len).filter(|length| {
                *length < 40 || len - length <= 40 || length % (len / 20).max(1) == 0
            });
            for length in lengths {
                let mut given = files.clone();
                given[index].1 = &whole[..length];
                match Dictionary::load_from_bytes(given) {
                    Ok(_) => wrong.push((name, length, "loaded".to_string())),
                    Err(err) if names_the_cut_file(name, err.kind(), &err.to_string()) => {}
                    Err(err) => wrong.push((name, length, err.to_string())),
                }
            }
        }
        assert!(wrong.is_empty(), "{} cuts: {wrong:?}", wrong.len());
    }

    #[test]
    fn load_from_bytes_names_a_cut_file() {
        assert_every_cut_is_named(files_with_several_words());
    }

    #[test]
    fn load_from_bytes_names_a_cut_file_when_rows_were_left_out() {
        let files = files_with_rows_left_out();
        let words = Dictionary::load_from_bytes(files.clone())
            .unwrap()
            .prefix_dictionary;
        assert_eq!(words.vals_data.len() / WordEntry::SERIALIZED_LEN, 2);
        assert_eq!(words.word_count(), 4);
        assert_every_cut_is_named(files);
    }

    /// From a directory, with the files read into memory and, with the `mmap`
    /// feature, mapped: an empty file cannot be mapped like another one.
    #[test]
    fn load_from_path_names_a_cut_file() {
        let directory = tempfile::tempdir().unwrap();
        let files = files_with_several_words();
        for (name, content) in &files {
            std::fs::write(directory.path().join(name), content).unwrap();
        }
        let load = |use_mmap| Dictionary::load_from_path_with_options(directory.path(), use_mmap);
        let mut wrong = Vec::new();
        for use_mmap in [false, true] {
            load(use_mmap).unwrap();
            for (name, content) in &files {
                let path = directory.path().join(name);
                for length in [0, content.len() / 2, content.len() - 1] {
                    std::fs::write(&path, &content[..length]).unwrap();
                    match load(use_mmap) {
                        Ok(_) => wrong.push((name, use_mmap, length, "loaded".to_string())),
                        Err(err) if names_the_cut_file(name, err.kind(), &err.to_string()) => {}
                        Err(err) => wrong.push((name, use_mmap, length, err.to_string())),
                    }
                }
                std::fs::write(&path, content).unwrap();
            }
        }
        assert!(wrong.is_empty(), "{wrong:?}");
    }

    /// The files of a directory can be given as they are, with the license
    /// and the notes that a published dictionary has.
    #[test]
    fn load_from_bytes_ignores_other_files() {
        let mut files = built_files();
        files.insert(0, ("NOTICE.txt".to_string(), b"notice".to_vec()));
        let dictionary = Dictionary::load_from_bytes(files).unwrap();
        assert_eq!(dictionary.word_details(0)[6], "東京");
    }

    /// A content is converted once, when its file is read, and never for a
    /// file that is ignored: a conversion can be a copy of many megabytes
    /// (#1751).
    #[test]
    fn load_from_bytes_converts_only_the_files_it_reads() {
        /// A content that records the name of its file when it is converted.
        struct Content<'a> {
            name: String,
            bytes: Vec<u8>,
            converted: &'a RefCell<Vec<String>>,
        }

        impl From<Content<'_>> for Data {
            fn from(content: Content<'_>) -> Self {
                content.converted.borrow_mut().push(content.name);
                content.bytes.into()
            }
        }

        let converted = RefCell::new(Vec::new());
        let mut given = built_files();
        let mut names: Vec<String> = given.iter().map(|(name, _)| name.clone()).collect();
        given.insert(0, ("NOTICE.txt".to_string(), b"notice".to_vec()));
        let files = given.into_iter().map(|(name, bytes)| {
            let content = Content {
                name: name.clone(),
                bytes,
                converted: &converted,
            };
            (name, content)
        });
        Dictionary::load_from_bytes(files).unwrap();

        let mut converted = converted.into_inner();
        converted.sort();
        names.sort();
        assert_eq!(converted, names);
    }

    /// Where the dictionary keeps the bytes that it reads in place, for each
    /// of the large files that it gives access to.
    fn kept_bytes(dictionary: &Dictionary) -> Vec<(&'static str, *const u8)> {
        let words = &dictionary.prefix_dictionary;
        vec![
            ("dict.vals", words.vals_data.as_ptr()),
            ("dict.wordsidx", words.words_idx_data().as_ptr()),
            ("dict.words", words.words_data().as_ptr()),
        ]
    }

    /// A `Vec` is moved into the dictionary: the bytes stay where the caller
    /// had them.
    #[test]
    fn load_from_bytes_moves_a_vec() {
        let files = built_files();
        let given: Vec<(String, *const u8)> = files
            .iter()
            .map(|(name, content)| (name.clone(), content.as_ptr()))
            .collect();
        let dictionary = Dictionary::load_from_bytes(files).unwrap();
        for (name, kept) in kept_bytes(&dictionary) {
            let (_, given) = given.iter().find(|(given, _)| given == name).unwrap();
            assert_eq!(kept, *given, "{name} was copied");
        }
        assert!(dictionary.connection_cost_matrix.is_zero_copy());
    }

    /// Embedded bytes are read in place.
    #[test]
    fn load_from_bytes_borrows_static_bytes() {
        let files: Vec<(String, &'static [u8])> = built_files()
            .into_iter()
            .map(|(name, content)| (name, &*content.leak()))
            .collect();
        let dictionary = Dictionary::load_from_bytes(files.clone()).unwrap();
        for (name, kept) in kept_bytes(&dictionary) {
            let (_, given) = files.iter().find(|(given, _)| given == name).unwrap();
            assert_eq!(kept, given.as_ptr(), "{name} was copied");
        }
        assert!(matches!(
            dictionary.prefix_dictionary.vals_data,
            Data::Static(_)
        ));
    }
}
