//! A dictionary and a user dictionary loaded from the contents of their files
//! must behave as the ones loaded from the files themselves (#1741).

use std::borrow::Cow;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

use lindera::dictionary::{
    Dictionary, DictionaryBuilder, Metadata, UserDictionary, load_dictionary,
    load_dictionary_from_bytes, load_user_dictionary, load_user_dictionary_bin_from_bytes,
    load_user_dictionary_for, load_user_dictionary_from_bytes, load_user_dictionary_from_bytes_for,
};
use lindera::mode::Mode;
use lindera::segmenter::Segmenter;

const CHAR_DEF: &str = "\
DEFAULT 0 1 0
SPACE 0 1 0
KANJI 0 0 2
0x0020 SPACE
0x4E00..0x9FFF KANJI
";

const UNK_DEF: &str = "\
DEFAULT,0,0,10000,補助記号,一般,*,*,*,*,*,*,*
SPACE,0,0,10000,空白,*,*,*,*,*,*,*,*
KANJI,0,0,10000,名詞,一般,*,*,*,*,*,*,*
";

/// Two entries that together spell the surface of the user entry.
const LEX_CSV: &str = "\
東京,1,1,0,名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トウキョウ
都,1,1,0,名詞,接尾,地域,*,*,*,都,ト,ト
";

/// The context IDs 0 and 1 are valid; a word costs 100 to connect.
const MATRIX_DEF: &str = "\
2 2
0 0 100
0 1 100
1 0 100
1 1 100
";

/// A user entry in the simple format: the metadata gives its context IDs, its
/// cost and the fields that the row does not have.
const USER_CSV: &str = "東京都,カスタム名詞,トウキョウト\n";

/// A second row whose left context ID the matrix does not have.
const USER_CSV_OUT_OF_RANGE: &str = "\
東京都,1,1,-1000,名詞,固有名詞,地域,一般,*,*,東京都,トウキョウト,トウキョウト
京都,2,1,-1000,名詞,固有名詞,地域,一般,*,*,京都,キョウト,キョウト
";

/// Text with system words, an unknown word and the surface of the user entry.
const TEXT: &str = "東京都 東京 大阪";

/// The metadata of the fixture dictionary. The defaults of a row of a user
/// dictionary are not those of `Metadata::default()`, so a user dictionary
/// that is built with other metadata differs.
fn metadata() -> Metadata {
    Metadata {
        default_left_context_id: 1,
        default_right_context_id: 1,
        default_field_value: "-".to_string(),
        ..Default::default()
    }
}

/// Builds the fixture dictionary into a fresh directory.
fn build_dictionary() -> tempfile::TempDir {
    let source = tempfile::tempdir().unwrap();
    fs::write(source.path().join("char.def"), CHAR_DEF).unwrap();
    fs::write(source.path().join("unk.def"), UNK_DEF).unwrap();
    fs::write(source.path().join("lex.csv"), LEX_CSV).unwrap();
    fs::write(source.path().join("matrix.def"), MATRIX_DEF).unwrap();

    let output = tempfile::tempdir().unwrap();
    DictionaryBuilder::new(metadata())
        .build_dictionary(source.path(), output.path())
        .unwrap();
    output
}

/// Reads every file of `dir`, as a program would for a dictionary it has in
/// an archive.
fn read_files(dir: &Path) -> HashMap<String, Vec<u8>> {
    fs::read_dir(dir)
        .unwrap()
        .map(|entry| {
            let entry = entry.unwrap();
            let name = entry.file_name().into_string().unwrap();
            (name, fs::read(entry.path()).unwrap())
        })
        .collect()
}

/// Segments [`TEXT`], and returns the surface and the details of each token.
fn tokens(
    dictionary: Dictionary,
    user_dictionary: Option<UserDictionary>,
) -> Vec<(String, Vec<String>)> {
    let segmenter = Segmenter::try_new(Mode::Normal, dictionary, user_dictionary).unwrap();
    segmenter
        .segment(Cow::Borrowed(TEXT))
        .unwrap()
        .iter_mut()
        .map(|token| {
            let details = token.details().iter().map(|d| d.to_string()).collect();
            (token.surface.to_string(), details)
        })
        .collect()
}

#[test]
fn a_dictionary_from_bytes_gives_the_tokens_of_its_directory() {
    let dir = build_dictionary();
    let from_path = tokens(load_dictionary(dir.path().to_str().unwrap()).unwrap(), None);
    assert_eq!(from_path[0].0, "東京");
    assert_eq!(from_path[0].1[7], "トウキョウ");

    let from_bytes = tokens(
        load_dictionary_from_bytes(read_files(dir.path())).unwrap(),
        None,
    );
    assert_eq!(from_bytes, from_path);
}

#[test]
fn a_user_dictionary_from_bytes_gives_the_tokens_of_its_file() {
    let dir = build_dictionary();
    let dictionary = load_dictionary(dir.path().to_str().unwrap()).unwrap();
    let files = tempfile::tempdir().unwrap();
    let csv = files.path().join("user.csv");
    let bin = files.path().join("user.bin");
    fs::write(&csv, USER_CSV).unwrap();
    DictionaryBuilder::new((*dictionary.metadata).clone())
        .build_user_dictionary(&csv, &bin)
        .unwrap();

    let metadata = &dictionary.metadata;
    let with = |user_dictionary| tokens(dictionary.clone(), Some(user_dictionary));
    let expected = with(load_user_dictionary(csv.to_str().unwrap(), metadata).unwrap());
    assert_eq!(expected[0].0, "東京都");
    let mut details = vec!["-"; 7];
    details.extend(["カスタム名詞", "トウキョウト"]);
    assert_eq!(expected[0].1, details);

    let csv = fs::read(&csv).unwrap();
    assert_eq!(
        with(load_user_dictionary_from_bytes(&csv, metadata).unwrap()),
        expected
    );
    assert_eq!(
        with(load_user_dictionary_from_bytes_for(&csv, &dictionary).unwrap()),
        expected
    );
    let bin = fs::read(&bin).unwrap();
    assert_eq!(
        with(load_user_dictionary_bin_from_bytes(&bin).unwrap()),
        expected
    );
}

/// Only the function that takes the system dictionary can check a row against
/// its connection matrix. Its error is that of `load_user_dictionary_for`.
#[test]
fn a_user_dictionary_for_a_dictionary_is_checked_against_its_matrix() {
    let dir = build_dictionary();
    let dictionary = load_dictionary(dir.path().to_str().unwrap()).unwrap();
    let csv = USER_CSV_OUT_OF_RANGE.as_bytes();
    assert!(load_user_dictionary_from_bytes(csv, &dictionary.metadata).is_ok());

    let message = match load_user_dictionary_from_bytes_for(csv, &dictionary) {
        Ok(_) => panic!("a context ID outside the matrix was accepted"),
        Err(err) => err.to_string(),
    };
    assert!(message.contains("line 2"), "{message}");
    assert!(message.contains("京都"), "{message}");

    let files = tempfile::tempdir().unwrap();
    let path = files.path().join("user.csv");
    fs::write(&path, csv).unwrap();
    match load_user_dictionary_for(path.to_str().unwrap(), &dictionary) {
        Ok(_) => panic!("a context ID outside the matrix was accepted"),
        Err(err) => assert_eq!(err.to_string(), message),
    }
}
