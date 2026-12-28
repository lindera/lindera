"""Tests for `TokenizerBuilder.from_config` (lindera/lindera#1721).

That a configuration with filters gives the tokens of the shared cases is in
`test_filter_objects.py`.
"""

import subprocess
import sys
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


def test_a_mistake_is_on_the_standard_error_once():
    """In a process of its own: a warning is written once per process (#1728)."""
    script = """
from lindera import TokenFilter, TokenizerBuilder
for _ in range(2):
    TokenizerBuilder.from_config({"token_filter": []})
    TokenFilter("length", {"minimum": 2})
"""
    result = subprocess.run(
        [sys.executable, "-c", script],
        check=False,
        capture_output=True,
        text=True,
        timeout=60,
    )
    assert result.returncode == 0, result.stderr
    assert result.stderr == (
        "Warning: unknown key `token_filter` in the tokenizer configuration, which takes "
        "`segmenter`, `character_filters` and `token_filters`; it is ignored, and will be "
        "an error in v8.0.0\n"
        "Warning: unknown argument `minimum` of the token filter `length`, which takes "
        "`min` and `max`; it is ignored, and will be an error in v8.0.0\n"
    )
