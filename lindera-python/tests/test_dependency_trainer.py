"""Tests for the training of a dependency model (lindera/lindera#1544):
lindera.train_chunker and lindera.train_parser, on the training data of the
tests of the bindings."""

from pathlib import Path

import pytest

import lindera
from lindera import TokenizerBuilder

pytestmark = pytest.mark.skipif(
    not hasattr(lindera, "train_chunker"), reason="train feature not available"
)

TRAINING = (
    Path(__file__).resolve().parents[2]
    / "resources"
    / "dependency"
    / "training"
    / "train.lattice"
)
TEXT = "彼は本を読んだ。"


def _train(directory, **parser_settings):
    """Trains a chunker and then a parser into one model file, and returns
    its path."""
    chunker = directory / "chunker.bin"
    model = directory / "model.bin"
    lindera.train_chunker(input=str(TRAINING), output=str(chunker), threads=1)
    lindera.train_parser(
        input=str(TRAINING), output=str(model), chunker=str(chunker), **parser_settings
    )
    return model


def test_the_token_filter_reads_a_trained_model(tmp_path):
    model = _train(tmp_path)
    tokenizer = (
        TokenizerBuilder()
        .set_dictionary("embedded://ipadic")
        .append_token_filter("japanese_dependency", {"model": str(model)})
        .build()
    )
    tokens = tokenizer.tokenize(TEXT)
    assert tokens
    assert all(token.dependency is not None for token in tokens)


def test_the_same_settings_give_the_same_model(tmp_path):
    first = tmp_path / "first"
    second = tmp_path / "second"
    first.mkdir()
    second.mkdir()
    settings = {"algorithm": "pa", "cost": 0.002, "iterations": 3, "seed": 7}
    assert (
        _train(first, **settings).read_bytes()
        == _train(second, **settings).read_bytes()
    )


def test_a_setting_changes_the_model(tmp_path):
    first = tmp_path / "first"
    second = tmp_path / "second"
    first.mkdir()
    second.mkdir()
    assert _train(first).read_bytes() != _train(second, quantization="f32").read_bytes()


@pytest.mark.parametrize(
    "train,message",
    [
        (
            lambda out: lindera.train_chunker(
                input=str(TRAINING), output=out, dictionary="jumandic"
            ),
            "there is no schema for the dictionary jumandic; there are schemas for ipadic, unidic, unidic-cwj, unidic-csj",
        ),
        (
            lambda out: lindera.train_chunker(
                input=str(TRAINING), output=out, lambda_=-1.0
            ),
            "lambda_ must be a finite number >= 0, got -1",
        ),
        (
            lambda out: lindera.train_chunker(
                input=str(TRAINING), output=out, regularization="elasticnet"
            ),
            "regularization must be 'l1' or 'l2', got 'elasticnet'",
        ),
        (
            lambda out: lindera.train_parser(input=str(TRAINING), output=out, bits=31),
            "bits must be an integer from 1 to 30, got 31",
        ),
        (
            lambda out: lindera.train_parser(input=str(TRAINING), output=out, cost=0.0),
            "cost must be a finite number > 0, got 0",
        ),
    ],
)
def test_a_setting_out_of_its_range_is_a_value_error(tmp_path, train, message):
    output = tmp_path / "model.bin"
    with pytest.raises(ValueError) as excinfo:
        train(str(output))
    assert type(excinfo.value) is lindera.LinderaValueError
    assert str(excinfo.value) == message
    assert not output.exists()


def test_a_missing_input_is_a_value_error(tmp_path):
    missing = tmp_path / "missing.lattice"
    with pytest.raises(ValueError) as excinfo:
        lindera.train_chunker(input=str(missing), output=str(tmp_path / "model.bin"))
    assert type(excinfo.value) is lindera.LinderaValueError
    assert str(excinfo.value).startswith(f"cannot open {missing}: ")


def test_a_model_file_without_a_chunker_is_a_value_error(tmp_path):
    parser_only = tmp_path / "parser.bin"
    lindera.train_parser(input=str(TRAINING), output=str(parser_only))
    with pytest.raises(ValueError) as excinfo:
        lindera.train_parser(
            input=str(TRAINING),
            output=str(tmp_path / "model.bin"),
            chunker=str(parser_only),
        )
    assert str(excinfo.value) == f"{parser_only}: the model has no chunker"


def test_the_functions_are_in_the_module_trainer():
    assert lindera.trainer.train_chunker is lindera.train_chunker
    assert lindera.trainer.train_parser is lindera.train_parser
