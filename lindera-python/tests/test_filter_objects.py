"""Tests for the filters as objects of their own (lindera/lindera#1700).

The cases are the ones every binding runs, written from the results of the
tokenizer of Rust: `lindera-binding/tests/filter_cases.json`. The Korean ones
need ko-dic, which the build of these tests does not have.
"""

import json
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import pytest

import lindera
from lindera import (
    CharacterFilter,
    FilteredText,
    Mode,
    Token,
    TokenDependency,
    TokenFilter,
    Tokenizer,
    TokenizerBuilder,
    load_dictionary,
    load_user_dictionary_for,
)

ROOT = Path(__file__).resolve().parents[2]
SHARED = json.loads(
    (ROOT / "lindera-binding" / "tests" / "filter_cases.json")
    .read_text(encoding="utf-8")
    .replace("$ROOT", ROOT.as_posix())
)
DICTIONARY = load_dictionary("embedded://ipadic")
CASES = [case for case in SHARED["cases"] if case["dictionary"] == "embedded://ipadic"]
TEXT = "彼は本を読んだ。"

each_case = pytest.mark.parametrize("case", CASES, ids=lambda case: case["name"])


def _user_dictionary(case):
    """The loaded user dictionary of a case, or None."""
    path = case["user_dictionary"]
    return path and load_user_dictionary_for(path, DICTIONARY)


def _expected(case):
    """The tokens of a case, as `Token.to_dict` gives them."""
    # The offsets in UTF-16 are for Java and C#.
    return [
        {key: value for key, value in token.items() if key not in ("start", "end")}
        for token in case["tokens"]
    ]


def _dicts(tokens):
    """The tokens as dicts."""
    return [token.to_dict() for token in tokens]


def test_the_shared_cases_are_all_there():
    # A case file without cases would let every test below pass.
    kinds = {f["kind"] for case in CASES for f in case["token_filters"]}
    assert len(CASES) >= 30
    assert "japanese_compound_word" in kinds
    assert any(case["character_filters"] for case in CASES)


@each_case
def test_the_filters_applied_by_hand_give_the_case(case):
    text = case["text"]
    applied = []
    for args in case["character_filters"]:
        filtered = CharacterFilter(**args).apply(text)
        assert isinstance(filtered, FilteredText)
        applied.append(filtered)
        text = filtered.text
    assert text == case["filtered_text"]

    tokenizer = Tokenizer(
        DICTIONARY,
        mode=Mode.from_str(case["mode"]),
        user_dictionary=_user_dictionary(case),
    )
    tokens = tokenizer.tokenize(text)
    for args in case["token_filters"]:
        before = _dicts(tokens)
        filtered = TokenFilter(**args).apply(tokens, DICTIONARY)
        # The tokens given stay as they are.
        assert _dicts(tokens) == before
        tokens = filtered

    result = _dicts(tokens)
    for token in result:
        for filtered in reversed(applied):
            token["byte_start"] = filtered.correct_start_offset(token["byte_start"])
            token["byte_end"] = filtered.correct_end_offset(token["byte_end"])
    assert result == _expected(case)


@each_case
def test_the_filters_as_objects_in_a_tokenizer_give_the_case(case):
    builder = (
        TokenizerBuilder()
        .set_dictionary(DICTIONARY)
        .set_mode(Mode.from_str(case["mode"]))
    )
    if case["user_dictionary"]:
        builder.set_user_dictionary(_user_dictionary(case))
    for args in case["character_filters"]:
        builder.append_character_filter(CharacterFilter(**args))
    for args in case["token_filters"]:
        builder.append_token_filter(TokenFilter(**args))
    assert _dicts(builder.build().tokenize(case["text"])) == _expected(case)


@each_case
def test_the_filters_by_name_in_a_tokenizer_give_the_case(case):
    builder = (
        TokenizerBuilder()
        .set_dictionary(case["dictionary"])
        .set_mode(Mode.from_str(case["mode"]))
    )
    if case["user_dictionary"]:
        builder.set_user_dictionary(case["user_dictionary"])
    for args in case["character_filters"]:
        builder.append_character_filter(**args)
    for args in case["token_filters"]:
        builder.append_token_filter(**args)
    assert _dicts(builder.build().tokenize(case["text"])) == _expected(case)


@each_case
def test_a_configuration_with_the_filters_gives_the_case(case):
    segmenter = {"dictionary": case["dictionary"], "mode": case["mode"]}
    if case["user_dictionary"]:
        segmenter["user_dictionary"] = case["user_dictionary"]
    builder = TokenizerBuilder.from_config(
        {
            "segmenter": segmenter,
            "character_filters": case["character_filters"],
            "token_filters": case["token_filters"],
        }
    )
    assert _dicts(builder.build().tokenize(case["text"])) == _expected(case)


@pytest.mark.parametrize(
    "refused", SHARED["refused"], ids=lambda refused: json.dumps(refused["args"])
)
def test_a_wrong_filter_fails_when_it_is_made(refused):
    make = {"character_filter": CharacterFilter, "token_filter": TokenFilter}
    with pytest.raises(ValueError) as excinfo:
        make[refused["filter"]](refused["kind"], refused["args"])
    assert str(excinfo.value) == refused["message"]


def test_a_file_a_filter_cannot_read_is_an_io_error():
    with pytest.raises(IOError, match="cannot read the dependency model"):
        TokenFilter("japanese_dependency", {"model": "/no/such.model"})


@pytest.mark.parametrize("make", [CharacterFilter, TokenFilter])
def test_arguments_that_cannot_be_converted_are_refused(make):
    with pytest.raises(TypeError, match="Unsupported Python object"):
        make("mapping", {"mapping": (1,)})
    with pytest.raises(OverflowError):
        make("mapping", {"mapping": 2**70})
    for args in ([], "{}", 3):
        with pytest.raises(TypeError):
            make("mapping", args)


def test_the_arguments_of_a_filter_can_be_left_out():
    tokens = [Token("ABC", 0, 3, 0)]
    for lowercase in (
        TokenFilter("lowercase"),
        TokenFilter("lowercase", None),
        TokenFilter("lowercase", {}),
    ):
        assert [t.surface for t in lowercase.apply(tokens, DICTIONARY)] == ["abc"]


def test_a_filtered_text_corrects_offsets():
    filtered = CharacterFilter("unicode_normalize", {"kind": "nfkc"}).apply("㍿の本")
    assert filtered.text == "株式会社の本"
    # The replacement of 12 bytes, の, 本, and offsets past the end.
    for correct in (filtered.correct_start_offset, filtered.correct_end_offset):
        corrected = [correct(offset) for offset in (0, 12, 15, 18, 1000)]
        assert corrected == [0, 3, 6, 9, 9]
        with pytest.raises(OverflowError):
            correct(-1)
    assert repr(filtered) == "<FilteredText text='株式会社の本'>"
    with pytest.raises(AttributeError):
        filtered.text = "別の本"


def test_deleted_text_is_before_a_start_and_after_an_end():
    args = {"pattern": "</?b>", "replacement": ""}
    filtered = CharacterFilter("regex", args).apply("<b>東京</b>都")
    assert filtered.text == "東京都"
    # The start and the end of the text, and the end of 東京, the start of 都.
    offsets = (0, 6, 9)
    assert [filtered.correct_start_offset(o) for o in offsets] == [3, 13, 16]
    assert [filtered.correct_end_offset(o) for o in offsets] == [0, 9, 16]


def test_a_program_makes_tokens():
    token = Token("東京", 3, 9, 1)
    assert token.to_dict() == {
        "surface": "東京",
        "byte_start": 3,
        "byte_end": 9,
        "position": 1,
        "position_length": 1,
        "word_id": 0,
        "is_unknown": False,
        "details": [],
        "dependency": None,
    }
    assert token.get_detail(0) is None

    dependency = TokenDependency(0, 1, None, "head_function", 0.5)
    token = Token(
        "東京",
        3,
        9,
        1,
        position_length=2,
        word_id=5,
        is_unknown=True,
        details=["名詞", "固有名詞"],
        dependency=dependency,
    )
    assert token.position_length == 2
    assert token.to_dict() == {
        "surface": "東京",
        "byte_start": 3,
        "byte_end": 9,
        "position": 1,
        "position_length": 2,
        "word_id": 5,
        "is_unknown": True,
        "details": ["名詞", "固有名詞"],
        "dependency": dependency.to_dict(),
    }
    assert dependency.to_dict() == {
        "sentence": 0,
        "bunsetsu": 1,
        "head": None,
        "role": "head_function",
        "score": 0.5,
    }
    assert TokenDependency(0, 0, 1, "head").score == 0.0
    with pytest.raises(ValueError, match='got "tail"'):
        TokenDependency(0, 0, 1, "tail")
    with pytest.raises(TypeError):
        Token("東京", 3, 9, 1, 2)
    with pytest.raises(TypeError):
        Token("東京", 3, 9, 1, details="名詞")


def test_tokens_made_from_dicts_are_filtered_as_those_of_the_tokenizer():
    def make(data):
        dependency = data["dependency"]
        return Token(
            **{
                **data,
                "dependency": dependency and TokenDependency(**dependency),
            }
        )

    model = ROOT / "resources" / "dependency" / "test_model_ipadic.bin"
    dependency = TokenFilter("japanese_dependency", {"model": str(model)})
    pairs = TokenFilter("japanese_dependency_pair", {"form": "word_particle"})
    tokens = dependency.apply(Tokenizer(DICTIONARY).tokenize(TEXT), DICTIONARY)
    made = [make(data) for data in _dicts(tokens)]
    assert _dicts(made) == _dicts(tokens)
    assert _dicts(pairs.apply(made, DICTIONARY)) == _dicts(
        pairs.apply(tokens, DICTIONARY)
    )


def test_tokens_that_cannot_be_are_refused():
    lowercase = TokenFilter("lowercase")
    good = Token("A", 0, 1, 0)
    with pytest.raises(ValueError, match='token 1 .*"B".* ends at 1, before'):
        lowercase.apply([good, Token("B", 2, 1, 1)], DICTIONARY)
    with pytest.raises(ValueError, match="token 0 .* position length 0"):
        lowercase.apply([Token("A", 0, 1, 0, position_length=0)], DICTIONARY)
    # The filter stays usable.
    assert [t.surface for t in lowercase.apply([good], DICTIONARY)] == ["a"]
    assert lowercase.apply([], DICTIONARY) == []


def test_what_is_not_a_token_or_a_dictionary_is_a_type_error():
    lowercase = TokenFilter("lowercase")
    for tokens in (["A"], "A", Token("A", 0, 1, 0), None):
        with pytest.raises(TypeError):
            lowercase.apply(tokens, DICTIONARY)
    with pytest.raises(TypeError):
        lowercase.apply([], "embedded://ipadic")


def test_the_builder_takes_a_name_or_an_object():
    builder = TokenizerBuilder()
    lowercase = TokenFilter("lowercase")
    mapping = CharacterFilter("mapping", {"mapping": {"a": "b"}})
    wrong = [
        (builder.append_character_filter, (lowercase,), "CharacterFilter"),
        (builder.append_character_filter, (1,), "CharacterFilter, got int"),
        (builder.append_character_filter, (mapping, {}), "args cannot be given"),
        (builder.append_token_filter, (mapping,), "TokenFilter"),
        (builder.append_token_filter, (None,), "TokenFilter, got NoneType"),
        (builder.append_token_filter, (lowercase, {}), "args cannot be given"),
        (builder.set_dictionary, (1,), "Dictionary, got int"),
        (builder.set_user_dictionary, (DICTIONARY,), "UserDictionary, got Dictionary"),
    ]
    for method, args, message in wrong:
        with pytest.raises(TypeError, match=message):
            method(*args)
    # None of them was appended, and the names of the arguments stay.
    tokens = (
        builder.set_dictionary(path=DICTIONARY)
        .append_character_filter(kind=mapping, args=None)
        .append_token_filter(kind="uppercase", args=None)
        .build()
        .tokenize("a")
    )
    assert [token.surface for token in tokens] == ["B"]


def test_objects_and_names_run_in_the_order_they_were_appended():
    def mapping(old, new):
        return "mapping", {"mapping": {old: new}}

    tokenizer = (
        TokenizerBuilder()
        .set_dictionary(DICTIONARY)
        .append_character_filter(*mapping("a", "b"))
        .append_character_filter(CharacterFilter(*mapping("b", "c")))
        .append_character_filter(*mapping("c", "d"))
        .append_token_filter(TokenFilter(*mapping("d", "e")))
        .append_token_filter(*mapping("e", "f"))
        .append_token_filter(TokenFilter(*mapping("f", "g")))
        .build()
    )
    assert [token.surface for token in tokenizer.tokenize("a")] == ["g"]


def test_one_filter_serves_builders_and_threads():
    normalize = CharacterFilter("unicode_normalize", {"kind": "nfkc"})
    base_form = TokenFilter("japanese_base_form")
    text = "㍿の本を読んだ。"
    results = [
        _dicts(
            TokenizerBuilder()
            .set_dictionary(DICTIONARY)
            .append_character_filter(normalize)
            .append_token_filter(base_form)
            .build()
            .tokenize(text)
        )
        for _ in range(2)
    ]
    assert results[0] == results[1]
    assert "読む" in [token["surface"] for token in results[0]]

    tokens = Tokenizer(DICTIONARY).tokenize(normalize.apply(text).text)
    expected = _dicts(base_form.apply(tokens, DICTIONARY))
    with ThreadPoolExecutor(8) as pool:
        for filtered in pool.map(
            lambda _: _dicts(base_form.apply(tokens, DICTIONARY)), range(200)
        ):
            assert filtered == expected


def test_from_file_is_called_on_the_class(tmp_path):
    config = tmp_path / "lindera.yml"
    config.write_text(
        'segmenter:\n  mode: "normal"\n  dictionary: "embedded://ipadic"\n'
        'token_filters:\n  - kind: "uppercase"\n',
        encoding="utf-8",
    )
    # On an instance too, as before: it returns a new builder.
    for from_file in (TokenizerBuilder.from_file, TokenizerBuilder().from_file):
        builder = from_file(str(config))
        assert isinstance(builder, TokenizerBuilder)
        # A filter appended to it runs after those of the file.
        mapping = TokenFilter("mapping", {"mapping": {"A": "X"}})
        tokens = builder.append_token_filter(mapping).build().tokenize("a")
        assert [token.surface for token in tokens] == ["X"]


def test_the_classes_are_in_the_submodules():
    assert lindera.character_filter.CharacterFilter is CharacterFilter
    assert lindera.character_filter.FilteredText is FilteredText
    assert lindera.token_filter.TokenFilter is TokenFilter
    assert lindera.token.TokenDependency is TokenDependency
