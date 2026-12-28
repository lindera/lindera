"""Tests for `TokenizerBuilder.from_config` (lindera/lindera#1721).

That a configuration with filters gives the tokens of the shared cases is in
`test_filter_objects.py`.
"""

from pathlib import Path

import pytest

from lindera import TokenFilter, TokenizerBuilder, load_dictionary

DICTIONARY = load_dictionary("embedded://ipadic")
WITH_A_FILTER = str(
    Path(__file__).resolve().parents[2]
    / "lindera-analysis/tests/fixtures/uppercase-config.yaml"
)


def _surfaces(builder):
    """The surfaces of a text that the filter of the file changes."""
    tokens = builder.set_dictionary(DICTIONARY).build().tokenize("a")
    return [token.surface for token in tokens]


@pytest.fixture(autouse=True)
def _no_variables(monkeypatch):
    """The variables of the shell that runs the tests do not reach them."""
    monkeypatch.delenv("LINDERA_CONFIG_FILE", raising=False)
    monkeypatch.delenv("LINDERA_CONFIG_PATH", raising=False)


@pytest.mark.parametrize("variable", ["LINDERA_CONFIG_FILE", "LINDERA_CONFIG_PATH"])
def test_it_does_not_read_the_file_the_environment_names(monkeypatch, variable):
    assert _surfaces(TokenizerBuilder()) == ["a"]
    monkeypatch.setenv(variable, WITH_A_FILTER)
    assert _surfaces(TokenizerBuilder()) == ["A"]
    assert _surfaces(TokenizerBuilder.from_config({})) == ["a"]


def test_a_missing_file_in_the_environment_does_not_matter(monkeypatch):
    monkeypatch.setenv("LINDERA_CONFIG_FILE", "/no/such/lindera.yml")
    with pytest.raises((OSError, ValueError)):
        TokenizerBuilder()
    assert _surfaces(TokenizerBuilder.from_config({})) == ["a"]


def test_a_configuration_can_be_changed_afterwards():
    config = {
        "segmenter": {"dictionary": "/no/such/dictionary"},
        "token_filters": [{"kind": "uppercase"}],
    }
    builder = TokenizerBuilder.from_config(config)
    # The builder has settings of its own.
    config["token_filters"].clear()
    # A filter appended to it runs after those of the configuration.
    builder.append_token_filter(TokenFilter("mapping", {"mapping": {"A": "X"}}))
    assert _surfaces(builder) == ["X"]


@pytest.mark.parametrize("config", [None, [], "lindera.yml", 1])
def test_a_configuration_that_is_no_dict_is_refused(config):
    with pytest.raises(TypeError):
        TokenizerBuilder.from_config(config)


@pytest.mark.parametrize(
    ("segmenter", "found"), [([], "a list"), ("normal", "a string"), (1, "a number")]
)
def test_a_segmenter_that_is_no_dict_is_refused(segmenter, found):
    with pytest.raises(ValueError) as excinfo:
        TokenizerBuilder.from_config({"segmenter": segmenter})
    assert str(excinfo.value) == (
        f"`segmenter` of the tokenizer configuration must be a mapping, got {found}"
    )


def test_an_invalid_setting_is_reported_by_build():
    builder = TokenizerBuilder.from_config({"token_filters": [{"kind": "no_such"}]})
    with pytest.raises(ValueError):
        builder.set_dictionary(DICTIONARY).build()
