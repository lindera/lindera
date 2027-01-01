import json
import os
import shutil
import subprocess
import sys
import zipapp
from pathlib import Path
from types import MappingProxyType

import pytest

import lindera
from lindera import (
    Metadata,
    Tokenizer,
    build_dictionary,
    build_user_dictionary_for,
    load_dictionary,
    load_dictionary_from_bytes,
    load_user_dictionary,
    load_user_dictionary_bin_from_bytes,
    load_user_dictionary_for,
    load_user_dictionary_from_bytes,
    load_user_dictionary_from_bytes_for,
)

# The source of a dictionary with one entry, 東京.
FIXTURE = Path(__file__).resolve().parents[2] / "resources" / "connection_id_mapping"
EXAMPLE = Path(__file__).resolve().parents[1] / "examples" / "embed"

# The files a dictionary is loaded from.
DICTIONARY_FILES = [
    "metadata.json",
    "char_def.bin",
    "matrix.mtx",
    "dict.trie",
    "dict.valsidx",
    "dict.vals",
    "dict.wordsidx",
    "dict.words",
    "unk.bin",
]

# The entry of the dictionary, and a word that is not in it.
TEXT = "東京都"

USER_TEXT = "東京スカイツリーへ行く"
SIMPLE_CSV = "東京スカイツリー,カスタム名詞,トウキョウスカイツリー\n".encode()
# The context ID of line 2 is outside IPADIC's 1316 x 1316 connection matrix.
OUT_OF_RANGE_CSV = (
    "東京タワー,1288,1288,-1000,名詞,固有名詞,一般,*,*,*,"
    "東京タワー,トウキョウタワー,トウキョウタワー\n"
    "東京スカイツリー,60000,1288,-1000,名詞,固有名詞,一般,*,*,*,"
    "東京スカイツリー,トウキョウスカイツリー,トウキョウスカイツリー\n"
).encode()


@pytest.fixture(scope="module")
def small(tmp_path_factory):
    """The directory of a small dictionary."""
    directory = tmp_path_factory.mktemp("small")
    metadata = Metadata.from_json_file(str(FIXTURE / "metadata.json"))
    build_dictionary(str(FIXTURE / "source"), str(directory), metadata)
    return directory


@pytest.fixture(scope="module")
def ipadic():
    return load_dictionary("embedded://ipadic")


def contents(directory):
    return {file.name: file.read_bytes() for file in directory.iterdir()}


def tokens(dictionary, text=TEXT, user_dictionary=None):
    tokenizer = Tokenizer(dictionary, user_dictionary=user_dictionary)
    return [token.to_dict() for token in tokenizer.tokenize(text)]


def test_a_dictionary_is_loaded_from_the_contents_of_its_files(small):
    from_directory = load_dictionary(str(small))
    expected = tokens(from_directory)
    assert [token["surface"] for token in expected] == ["東京", "都"]

    built = contents(small)
    assert set(DICTIONARY_FILES) <= set(built)
    in_reverse = {name: built[name] for name in reversed(DICTIONARY_FILES)}
    with_others = {
        "NOTICE.txt": b"a notice",
        "empty": b"",
        "": b"a file without a name",
        "辞書.txt": b"\xff",
        **built,
    }

    for files in (built, in_reverse, with_others):
        dictionary = load_dictionary_from_bytes(files)
        assert tokens(dictionary) == expected
        assert dictionary.metadata_name() == "connection_id_mapping"
        assert dictionary.metadata_encoding() == "UTF-8"
        assert dictionary.metadata().to_dict() == from_directory.metadata().to_dict()


@pytest.mark.parametrize("kind", [bytearray, memoryview])
def test_a_content_can_be_another_bytes_like_object(small, kind):
    expected = tokens(load_dictionary(str(small)))
    files = {name: kind(content) for name, content in contents(small).items()}
    assert tokens(load_dictionary_from_bytes(files)) == expected


def test_files_can_be_another_mapping(small):
    expected = tokens(load_dictionary(str(small)))
    files = MappingProxyType(contents(small))
    assert tokens(load_dictionary_from_bytes(files)) == expected


def test_the_program_can_change_the_contents_after_the_call(small):
    expected = tokens(load_dictionary(str(small)))
    files = {name: bytearray(content) for name, content in contents(small).items()}
    dictionary = load_dictionary_from_bytes(files)
    for content in files.values():
        content[:] = bytes(len(content))
    files.clear()
    assert tokens(dictionary) == expected


@pytest.mark.parametrize("name", DICTIONARY_FILES)
def test_a_file_that_is_missing_is_named(small, name):
    files = contents(small)
    del files[name]
    with pytest.raises(ValueError) as excinfo:
        load_dictionary_from_bytes(files)
    message = str(excinfo.value)
    assert message.startswith("Failed to load dictionary from bytes: ")
    assert f"have no {name}" in message


def test_no_files_are_refused():
    with pytest.raises(ValueError, match="have no metadata.json"):
        load_dictionary_from_bytes({})


def test_a_dictionary_of_another_format_version_is_refused(small):
    files = contents(small)
    metadata = json.loads(files["metadata.json"])
    metadata["format_version"] = 9999
    files["metadata.json"] = json.dumps(metadata).encode()
    with pytest.raises(ValueError, match="has format version 9999, but this build"):
        load_dictionary_from_bytes(files)


@pytest.mark.parametrize("name", ["metadata.json", "matrix.mtx", "unk.bin"])
def test_a_content_that_is_cut_is_refused(small, name):
    files = contents(small)
    files[name] = files[name][:5]
    with pytest.raises(ValueError, match="^Failed to load dictionary from bytes: "):
        load_dictionary_from_bytes(files)


@pytest.mark.parametrize("content", ["a str", None, 5, [1, 2], Path("dict.vals")])
def test_a_content_of_another_type_is_refused(small, content):
    files = contents(small)
    files["dict.vals"] = content
    with pytest.raises(TypeError) as excinfo:
        load_dictionary_from_bytes(files)
    assert str(excinfo.value) == (
        "The content of the file 'dict.vals' must be a bytes-like object, "
        f"not {type(content).__name__}"
    )


def test_a_content_that_is_released_is_refused(small):
    # The error of Python, which is not one of the type.
    files = contents(small)
    view = memoryview(files["dict.vals"])
    view.release()
    files["dict.vals"] = view
    with pytest.raises(ValueError, match="released memoryview"):
        load_dictionary_from_bytes(files)


def test_a_name_that_is_not_a_str_is_refused(small):
    with pytest.raises(
        TypeError, match="^The name of a file must be a str, not bytes$"
    ):
        load_dictionary_from_bytes(
            {name.encode(): content for name, content in contents(small).items()}
        )
    # What os.listdir gives for a name that is not UTF-8.
    with pytest.raises(UnicodeEncodeError):
        load_dictionary_from_bytes({"caf\udce9.txt": b"", **contents(small)})


@pytest.mark.parametrize("files", [None, "metadata.json", [("metadata.json", b"{}")]])
def test_files_that_are_not_a_mapping_are_refused(files):
    with pytest.raises(TypeError):
        load_dictionary_from_bytes(files)


def test_a_user_dictionary_is_loaded_from_the_content_of_its_file(tmp_path, ipadic):
    csv = tmp_path / "userdic.csv"
    csv.write_bytes(SIMPLE_CSV)
    built = tmp_path / "userdic.bin"
    build_user_dictionary_for(str(csv), str(built), ipadic)

    without = tokens(ipadic, USER_TEXT)
    expected = tokens(ipadic, USER_TEXT, load_user_dictionary_for(str(csv), ipadic))
    assert expected[0]["surface"] == "東京スカイツリー"
    assert expected[0]["details"][0] == "カスタム名詞"
    assert without != expected

    metadata = ipadic.metadata()
    by_metadata = tokens(ipadic, USER_TEXT, load_user_dictionary(str(csv), metadata))
    for kind in (bytes, bytearray, memoryview):
        for user_dictionary, want in (
            (load_user_dictionary_from_bytes_for(kind(SIMPLE_CSV), ipadic), expected),
            (load_user_dictionary_from_bytes(kind(SIMPLE_CSV), metadata), by_metadata),
            (load_user_dictionary_bin_from_bytes(kind(built.read_bytes())), expected),
        ):
            assert tokens(ipadic, USER_TEXT, user_dictionary) == want


def test_a_user_dictionary_is_built_with_the_metadata_it_is_given(ipadic):
    metadata = ipadic.metadata()
    metadata.default_word_cost = 32767
    # At the highest cost, the word is not taken.
    user_dictionary = load_user_dictionary_from_bytes(SIMPLE_CSV, metadata)
    surfaces = [t["surface"] for t in tokens(ipadic, USER_TEXT, user_dictionary)]
    assert "東京スカイツリー" not in surfaces


def test_the_context_ids_of_a_user_dictionary_are_checked(ipadic):
    with pytest.raises(ValueError) as excinfo:
        load_user_dictionary_from_bytes_for(OUT_OF_RANGE_CSV, ipadic)
    message = str(excinfo.value)
    assert message.startswith("Failed to load user dictionary from bytes: ")
    assert "line 2 (surface: '東京スカイツリー')" in message
    assert "left context id 60000 is out of range" in message

    # Without the dictionary, when the two are combined.
    user_dictionary = load_user_dictionary_from_bytes(
        OUT_OF_RANGE_CSV, ipadic.metadata()
    )
    with pytest.raises(ValueError, match="left context id 60000 is out of range"):
        Tokenizer(ipadic, user_dictionary=user_dictionary)


def test_a_user_dictionary_that_cannot_be_read_is_refused(ipadic):
    message = "^Failed to load user dictionary from bytes: "
    with pytest.raises(ValueError, match=message):
        load_user_dictionary_from_bytes_for(b"one field\n", ipadic)
    with pytest.raises(ValueError, match=message):
        load_user_dictionary_from_bytes(b"one field\n", ipadic.metadata())
    with pytest.raises(ValueError, match=message):
        load_user_dictionary_bin_from_bytes(SIMPLE_CSV)

    text = SIMPLE_CSV.decode()
    with pytest.raises(TypeError, match="^csv must be a bytes-like object, not str$"):
        load_user_dictionary_from_bytes_for(text, ipadic)
    with pytest.raises(TypeError, match="^csv must be a bytes-like object, not str$"):
        load_user_dictionary_from_bytes(text, ipadic.metadata())
    with pytest.raises(TypeError, match="^bin must be a bytes-like object, not str$"):
        load_user_dictionary_bin_from_bytes(text)


def test_the_functions_are_at_the_top_level_and_in_the_submodule():
    for name in (
        "load_dictionary_from_bytes",
        "load_user_dictionary_from_bytes",
        "load_user_dictionary_from_bytes_for",
        "load_user_dictionary_bin_from_bytes",
    ):
        assert getattr(lindera, name) is getattr(lindera.dictionary, name)


def test_the_example_has_a_dictionary_in_its_package(small, tmp_path):
    package = tmp_path / "app" / "embed"
    package.mkdir(parents=True)
    for name in ("__init__.py", "__main__.py"):
        shutil.copy(EXAMPLE / name, package)
    shutil.copytree(small, package / "lindera-ipadic")
    archive = tmp_path / "embed.pyz"
    zipapp.create_archive(package.parent, archive, main="embed.__main__:main")

    lines = [
        f"{token['surface']}\t{','.join(token['details'])}\n"
        for token in tokens(load_dictionary(str(small)))
    ]
    for command, directory in (
        (["-m", "embed"], package.parent),
        ([str(archive)], tmp_path),
    ):
        done = subprocess.run(
            [sys.executable, *command, TEXT],
            cwd=directory,
            env={**os.environ, "PYTHONUTF8": "1", "PYTHONDONTWRITEBYTECODE": "1"},
            capture_output=True,
            check=False,
            encoding="utf-8",
            timeout=60,
        )
        assert done.returncode == 0, done.stderr
        assert done.stdout == "".join(lines) + "EOS\n"
