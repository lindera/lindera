//! The prefix dictionary: surface forms mapped to their `WordEntry` records.
//!
//! The system dictionary ([`PrefixDictionary`]) is a char-wise double-array
//! trie (built with crawdad) that is **walked in place** over the serialized
//! bytes of `dict.trie` -- no deserialization, no owned node array. The trie
//! maps a surface form to its key ordinal; `dict.valsidx` (a `u32` prefix sum)
//! turns that ordinal into a run of records inside `dict.vals`.
//!
//! The user dictionary ([`UserPrefixDictionary`]) still uses a daachorse
//! Aho-Corasick automaton, because prebuilt user-dictionary `.bin` files embed
//! its serialized form inside an rkyv archive; changing it would invalidate
//! every `.bin` in the wild for little gain (user dictionaries are small).

use std::collections::BTreeMap;

use byteorder::{ByteOrder, LittleEndian, WriteBytesExt};
use daachorse::DoubleArrayAhoCorasick;
use rkyv::rancor::{Fallible, Source};
use rkyv::with::{ArchiveWith, DeserializeWith, SerializeWith};
use rkyv::{Archive, Deserialize as RkyvDeserialize, Place, Serialize as RkyvSerialize};
use serde::{Deserialize, Serialize};

use crate::error::{LinderaError, LinderaErrorKind, damaged_file};
use crate::util::{Data, DetailChecks, JoinedDetails, detail_blob_at, recorded_joined_details};
use crate::{LinderaResult, viterbi::WordEntry};

/// Match structure for common prefix iterator compatibility
#[derive(Debug, Clone)]
pub struct Match {
    /// Which word matched.
    pub word_idx: WordIdx,
    /// Match length in characters (the number of `chars` consumed).
    pub end_char: usize,
}

/// Identifies a word by its id within the dictionary it came from.
#[derive(Debug, Clone, Copy)]
pub struct WordIdx {
    /// The word id.
    pub word_id: u32,
}

impl WordIdx {
    /// Wraps a raw word id.
    ///
    /// # Arguments
    ///
    /// * `word_id` - The word id to wrap.
    ///
    /// # Returns
    ///
    /// The wrapped id.
    pub fn new(word_id: u32) -> Self {
        Self { word_id }
    }
}

/// Mask selecting the index/value bits of a crawdad node's `base`/`check`;
/// the top bit is the leaf flag (`base`) / has-leaf flag (`check`).
const OFFSET_MASK: u32 = 0x7fff_ffff;

/// The code-mapper table value marking a character with no code assigned.
///
/// Also used by [`PrefixDictionary::map_code_or_invalid`] callers (the
/// lattice's per-sentence code buffer) to mark unmapped characters.
pub(crate) const INVALID_CODE: u32 = u32::MAX;

/// The names of the files in a built dictionary, for the errors.
const TRIE_FILE: &str = "dict.trie";
const VALS_IDX_FILE: &str = "dict.valsidx";
const VALS_FILE: &str = "dict.vals";
const WORDS_IDX_FILE: &str = "dict.wordsidx";
const WORDS_FILE: &str = "dict.words";

/// Byte offset where the code-mapper table starts inside `dict.trie`
/// (after the `u32` table length).
const TABLE_START: usize = 4;

/// Byte length of one serialized trie node (`base: u32` + `check: u32`).
const NODE_LEN_BYTES: usize = 8;

/// The system prefix dictionary: a serialized crawdad trie walked in place.
///
/// Serialized trie layout (crawdad 0.4, `Trie::serialize_to_vec`):
///
/// ```text
/// [table_len: u32][table: 4*table_len][alphabet_size: u32][node_len: u32][nodes: 8*node_len]
/// ```
///
/// This layout is not a documented contract of the crawdad crate, so the
/// dependency is pinned exactly and a round-trip test
/// (`trie_view_matches_crawdad_search`) fails loudly if it ever changes.
///
/// All node and table reads go through checked slicing (`get`) and
/// alignment-agnostic `u32` reads, so malformed bytes yield "no match" or a
/// load-time error -- never a panic or undefined behaviour. That is what
/// retired the O(n) validating pass and the `deserialize_unchecked` path the
/// daachorse representation needed.
#[derive(Clone)]
pub struct PrefixDictionary {
    /// The serialized trie (`dict.trie`), walked in place.
    trie_data: Data,
    /// Number of code-mapper table entries (indexable code points).
    table_len: usize,
    /// Byte offset of the node array inside `trie_data`.
    nodes_start: usize,
    /// Prefix sum over per-surface entry counts (`dict.valsidx`): `u32` LE
    /// records, one per trie key plus a trailing sentinel, in units of
    /// [`WordEntry::SERIALIZED_LEN`]-byte records inside `vals_data`.
    vals_idx: Data,
    /// The values file (`dict.vals`): `WordEntry` records back to back.
    pub vals_data: Data,
    /// Byte offsets into `words_data`, one `u32` per word id. Private, like
    /// `words_data`, so that the bytes cannot change behind `detail_checks`.
    words_idx_data: Data,
    /// Word detail records.
    words_data: Data,
    /// The entries of `words_data` already validated as UTF-8.
    detail_checks: DetailChecks,
    /// The root node's raw `base`, cached at load so every common-prefix
    /// search starts with the current node's `base` already in hand and the
    /// walk reads exactly one node per character step (#942). A trie with no
    /// nodes stores a leaf-flagged value that ends any walk immediately.
    root_base: u32,
}

impl PrefixDictionary {
    /// Serializes `word_entry_map` into `dict.trie` and `dict.valsidx` bytes.
    ///
    /// This is the build-time half of the dictionary: it is the only place
    /// that runs crawdad itself. The caller is responsible for writing
    /// `dict.vals` from the same map in the same iteration order (which a
    /// `BTreeMap` fixes), so the prefix sum built here indexes it correctly.
    ///
    /// # Arguments
    ///
    /// * `word_entry_map` - Surface form to word entries, sorted and
    ///   deduplicated by the `BTreeMap`.
    ///
    /// # Returns
    ///
    /// `(trie_bytes, vals_idx_bytes)`, or an error if a surface is empty or
    /// contains NUL (which crawdad reserves as its end marker), or if the
    /// trie build fails.
    pub fn serialize_trie(
        word_entry_map: &BTreeMap<String, Vec<WordEntry>>,
    ) -> LinderaResult<(Vec<u8>, Vec<u8>)> {
        if word_entry_map.is_empty() {
            // crawdad rejects an empty key set, so emit a minimal image the
            // view treats as "matches nothing": an empty code table (every
            // character maps to no code) and zero nodes.
            let mut trie_bytes = Vec::with_capacity(12);
            trie_bytes.extend_from_slice(&0u32.to_le_bytes()); // table_len
            trie_bytes.extend_from_slice(&0u32.to_le_bytes()); // alphabet_size
            trie_bytes.extend_from_slice(&0u32.to_le_bytes()); // node_len
            return Ok((trie_bytes, 0u32.to_le_bytes().to_vec()));
        }

        let mut keys: Vec<&str> = Vec::with_capacity(word_entry_map.len());
        let mut offsets: Vec<u32> = Vec::with_capacity(word_entry_map.len() + 1);
        let mut acc: u32 = 0;

        for (surface, entries) in word_entry_map {
            // Skipping would silently desynchronize the prefix sum from the
            // separately-written dict.vals, so a bad surface is an error.
            // (An empty surface cannot get here anyway: the CSV parser drops
            // empty fields before the map is built.)
            if surface.is_empty() || surface.contains('\0') {
                return Err(LinderaErrorKind::Build.with_error(anyhow::anyhow!(
                    "surface {surface:?} cannot be stored in the trie (empty or contains NUL)"
                )));
            }
            keys.push(surface.as_str());
            offsets.push(acc);
            acc = acc.checked_add(entries.len() as u32).ok_or_else(|| {
                LinderaErrorKind::Build.with_error(anyhow::anyhow!("entry offset overflowed u32"))
            })?;
        }
        // Sentinel so the run for the last key is `idx[n-1]..idx[n]`.
        offsets.push(acc);

        let trie = crawdad::Trie::from_keys(keys.iter().copied()).map_err(|err| {
            LinderaErrorKind::Build.with_error(anyhow::anyhow!("crawdad trie build failed: {err}"))
        })?;
        let trie_bytes = trie.serialize_to_vec();

        let mut idx_bytes = Vec::with_capacity(offsets.len() * 4);
        for offset in &offsets {
            idx_bytes
                .write_u32::<LittleEndian>(*offset)
                .map_err(|err| {
                    LinderaErrorKind::Io
                        .with_error(anyhow::anyhow!(err))
                        .add_context("Failed to encode values index")
                })?;
        }

        Ok((trie_bytes, idx_bytes))
    }

    /// Builds an in-memory dictionary from surface forms and entries.
    ///
    /// Serializes the values file alongside the trie so the result is
    /// self-consistent. Used by the trainer and by tests; the production path
    /// loads previously-built files via [`PrefixDictionary::load`] instead.
    ///
    /// # Arguments
    ///
    /// * `word_entry_map` - Surface form to word entries.
    ///
    /// # Returns
    ///
    /// A dictionary answering prefix queries over the map, with empty word
    /// detail data.
    pub fn from_word_entry_map(
        word_entry_map: &BTreeMap<String, Vec<WordEntry>>,
    ) -> LinderaResult<Self> {
        let (trie_bytes, idx_bytes) = Self::serialize_trie(word_entry_map)?;

        let mut vals_bytes = Vec::with_capacity(word_entry_map.len() * WordEntry::SERIALIZED_LEN);
        for entries in word_entry_map.values() {
            for entry in entries {
                entry.serialize(&mut vals_bytes).map_err(|err| {
                    LinderaErrorKind::Serialize
                        .with_error(anyhow::anyhow!(err))
                        .add_context("Failed to serialize word entry")
                })?;
            }
        }

        // Without the checks of `load`: a dictionary without the details of
        // its entries is what a cut `dict.wordsidx` and `dict.words` look like.
        Self::from_data(
            trie_bytes.into(),
            idx_bytes.into(),
            vals_bytes.into(),
            Vec::new().into(),
            Vec::new().into(),
        )
    }

    /// Load a `PrefixDictionary` from raw binary data.
    ///
    /// Performs O(1) checks only, whatever the size of the dictionary: both
    /// length headers of the trie must be consistent with the buffer, which
    /// is what stops a crafted file from requesting an enormous allocation or
    /// walking out of bounds, and the other four files, which have no header,
    /// must be consistent with each other, which is what tells a file that is
    /// cut (#1768). No O(n) scan is needed -- every access during search is
    /// bounds-checked, so a malformed node yields "no match" rather than a
    /// panic.
    ///
    /// # Arguments
    ///
    /// * `trie_data` - Contents of `dict.trie`.
    /// * `vals_idx` - Contents of `dict.valsidx`.
    /// * `vals_data` - Contents of `dict.vals`.
    /// * `words_idx_data` - Contents of `dict.wordsidx`.
    /// * `words_data` - Contents of `dict.words`.
    ///
    /// # Returns
    ///
    /// A `PrefixDictionary`, or an error that names the file that is cut or
    /// damaged.
    pub fn load(
        trie_data: impl Into<Data>,
        vals_idx: impl Into<Data>,
        vals_data: impl Into<Data>,
        words_idx_data: impl Into<Data>,
        words_data: impl Into<Data>,
    ) -> LinderaResult<PrefixDictionary> {
        let dictionary = Self::from_data(
            trie_data.into(),
            vals_idx.into(),
            vals_data.into(),
            words_idx_data.into(),
            words_data.into(),
        )?;
        dictionary.check_entries()?;
        Ok(dictionary)
    }

    /// Puts a dictionary together from the contents of its files, checking
    /// `dict.trie` against its header and none of the others.
    ///
    /// # Arguments
    ///
    /// The contents of the files, as in [`PrefixDictionary::load`].
    ///
    /// # Returns
    ///
    /// A `PrefixDictionary`, or an error if the header of the trie is
    /// inconsistent with its buffer.
    fn from_data(
        trie_data: Data,
        vals_idx: Data,
        vals_data: Data,
        words_idx_data: Data,
        words_data: Data,
    ) -> LinderaResult<PrefixDictionary> {
        if trie_data.len() < TABLE_START {
            return Err(damaged_file(
                TRIE_FILE,
                format_args!(
                    "it has {} bytes, which is too short for a header",
                    trie_data.len()
                ),
            ));
        }
        let table_len = LittleEndian::read_u32(&trie_data[0..4]) as usize;
        // TABLE_START (table_len) + table + 4 (alphabet_size) + 4 (node_len)
        let nodes_start = table_len
            .checked_mul(4)
            .and_then(|table_bytes| table_bytes.checked_add(TABLE_START + 8))
            .ok_or_else(implausible_size)?;
        if nodes_start > trie_data.len() {
            return Err(damaged_file(
                TRIE_FILE,
                format_args!(
                    "it declares a code table of {table_len} entries, which does not fit in its {} bytes",
                    trie_data.len()
                ),
            ));
        }
        let node_len = LittleEndian::read_u32(&trie_data[nodes_start - 4..nodes_start]) as usize;
        let expected = node_len
            .checked_mul(NODE_LEN_BYTES)
            .and_then(|node_bytes| node_bytes.checked_add(nodes_start))
            .ok_or_else(implausible_size)?;
        if expected != trie_data.len() {
            return Err(damaged_file(
                TRIE_FILE,
                format_args!(
                    "it declares {node_len} nodes, which makes {expected} bytes, but it has {}",
                    trie_data.len()
                ),
            ));
        }

        // Cache the root node's raw base (validated above: when node_len > 0
        // the node array starts at nodes_start and is fully inside the file).
        let root_base = if node_len > 0 {
            LittleEndian::read_u32(&trie_data[nodes_start..nodes_start + 4])
        } else {
            // Leaf-flagged poison: TrieWalk::advance ends immediately.
            !OFFSET_MASK
        };

        Ok(PrefixDictionary {
            trie_data,
            table_len,
            nodes_start,
            vals_idx,
            vals_data,
            words_idx_data,
            words_data,
            detail_checks: DetailChecks::default(),
            root_base,
        })
    }

    /// Checks the files that have no header, `dict.valsidx`, `dict.vals`,
    /// `dict.wordsidx` and `dict.words`, against each other, to find one that
    /// is cut (#1768).
    ///
    /// The entries of both indexes increase strictly, so the last entry of an
    /// index tells how long the file that it indexes is, and the last entry
    /// of a cut index is too small. Which of the two files is cut follows
    /// from the direction of the difference. Only the lengths of the files,
    /// the last entry of each index and the length of one detail record are
    /// read, so that loading a memory-mapped dictionary reads none of the
    /// files as a whole.
    ///
    /// `dict.wordsidx` can have more entries than `dict.vals`, and has in
    /// SudachiDict and CC-CEDICT: the builder writes the details of a row
    /// that it leaves out of the lexicon.
    ///
    /// # Returns
    ///
    /// `Ok(())` when the files are consistent, or an error that names the
    /// file that is cut.
    fn check_entries(&self) -> LinderaResult<()> {
        let counted = last_index_entry(VALS_IDX_FILE, &self.vals_idx)?.ok_or_else(|| {
            // The index of a dictionary without words has one entry, 0.
            damaged_file(VALS_IDX_FILE, "it is empty")
        })?;
        let (entries, rest) = self.vals_data.as_chunks::<{ WordEntry::SERIALIZED_LEN }>();
        let entries = entries.len();
        if !rest.is_empty() {
            return Err(damaged_file(
                VALS_FILE,
                format_args!(
                    "it has {} bytes, which is not a whole number of {}-byte entries",
                    self.vals_data.len(),
                    WordEntry::SERIALIZED_LEN
                ),
            ));
        }
        if entries < counted {
            return Err(damaged_file(
                VALS_FILE,
                format_args!("it has {entries} entries, but {VALS_IDX_FILE} counts {counted}"),
            ));
        }
        if entries > counted {
            return Err(damaged_file(
                VALS_IDX_FILE,
                format_args!("it counts {counted} entries, but {VALS_FILE} has {entries}"),
            ));
        }

        let words_len = self.words_data.len();
        let end = match last_index_entry(WORDS_IDX_FILE, &self.words_idx_data)? {
            None => 0,
            Some(offset) => match detail_blob_at(&self.words_data, offset) {
                Some(blob) => offset + 4 + blob.len(),
                None => {
                    return Err(damaged_file(
                        WORDS_FILE,
                        format_args!(
                            "it has {words_len} bytes, and ends before the last entry of {WORDS_IDX_FILE} does"
                        ),
                    ));
                }
            },
        };
        let words = self.word_count();
        if end < words_len {
            return Err(damaged_file(
                WORDS_IDX_FILE,
                format_args!(
                    "its {words} entries end at byte {end} of {WORDS_FILE}, which has {words_len} bytes"
                ),
            ));
        }
        if words < entries {
            return Err(damaged_file(
                WORDS_IDX_FILE,
                format_args!("it has {words} entries, but {VALS_FILE} has {entries}"),
            ));
        }
        Ok(())
    }

    /// Returns the word-id index (`dict.wordsidx`): one little-endian `u32`
    /// per word id, the byte offset of the word's entry in
    /// [`PrefixDictionary::words_data`].
    ///
    /// # Returns
    ///
    /// The index bytes, as loaded.
    #[inline]
    pub fn words_idx_data(&self) -> &[u8] {
        &self.words_idx_data
    }

    /// Returns the word detail records (`dict.words`): for each entry, a
    /// 4-byte little-endian length followed by that many bytes of NUL-joined
    /// fields.
    ///
    /// The bytes are read-only: an entry's details are validated as UTF-8 the
    /// first time they are read, and not again, which relies on the bytes
    /// staying as they were loaded. To use other bytes, load another
    /// dictionary.
    ///
    /// # Returns
    ///
    /// The detail records, as loaded.
    #[inline]
    pub fn words_data(&self) -> &[u8] {
        &self.words_data
    }

    /// Looks up a word's NUL-joined details, validating them as UTF-8 only
    /// on the first read of the word (#1393).
    ///
    /// # Arguments
    ///
    /// * `word_id` - The system word id.
    ///
    /// # Returns
    ///
    /// Whether the id has no slot, its entry is malformed, or its fields.
    #[inline]
    pub(crate) fn joined_details(&self, word_id: usize) -> JoinedDetails<'_> {
        // SAFETY: `detail_checks` is a private field, empty wherever a
        // `PrefixDictionary` is made (`load`, and `Clone`, which gives an
        // empty record), and used only here, with this dictionary's own
        // private `words_idx_data` and `words_data`, which nothing changes
        // after `load`. A memory-mapped file is assumed not to change while
        // it is mapped, as borrowing it as `&[u8]` already assumes.
        unsafe {
            recorded_joined_details(
                &self.words_idx_data,
                &self.words_data,
                &self.detail_checks,
                word_id,
            )
        }
    }

    /// Reads node `idx`'s `(base, check)` pair, raw (flag bits included).
    ///
    /// # Arguments
    ///
    /// * `idx` - Node index.
    ///
    /// # Returns
    ///
    /// The raw pair, or `None` when `idx` is out of range -- which for a
    /// well-formed trie never happens, and for a malformed one safely ends
    /// the search.
    #[inline(always)]
    fn node(&self, idx: u32) -> Option<(u32, u32)> {
        let off = self.nodes_start + (idx as usize) * NODE_LEN_BYTES;
        let bytes = self.trie_data.get(off..off + NODE_LEN_BYTES)?;
        Some((
            LittleEndian::read_u32(&bytes[0..4]),
            LittleEndian::read_u32(&bytes[4..8]),
        ))
    }

    /// Maps a character to its trie code.
    ///
    /// # Arguments
    ///
    /// * `c` - The character to map.
    ///
    /// # Returns
    ///
    /// The mapped code, or `None` when the character appears in no key.
    #[inline(always)]
    fn map_code(&self, c: char) -> Option<u32> {
        let ord = c as usize;
        if ord >= self.table_len {
            return None;
        }
        let off = TABLE_START + ord * 4;
        let code = LittleEndian::read_u32(self.trie_data.get(off..off + 4)?);
        (code != INVALID_CODE).then_some(code)
    }

    /// Maps a character to its trie code, using [`INVALID_CODE`] for
    /// characters that appear in no key.
    ///
    /// The lattice fills a per-sentence code buffer with this once per
    /// character, so overlapping prefix walks stop re-querying the code
    /// table for the same character (#942).
    ///
    /// # Arguments
    ///
    /// * `c` - The character to map.
    ///
    /// # Returns
    ///
    /// The mapped code, or [`INVALID_CODE`].
    #[inline(always)]
    pub(crate) fn map_code_or_invalid(&self, c: char) -> u32 {
        self.map_code(c).unwrap_or(INVALID_CODE)
    }

    /// Looks up the values run for trie key ordinal `key_ord`.
    ///
    /// # Arguments
    ///
    /// * `key_ord` - The trie value: the key's ordinal in sorted key order.
    ///
    /// # Returns
    ///
    /// The key's serialized `WordEntry` records, or `None` if either index is
    /// out of range (malformed input).
    #[inline(always)]
    fn entry_bytes(&self, key_ord: u32) -> Option<&[u8]> {
        let i = key_ord as usize * 4;
        let idx = self.vals_idx.get(i..i + 8)?;
        let start = LittleEndian::read_u32(&idx[0..4]) as usize;
        let end = LittleEndian::read_u32(&idx[4..8]) as usize;
        self.vals_data
            .get(start * WordEntry::SERIALIZED_LEN..end * WordEntry::SERIALIZED_LEN)
    }

    /// Returns the word entries for every key that is a prefix of `chars`.
    ///
    /// This is the tokenizer's hot path: one call per lattice-reachable
    /// position, yielding matches in ascending length order.
    ///
    /// # Arguments
    ///
    /// * `chars` - The sentence suffix starting at the query position.
    ///
    /// # Returns
    ///
    /// An iterator of `(serialized WordEntry records, chars consumed)`.
    #[inline]
    pub fn common_prefix_search<'a, 'b>(&'a self, chars: &'b [char]) -> CommonPrefixSearch<'a, 'b> {
        CommonPrefixSearch {
            dict: self,
            chars,
            pos: 0,
            walk: TrieWalk::at_root(self),
        }
    }

    /// [`Self::common_prefix_search`] over pre-mapped trie codes.
    ///
    /// The lattice maps every sentence character through
    /// [`Self::map_code_or_invalid`] once (in the same pass that fills its
    /// other per-char buffers) and hands each start position's suffix here,
    /// so overlapping walks skip the per-step code-table probe (#942).
    ///
    /// # Arguments
    ///
    /// * `codes` - Codes for the sentence suffix starting at the query
    ///   position, with [`INVALID_CODE`] marking unmapped characters.
    ///
    /// # Returns
    ///
    /// An iterator of `(serialized WordEntry records, chars consumed)`.
    #[inline]
    pub(crate) fn common_prefix_search_codes<'a, 'b>(
        &'a self,
        codes: &'b [u32],
    ) -> CommonPrefixSearchCodes<'a, 'b> {
        CommonPrefixSearchCodes {
            dict: self,
            codes,
            pos: 0,
            walk: TrieWalk::at_root(self),
        }
    }

    /// Returns the entries whose surface is a prefix of `s`, with byte-level
    /// end offsets.
    ///
    /// # Arguments
    ///
    /// * `s` - The query string.
    ///
    /// # Returns
    ///
    /// An iterator of `(end byte offset in s, entry)` pairs.
    pub fn prefix<'a>(&'a self, s: &'a str) -> impl Iterator<Item = (usize, WordEntry)> + 'a {
        // Match lengths come back in characters; convert through the byte
        // offset of each char boundary.
        let boundaries: Vec<usize> = s
            .char_indices()
            .map(|(byte_offset, _)| byte_offset)
            .chain(std::iter::once(s.len()))
            .collect();
        let chars: Vec<char> = s.chars().collect();
        let mut results: Vec<(usize, WordEntry)> = Vec::new();
        for (entries, end_char) in self.common_prefix_search_owned(&chars) {
            let end_byte = boundaries[end_char];
            for chunk in entries.as_chunks::<{ WordEntry::SERIALIZED_LEN }>().0 {
                results.push((end_byte, WordEntry::deserialize(chunk, true)));
            }
        }
        results.into_iter()
    }

    /// [`Self::common_prefix_search`] over a temporary char buffer, collecting
    /// eagerly so the buffer does not need to outlive the iterator.
    ///
    /// # Arguments
    ///
    /// * `chars` - The query characters.
    ///
    /// # Returns
    ///
    /// The collected `(entry bytes, chars consumed)` pairs.
    fn common_prefix_search_owned(&self, chars: &[char]) -> Vec<(&[u8], usize)> {
        self.common_prefix_search(chars).collect()
    }

    /// Returns the number of word ids this dictionary holds details for.
    ///
    /// The valid ids are `0..word_count()`; anything else has no slot in the
    /// index and yields [`crate::dictionary::DetailFields::empty`] from
    /// [`crate::dictionary::Dictionary::word_details_iter`].
    ///
    /// # Returns
    ///
    /// The entry count.
    #[inline]
    pub fn word_count(&self) -> usize {
        crate::util::words_idx_count(&self.words_idx_data)
    }

    /// Find `WordEntry`s with surface
    ///
    /// # Arguments
    ///
    /// * `surface` - The exact surface form to look up.
    ///
    /// # Returns
    ///
    /// All entries whose surface equals `surface`.
    pub fn find_surface(&self, surface: &str) -> Vec<WordEntry> {
        self.find_surface_iter(surface).collect()
    }

    /// Find `WordEntry`s with surface using lazy evaluation
    /// This iterator-based approach reduces memory allocations
    ///
    /// # Arguments
    ///
    /// * `surface` - The exact surface form to look up.
    ///
    /// # Returns
    ///
    /// An iterator over the matching entries.
    pub fn find_surface_iter<'a>(
        &'a self,
        surface: &'a str,
    ) -> impl Iterator<Item = WordEntry> + 'a {
        let chars: Vec<char> = surface.chars().collect();
        let char_count = chars.len();
        let mut entries: Vec<WordEntry> = Vec::new();
        for (bytes, end_char) in self.common_prefix_search_owned(&chars) {
            if end_char == char_count {
                for chunk in bytes.as_chunks::<{ WordEntry::SERIALIZED_LEN }>().0 {
                    entries.push(WordEntry::deserialize(chunk, true));
                }
            }
        }
        entries.into_iter()
    }

    /// Common prefix iterator using character array input.
    ///
    /// `end_char` counts characters consumed from `suffix` -- the natural
    /// unit for callers that index `&[char]` (the trainer's lattice does
    /// `pos + end_char`). The retired daachorse implementation returned byte
    /// lengths here, which silently misplaced edges for any non-ASCII text.
    ///
    /// # Arguments
    ///
    /// * `suffix` - The sentence suffix to match prefixes of.
    ///
    /// # Returns
    ///
    /// Matches for every dictionary key that is a prefix of `suffix`.
    pub fn common_prefix_iterator(&self, suffix: &[char]) -> Vec<Match> {
        let mut matches = Vec::new();
        for (bytes, end_char) in self.common_prefix_search(suffix) {
            for chunk in bytes.as_chunks::<{ WordEntry::SERIALIZED_LEN }>().0 {
                let word_entry = WordEntry::deserialize(chunk, true);
                matches.push(Match {
                    word_idx: WordIdx::new(word_entry.word_id().id()),
                    end_char,
                });
            }
        }
        matches
    }
}

/// Walk state shared by the common-prefix search iterators: the current node
/// index and its cached raw `base`, loaded when the node was entered so each
/// step reads exactly one node (#942 removed the per-step re-read of the
/// node the previous step had already fetched).
struct TrieWalk {
    /// Current trie node.
    node_idx: u32,
    /// The current node's raw `base` (leaf flag included).
    node_base: u32,
}

impl TrieWalk {
    /// Creates a walk positioned at the trie root.
    ///
    /// # Arguments
    ///
    /// * `dict` - The dictionary whose root to start from.
    ///
    /// # Returns
    ///
    /// A walk at node 0 with the load-time-cached root `base`.
    #[inline(always)]
    fn at_root(dict: &PrefixDictionary) -> TrieWalk {
        TrieWalk {
            node_idx: 0,
            node_base: dict.root_base,
        }
    }

    /// Follows the transition labeled `mc` from the current node.
    ///
    /// # Arguments
    ///
    /// * `dict` - The dictionary being walked.
    /// * `mc` - The mapped code of the next character.
    ///
    /// # Returns
    ///
    /// The child's raw `(base, check)` pair, or `None` when the walk ends
    /// (the current node is a leaf, the transition does not exist, or the
    /// bytes are malformed).
    #[inline(always)]
    fn advance(&mut self, dict: &PrefixDictionary, mc: u32) -> Option<(u32, u32)> {
        // A leaf stores its value in `base`, not a child offset, so it
        // has no children and the walk ends.
        if self.node_base & !OFFSET_MASK != 0 {
            return None;
        }
        let child_idx = (self.node_base & OFFSET_MASK) ^ mc;
        let (child_base, child_check) = dict.node(child_idx)?;
        if child_check & OFFSET_MASK != self.node_idx {
            return None;
        }
        self.node_idx = child_idx;
        self.node_base = child_base;
        Some((child_base, child_check))
    }
}

/// What one walk step produced, computed from the child's raw pair.
enum StepOutput<'a> {
    /// No key ends here; keep walking.
    Continue,
    /// Malformed bytes; end the search.
    Stop,
    /// A key ends here with these serialized `WordEntry` records.
    Yield(&'a [u8]),
}

/// Resolves a just-entered node's `(base, check)` pair to its step output.
///
/// # Arguments
///
/// * `dict` - The dictionary being walked.
/// * `child_base` - The entered node's raw `base`.
/// * `child_check` - The entered node's raw `check`.
///
/// # Returns
///
/// Whether the step yields a key's entries, continues, or stops.
#[inline(always)]
fn step_output<'a>(
    dict: &'a PrefixDictionary,
    child_base: u32,
    child_check: u32,
) -> StepOutput<'a> {
    if child_base & !OFFSET_MASK != 0 {
        // The node itself is a leaf: its base is the value.
        return match dict.entry_bytes(child_base & OFFSET_MASK) {
            Some(entries) => StepOutput::Yield(entries),
            None => StepOutput::Stop,
        };
    }
    if child_check & !OFFSET_MASK != 0 {
        // The node has a leaf child reached by the end marker, whose
        // code is 0, so the child index is just the base.
        let leaf_idx = child_base & OFFSET_MASK;
        return match dict
            .node(leaf_idx)
            .and_then(|(leaf_base, _)| dict.entry_bytes(leaf_base & OFFSET_MASK))
        {
            Some(entries) => StepOutput::Yield(entries),
            None => StepOutput::Stop,
        };
    }
    StepOutput::Continue
}

/// Iterator over the dictionary keys that are prefixes of a query.
///
/// Mirrors crawdad 0.4's `CommonPrefixSearchIter` step for step, but walks
/// the serialized bytes directly with bounds-checked reads.
pub struct CommonPrefixSearch<'a, 'b> {
    /// The dictionary being searched.
    dict: &'a PrefixDictionary,
    /// The query characters.
    chars: &'b [char],
    /// Characters consumed so far.
    pos: usize,
    /// Walk state (current node and its cached `base`).
    walk: TrieWalk,
}

impl<'a> Iterator for CommonPrefixSearch<'a, '_> {
    type Item = (&'a [u8], usize);

    /// Advances to the next key that is a prefix of the query.
    ///
    /// # Returns
    ///
    /// The key's serialized `WordEntry` records and the number of characters
    /// consumed, or `None` when no further prefix matches.
    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        while self.pos < self.chars.len() {
            let mc = self.dict.map_code(self.chars[self.pos])?;
            let (child_base, child_check) = self.walk.advance(self.dict, mc)?;
            self.pos += 1;

            match step_output(self.dict, child_base, child_check) {
                StepOutput::Continue => {}
                StepOutput::Stop => return None,
                StepOutput::Yield(entries) => return Some((entries, self.pos)),
            }
        }
        None
    }
}

/// [`CommonPrefixSearch`] over pre-mapped trie codes instead of characters.
///
/// See [`PrefixDictionary::common_prefix_search_codes`].
pub(crate) struct CommonPrefixSearchCodes<'a, 'b> {
    /// The dictionary being searched.
    dict: &'a PrefixDictionary,
    /// The query's pre-mapped codes ([`INVALID_CODE`] = unmapped).
    codes: &'b [u32],
    /// Codes consumed so far.
    pos: usize,
    /// Walk state (current node and its cached `base`).
    walk: TrieWalk,
}

impl<'a> Iterator for CommonPrefixSearchCodes<'a, '_> {
    type Item = (&'a [u8], usize);

    /// Advances to the next key that is a prefix of the query.
    ///
    /// # Returns
    ///
    /// The key's serialized `WordEntry` records and the number of codes
    /// consumed, or `None` when no further prefix matches.
    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        while self.pos < self.codes.len() {
            let mc = self.codes[self.pos];
            if mc == INVALID_CODE {
                return None;
            }
            let (child_base, child_check) = self.walk.advance(self.dict, mc)?;
            self.pos += 1;

            match step_output(self.dict, child_base, child_check) {
                StepOutput::Continue => {}
                StepOutput::Stop => return None,
                StepOutput::Yield(entries) => return Some((entries, self.pos)),
            }
        }
        None
    }
}

/// Builds the "declared size is implausible" load error.
///
/// # Returns
///
/// A deserialize error describing an arithmetic overflow in the headers.
fn implausible_size() -> LinderaError {
    damaged_file(TRIE_FILE, "it declares an implausible size")
}

/// Returns the last entry of an index file, `dict.valsidx` or
/// `dict.wordsidx`.
///
/// # Arguments
///
/// * `name` - The name of the file, for the error.
/// * `index` - The content of the file: little-endian `u32` entries.
///
/// # Returns
///
/// The entry, `None` for an index without entries, or an error if the file
/// ends inside an entry.
fn last_index_entry(name: &str, index: &[u8]) -> LinderaResult<Option<usize>> {
    let (entries, rest) = index.as_chunks::<4>();
    if !rest.is_empty() {
        return Err(damaged_file(
            name,
            format_args!(
                "it has {} bytes, which is not a whole number of 4-byte entries",
                index.len()
            ),
        ));
    }
    Ok(entries
        .last()
        .map(|entry| u32::from_le_bytes(*entry) as usize))
}

/// rkyv adapter storing a daachorse automaton as its serialized bytes.
pub struct DoubleArrayArchiver;

impl ArchiveWith<DoubleArrayAhoCorasick<u32>> for DoubleArrayArchiver {
    type Archived = rkyv::vec::ArchivedVec<u8>;
    type Resolver = rkyv::vec::VecResolver;

    /// Resolves the archived byte vector for the automaton.
    fn resolve_with(
        field: &DoubleArrayAhoCorasick<u32>,
        resolver: Self::Resolver,
        out: Place<Self::Archived>,
    ) {
        let bytes = field.serialize();
        rkyv::vec::ArchivedVec::resolve_from_slice(&bytes, resolver, out);
    }
}

impl<S: Fallible + rkyv::ser::Writer + rkyv::ser::Allocator + ?Sized>
    SerializeWith<DoubleArrayAhoCorasick<u32>, S> for DoubleArrayArchiver
{
    /// Serializes the automaton as a byte vector.
    fn serialize_with(
        field: &DoubleArrayAhoCorasick<u32>,
        serializer: &mut S,
    ) -> Result<Self::Resolver, S::Error> {
        let bytes = field.serialize();
        rkyv::vec::ArchivedVec::serialize_from_slice(&bytes, serializer)
    }
}

impl<D: Fallible<Error: Source> + ?Sized>
    DeserializeWith<rkyv::vec::ArchivedVec<u8>, DoubleArrayAhoCorasick<u32>, D>
    for DoubleArrayArchiver
{
    /// Deserialize the archived byte vector into a `DoubleArrayAhoCorasick`.
    ///
    /// # Returns
    ///
    /// The deserialized `DoubleArrayAhoCorasick`, or an error if deserialization fails.
    fn deserialize_with(
        archived: &rkyv::vec::ArchivedVec<u8>,
        _deserializer: &mut D,
    ) -> Result<DoubleArrayAhoCorasick<u32>, D::Error> {
        let (da, _) = DoubleArrayAhoCorasick::deserialize(archived.as_slice()).map_err(|err| {
            D::Error::new(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                err.to_string(),
            ))
        })?;
        Ok(da)
    }
}

/// serde adapter storing a daachorse automaton as its serialized bytes.
mod double_array_serde {
    use daachorse::DoubleArrayAhoCorasick;
    use serde::{Deserialize, Deserializer, Serializer};

    /// Serializes the automaton as bytes.
    ///
    /// # Arguments
    ///
    /// * `da` - The automaton to serialize.
    /// * `serializer` - The serde serializer.
    ///
    /// # Returns
    ///
    /// The serializer's output.
    pub fn serialize<S>(da: &DoubleArrayAhoCorasick<u32>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let bytes = da.serialize();
        serializer.serialize_bytes(&bytes)
    }

    /// Deserializes an automaton from bytes, validating them.
    ///
    /// # Arguments
    ///
    /// * `deserializer` - The serde deserializer.
    ///
    /// # Returns
    ///
    /// The automaton, or an error for malformed bytes.
    pub fn deserialize<'de, D>(deserializer: D) -> Result<DoubleArrayAhoCorasick<u32>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let bytes: Vec<u8> = Deserialize::deserialize(deserializer)?;
        let (da, _) = DoubleArrayAhoCorasick::deserialize(&bytes)
            .map_err(|err| serde::de::Error::custom(err.to_string()))?;
        Ok(da)
    }
}

/// The user prefix dictionary: a daachorse Aho-Corasick automaton.
///
/// The field sequence is byte-for-byte the sequence the pre-v6
/// `PrefixDictionary` archived (`da`, `vals_data`, `words_idx_data`,
/// `words_data`, `is_system`). rkyv 0.8 archives structurally, without type
/// names, so keeping the sequence is what lets every previously-built user
/// dictionary `.bin` keep loading. Do not add, remove or reorder fields
/// without bumping the dictionary format version and rebuilding the committed
/// `.bin` fixtures. The one exception is `detail_checks`, last: it is skipped
/// by rkyv, which archives a skipped field as `()`, so the archived bytes are
/// those of the five fields before it (#1393).
#[derive(Clone, Serialize, Deserialize, Archive, RkyvSerialize, RkyvDeserialize)]
pub struct UserPrefixDictionary {
    /// The Aho-Corasick automaton over surface forms.
    #[serde(with = "self::double_array_serde")]
    #[rkyv(with = DoubleArrayArchiver)]
    pub da: DoubleArrayAhoCorasick<u32>,
    /// The values file: `WordEntry` records back to back.
    pub vals_data: Data,
    /// Byte offsets into `words_data`, one `u32` per word id. Private, like
    /// `words_data`, so that the bytes cannot change behind `detail_checks`.
    words_idx_data: Data,
    /// Word detail records.
    words_data: Data,
    /// Always `false`; retained because the archived field sequence must not
    /// change (see the type-level comment).
    pub is_system: bool,
    /// The entries of `words_data` already validated as UTF-8. Neither
    /// archived nor serialized: a loaded dictionary starts with an empty
    /// record.
    #[serde(skip)]
    #[rkyv(with = rkyv::with::Skip)]
    detail_checks: DetailChecks,
}

impl UserPrefixDictionary {
    /// Decode the `(offset, count)` pair stored in the double-array value.
    ///
    /// The word-id offset lives in the high 24 bits and the per-surface
    /// variant count in the low 8 bits (up to 255 variants). The legacy 5-bit
    /// encoding was retired in v4.0.0; user `.bin` files built with v3 must
    /// be rebuilt from CSV.
    ///
    /// # Arguments
    ///
    /// * `val` - The packed automaton value.
    ///
    /// # Returns
    ///
    /// The `(offset, count)` pair.
    #[inline]
    pub fn decode_val(&self, val: u32) -> (u32, u32) {
        (val >> 8u32, val & ((1u32 << 8) - 1u32))
    }

    /// Returns the number of word ids this user dictionary holds details for.
    ///
    /// The valid ids are `0..word_count()`; anything else has no slot in the
    /// index and yields the `UNK` sentinel from
    /// [`crate::dictionary::UserDictionary::word_details_iter`].
    ///
    /// # Returns
    ///
    /// The entry count.
    #[inline]
    pub fn word_count(&self) -> usize {
        crate::util::words_idx_count(&self.words_idx_data)
    }

    /// Load a `UserPrefixDictionary` from raw binary data.
    ///
    /// The automaton bytes are always run through daachorse's validating
    /// deserializer: user dictionaries come from the filesystem or from
    /// callers, never from this crate's own build pipeline, so there is no
    /// trusted path.
    ///
    /// # Arguments
    ///
    /// * `da_data` - Serialized automaton bytes.
    /// * `vals_data` - Values data bytes.
    /// * `words_idx_data` - Word index data bytes.
    /// * `words_data` - Words data bytes.
    ///
    /// # Returns
    ///
    /// A `UserPrefixDictionary`, or an error if deserialization fails.
    pub fn load(
        da_data: impl Into<Data>,
        vals_data: impl Into<Data>,
        words_idx_data: impl Into<Data>,
        words_data: impl Into<Data>,
    ) -> LinderaResult<UserPrefixDictionary> {
        let da_bytes = da_data.into();
        let da = DoubleArrayAhoCorasick::deserialize(&da_bytes[..])
            .map_err(|err| {
                LinderaErrorKind::Deserialize.with_error(anyhow::anyhow!(err.to_string()))
            })?
            .0;

        Ok(UserPrefixDictionary {
            da,
            vals_data: vals_data.into(),
            words_idx_data: words_idx_data.into(),
            words_data: words_data.into(),
            is_system: false,
            detail_checks: DetailChecks::default(),
        })
    }

    /// Returns the word-id index: one little-endian `u32` per word id, the
    /// byte offset of the word's entry in
    /// [`UserPrefixDictionary::words_data`].
    ///
    /// # Returns
    ///
    /// The index bytes, as loaded.
    #[inline]
    pub fn words_idx_data(&self) -> &[u8] {
        &self.words_idx_data
    }

    /// Returns the word detail records: for each entry, a 4-byte
    /// little-endian length followed by that many bytes of NUL-joined fields.
    ///
    /// The bytes are read-only: an entry's details are validated as UTF-8 the
    /// first time they are read, and not again, which relies on the bytes
    /// staying as they were loaded. To use other bytes, load another
    /// dictionary.
    ///
    /// # Returns
    ///
    /// The detail records, as loaded.
    #[inline]
    pub fn words_data(&self) -> &[u8] {
        &self.words_data
    }

    /// Looks up a word's NUL-joined details, validating them as UTF-8 only
    /// on the first read of the word (#1393).
    ///
    /// # Arguments
    ///
    /// * `word_id` - The user-dictionary word id.
    ///
    /// # Returns
    ///
    /// Whether the id has no slot, its entry is malformed, or its fields.
    #[inline]
    pub(crate) fn joined_details(&self, word_id: usize) -> JoinedDetails<'_> {
        // SAFETY: `detail_checks` is a private field, empty wherever a
        // `UserPrefixDictionary` is made (`load`, `Clone`, and rkyv and serde
        // deserialization, which skip it and use `Default`), and used only
        // here, with this dictionary's own private `words_idx_data` and
        // `words_data`, which nothing changes after the dictionary is made.
        unsafe {
            recorded_joined_details(
                &self.words_idx_data,
                &self.words_data,
                &self.detail_checks,
                word_id,
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use daachorse::DoubleArrayAhoCorasickBuilder;

    use super::*;
    use crate::viterbi::{LexType, WordId};

    fn entry(word_id: u32, cost: i16) -> WordEntry {
        WordEntry::new(WordId::new(LexType::System, word_id), cost, 0, 0)
    }

    fn sample_map() -> BTreeMap<String, Vec<WordEntry>> {
        let mut map = BTreeMap::new();
        map.insert("世界".to_string(), vec![entry(0, 10)]);
        map.insert("世界中".to_string(), vec![entry(1, 20), entry(2, 30)]);
        map.insert("世論調査".to_string(), vec![entry(3, 40)]);
        map.insert("統計調査".to_string(), vec![entry(4, 50)]);
        map
    }

    /// The contents of the five files of a dictionary of `sample_map`, in the
    /// order of the arguments of `PrefixDictionary::load`.
    fn sample_files() -> [Vec<u8>; 5] {
        let map = sample_map();
        let (trie, vals_idx) = PrefixDictionary::serialize_trie(&map).unwrap();
        let mut vals = Vec::new();
        for entry in map.values().flatten() {
            entry.serialize(&mut vals).unwrap();
        }
        let mut words_idx = Vec::new();
        let mut words = Vec::new();
        for _ in 0..vals.len() / WordEntry::SERIALIZED_LEN {
            words_idx.extend_from_slice(&(words.len() as u32).to_le_bytes());
            words.extend_from_slice(&6u32.to_le_bytes());
            words.extend_from_slice("名詞".as_bytes());
        }
        [trie, vals_idx, vals, words_idx, words]
    }

    /// The message of the error that loading `files` fails with.
    fn load_error([trie, vals_idx, vals, words_idx, words]: [Vec<u8>; 5]) -> String {
        match PrefixDictionary::load(trie, vals_idx, vals, words_idx, words) {
            Ok(_) => panic!("the dictionary was loaded"),
            Err(err) => err.to_string(),
        }
    }

    /// The load-bearing round-trip: the in-place view must return exactly
    /// what crawdad's own search returns on the same serialized bytes. This
    /// is the test that fails loudly if crawdad's byte layout ever changes.
    #[test]
    fn trie_view_matches_crawdad_search() {
        let map = sample_map();
        let keys: Vec<&str> = map.keys().map(|k| k.as_str()).collect();
        let reference = crawdad::Trie::from_keys(keys.iter().copied()).unwrap();

        let dict = PrefixDictionary::from_word_entry_map(&map).unwrap();

        for haystack in ["世界中で世論調査", "統計調査だ", "無関係な文", "世", ""]
        {
            let chars: Vec<char> = haystack.chars().collect();
            for start in 0..=chars.len() {
                let expected: Vec<(u32, usize)> = reference
                    .common_prefix_search(chars[start..].iter().copied())
                    .collect();
                let actual: Vec<(usize, usize)> = dict
                    .common_prefix_search(&chars[start..])
                    .map(|(bytes, end)| (bytes.len() / WordEntry::SERIALIZED_LEN, end))
                    .collect();

                assert_eq!(actual.len(), expected.len(), "at {haystack:?}[{start}..]");
                for ((key_ord, exp_end), (n_entries, act_end)) in expected.iter().zip(actual.iter())
                {
                    assert_eq!(exp_end, act_end);
                    // The run length must match the map's entry count for the
                    // key crawdad says matched.
                    let surface: String = chars[start..start + exp_end].iter().collect();
                    assert_eq!(
                        map[&surface].len(),
                        *n_entries,
                        "run length for key ordinal {key_ord}"
                    );
                }
            }
        }
    }

    #[test]
    fn common_prefix_search_codes_matches_chars() {
        let dict = PrefixDictionary::from_word_entry_map(&sample_map()).unwrap();

        // Includes unmapped characters (ASCII, kana absent from the keys)
        // to exercise the INVALID_CODE early-out.
        for haystack in ["世界中で世論調査", "統計調査だ", "a世界", "世", ""] {
            let chars: Vec<char> = haystack.chars().collect();
            let codes: Vec<u32> = chars.iter().map(|&c| dict.map_code_or_invalid(c)).collect();
            for start in 0..=chars.len() {
                let expected: Vec<(&[u8], usize)> =
                    dict.common_prefix_search(&chars[start..]).collect();
                let actual: Vec<(&[u8], usize)> =
                    dict.common_prefix_search_codes(&codes[start..]).collect();
                assert_eq!(expected, actual, "at {haystack:?}[{start}..]");
            }
        }
    }

    #[test]
    fn find_surface_returns_all_variants() {
        let dict = PrefixDictionary::from_word_entry_map(&sample_map()).unwrap();

        let entries = dict.find_surface("世界中");
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].word_cost(), 20);
        assert_eq!(entries[1].word_cost(), 30);

        assert!(dict.find_surface("世論").is_empty());
        assert!(dict.find_surface("未知語").is_empty());
    }

    #[test]
    fn prefix_returns_byte_offsets() {
        let dict = PrefixDictionary::from_word_entry_map(&sample_map()).unwrap();

        let results: Vec<(usize, WordEntry)> = dict.prefix("世界中で").collect();
        // "世界" (6 bytes) and then "世界中" (9 bytes), three entries total.
        assert_eq!(results.len(), 3);
        assert_eq!(results[0].0, 6);
        assert_eq!(results[1].0, 9);
        assert_eq!(results[2].0, 9);
    }

    #[test]
    fn common_prefix_iterator_counts_characters() {
        let dict = PrefixDictionary::from_word_entry_map(&sample_map()).unwrap();

        let chars: Vec<char> = "世界中".chars().collect();
        let matches = dict.common_prefix_iterator(&chars);
        // "世界" consumes 2 chars, "世界中" consumes 3 -- in characters, not
        // bytes (the retired implementation returned 6 and 9 here).
        assert_eq!(matches.len(), 3);
        assert_eq!(matches[0].end_char, 2);
        assert_eq!(matches[1].end_char, 3);
        assert_eq!(matches[2].end_char, 3);
    }

    #[test]
    fn load_rejects_truncated_trie() {
        let whole = sample_files()[0].len();
        for length in [whole - 3, 2] {
            let mut files = sample_files();
            files[0].truncate(length);
            let message = load_error(files);
            assert!(
                message.contains("dict.trie is cut or damaged: it "),
                "{length}: {message}"
            );
        }
    }

    /// Files that are cut in the same way, as when a disk fills up, agree with
    /// each other. What the files before them hold tells that they are cut.
    #[test]
    fn load_rejects_several_empty_files() {
        for (first, expected) in [
            (1, "dict.valsidx is cut or damaged: it is empty"),
            (
                3,
                "dict.wordsidx is cut or damaged: it has 0 entries, but dict.vals has 5",
            ),
        ] {
            let mut files = sample_files();
            files[first..].iter_mut().for_each(Vec::clear);
            let message = load_error(files);
            assert!(message.contains(expected), "{first}: {message}");
        }
    }

    /// Bytes after the last whole entry, which no cut leaves.
    #[test]
    fn load_rejects_a_part_of_an_entry() {
        for (index, name) in [(1, "dict.valsidx"), (2, "dict.vals"), (3, "dict.wordsidx")] {
            let mut files = sample_files();
            files[index].push(0);
            let message = load_error(files);
            assert!(
                message.contains(&format!("{name} is cut or damaged: it has "))
                    && message.contains("which is not a whole number of "),
                "{name}: {message}"
            );
        }
    }

    /// A dictionary without words has an index with one entry, and three
    /// empty files.
    #[test]
    fn load_accepts_a_dictionary_without_words() {
        let (trie, vals_idx) = PrefixDictionary::serialize_trie(&BTreeMap::new()).unwrap();
        let dict =
            PrefixDictionary::load(trie, vals_idx, Vec::new(), Vec::new(), Vec::new()).unwrap();
        assert_eq!(dict.word_count(), 0);
        assert!(dict.find_surface("世界").is_empty());
    }

    #[test]
    fn load_rejects_absurd_table_length() {
        // A table length claiming more entries than the file could hold must
        // be rejected up front, not fed to an allocator.
        let mut data = Vec::new();
        data.extend_from_slice(&u32::MAX.to_le_bytes());
        data.extend_from_slice(&[0u8; 16]);
        let mut files = sample_files();
        files[0] = data;
        let message = load_error(files);
        assert!(
            message.contains("dict.trie is cut or damaged: it "),
            "{message}"
        );
    }

    #[test]
    fn corrupted_nodes_yield_no_matches_without_panicking() {
        let [trie_bytes, vals_idx, vals, words_idx, words] = sample_files();

        let whole = PrefixDictionary::from_word_entry_map(&sample_map()).unwrap();

        // Flip bytes throughout the node array, and not in the headers, which
        // `load` checks; every lookup must stay panic-free (bounds-checked
        // reads make garbage "no match").
        for step in [1usize, 3, 7, 13] {
            let mut corrupted = trie_bytes.clone();
            let len = corrupted.len();
            for i in (whole.nodes_start..len).step_by(step) {
                corrupted[i] ^= 0xa5;
            }
            let dict = PrefixDictionary::load(
                corrupted,
                vals_idx.clone(),
                vals.clone(),
                words_idx.clone(),
                words.clone(),
            )
            .unwrap();
            let chars: Vec<char> = "世界中で統計調査".chars().collect();
            for start in 0..chars.len() {
                for _ in dict.common_prefix_search(&chars[start..]) {}
            }
        }
    }

    #[test]
    fn serialize_trie_rejects_nul_in_surface() {
        let mut map = BTreeMap::new();
        map.insert("a\0b".to_string(), vec![entry(0, 0)]);
        assert!(PrefixDictionary::serialize_trie(&map).is_err());
    }

    #[test]
    fn empty_dictionary_matches_nothing() {
        let dict = PrefixDictionary::from_word_entry_map(&BTreeMap::new()).unwrap();
        let chars: Vec<char> = "何か".chars().collect();
        assert_eq!(dict.common_prefix_search(&chars).count(), 0);
    }

    #[test]
    fn user_dictionary_load_validates_da_bytes() {
        let keyset: Vec<(&[u8], u32)> = vec![(b"a", 0), (b"ab", 1), (b"b", 2)];
        let da = DoubleArrayAhoCorasickBuilder::new()
            .build_with_values(keyset)
            .unwrap();
        let da_bytes = da.serialize();

        let dict = UserPrefixDictionary::load(
            da_bytes.clone(),
            Vec::<u8>::new(),
            Vec::<u8>::new(),
            Vec::<u8>::new(),
        )
        .unwrap();
        assert_eq!(dict.da.find_overlapping_iter("ab").count(), 3);

        // Truncated bytes must be rejected by the validating deserializer,
        // not panic or read out of bounds.
        let mut truncated = da_bytes;
        truncated.truncate(4);
        assert!(
            UserPrefixDictionary::load(
                truncated,
                Vec::<u8>::new(),
                Vec::<u8>::new(),
                Vec::<u8>::new()
            )
            .is_err()
        );
    }

    /// The detail records of two entries, as `dict.wordsidx` and
    /// `dict.words` bytes: entry 0 is valid, and entry 1 ends in a byte that
    /// is not UTF-8.
    fn valid_and_invalid_details() -> (Vec<u8>, Vec<u8>) {
        let mut words_idx_data = Vec::new();
        let mut words_data = Vec::new();
        for blob in ["名詞\0一般".as_bytes(), b"ok\0\xff"] {
            words_idx_data.extend_from_slice(&(words_data.len() as u32).to_le_bytes());
            words_data.extend_from_slice(&(blob.len() as u32).to_le_bytes());
            words_data.extend_from_slice(blob);
        }
        (words_idx_data, words_data)
    }

    /// A system dictionary with no surfaces and the given detail records.
    fn system_dictionary_with_details(
        words_idx_data: Vec<u8>,
        words_data: Vec<u8>,
    ) -> PrefixDictionary {
        let (trie, vals_idx) = PrefixDictionary::serialize_trie(&BTreeMap::new()).unwrap();
        PrefixDictionary::load(trie, vals_idx, Vec::<u8>::new(), words_idx_data, words_data)
            .unwrap()
    }

    /// A user dictionary with one dummy surface and the given detail records.
    fn user_dictionary_with_details(
        words_idx_data: Vec<u8>,
        words_data: Vec<u8>,
    ) -> UserPrefixDictionary {
        let da = DoubleArrayAhoCorasickBuilder::new()
            .build_with_values([("x", 0u32)])
            .unwrap();
        UserPrefixDictionary::load(da.serialize(), Vec::<u8>::new(), words_idx_data, words_data)
            .unwrap()
    }

    /// What a `joined_details` lookup found, owned, for the assertions.
    fn found(found: JoinedDetails<'_>) -> Result<String, &'static str> {
        match found {
            JoinedDetails::Fields(joined, _) => Ok(joined.to_string()),
            JoinedDetails::Malformed => Err("malformed"),
            JoinedDetails::NoSlot => Err("no slot"),
        }
    }

    /// Reads entry 0 of `valid_and_invalid_details` twice and checks that
    /// the first read records it.
    fn assert_valid_entry_recorded(
        name: &str,
        read: &dyn Fn(usize) -> Result<String, &'static str>,
        recorded: &dyn Fn(usize) -> bool,
    ) {
        let expected = Ok("名詞\0一般".to_string());
        assert!(!recorded(0), "{name}: recorded before the first read");
        assert_eq!(read(0), expected, "{name}: first read");
        assert!(recorded(0), "{name}: not recorded after the first read");
        assert_eq!(read(0), expected, "{name}: second read");
    }

    /// Reads entry 1 of `valid_and_invalid_details` twice and checks that it
    /// fails both times and is never recorded.
    fn assert_malformed_entry_not_recorded(
        name: &str,
        read: &dyn Fn(usize) -> Result<String, &'static str>,
        recorded: &dyn Fn(usize) -> bool,
    ) {
        assert_eq!(read(1), Err("malformed"), "{name}: first read");
        // Checked before the second read: a recorded malformed entry would
        // be converted without validation.
        assert!(!recorded(1), "{name}: recorded after a failed read");
        assert_eq!(read(1), Err("malformed"), "{name}: second read");
        assert!(!recorded(1), "{name}: recorded after two failed reads");
    }

    /// A valid entry is validated by its first read and recorded, and reads
    /// the same afterwards; a clone starts with an empty record (#1393).
    #[test]
    fn joined_details_records_a_valid_entry_on_its_first_read() {
        let (words_idx_data, words_data) = valid_and_invalid_details();

        let system = system_dictionary_with_details(words_idx_data.clone(), words_data.clone());
        assert_valid_entry_recorded(
            "system",
            &|word_id| found(system.joined_details(word_id)),
            &|word_id| system.detail_checks.is_recorded(word_id),
        );
        let clone = system.clone();
        assert_valid_entry_recorded(
            "system clone",
            &|word_id| found(clone.joined_details(word_id)),
            &|word_id| clone.detail_checks.is_recorded(word_id),
        );

        let user = user_dictionary_with_details(words_idx_data, words_data);
        assert_valid_entry_recorded(
            "user",
            &|word_id| found(user.joined_details(word_id)),
            &|word_id| user.detail_checks.is_recorded(word_id),
        );
    }

    /// An entry that is not valid UTF-8 is never recorded, so every read of
    /// it is validated, and fails, again (#1393).
    #[test]
    fn joined_details_never_records_a_malformed_entry() {
        let (words_idx_data, words_data) = valid_and_invalid_details();

        let system = system_dictionary_with_details(words_idx_data.clone(), words_data.clone());
        assert_malformed_entry_not_recorded(
            "system",
            &|word_id| found(system.joined_details(word_id)),
            &|word_id| system.detail_checks.is_recorded(word_id),
        );

        let user = user_dictionary_with_details(words_idx_data, words_data);
        assert_malformed_entry_not_recorded(
            "user",
            &|word_id| found(user.joined_details(word_id)),
            &|word_id| user.detail_checks.is_recorded(word_id),
        );
    }
}
