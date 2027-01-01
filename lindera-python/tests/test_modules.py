import pickle
import subprocess
import sys

import pytest

import lindera

SUBMODULES = [
    "character_filter",
    "dictionary",
    "error",
    "metadata",
    "mode",
    "schema",
    "token",
    "token_filter",
    "tokenizer",
    "trainer",
]


def test_module_structure():
    """Test that the new submodule structure is present and working."""
    # Verify submodules are accessible as attributes of the main module
    assert hasattr(lindera, "tokenizer")
    assert hasattr(lindera, "dictionary")
    assert hasattr(lindera, "token")
    assert hasattr(lindera, "mode")
    assert hasattr(lindera, "metadata")
    assert hasattr(lindera, "schema")
    assert hasattr(lindera, "character_filter")
    assert hasattr(lindera, "token_filter")
    assert hasattr(lindera, "error")

    # Verify classes inside submodules
    assert hasattr(lindera.tokenizer, "Tokenizer")
    assert hasattr(lindera.tokenizer, "TokenizerBuilder")
    assert hasattr(lindera.dictionary, "Dictionary")
    assert hasattr(lindera.dictionary, "UserDictionary")
    assert hasattr(lindera.dictionary, "load_dictionary")
    assert hasattr(lindera.token, "Token")
    assert hasattr(lindera.mode, "Mode")
    assert hasattr(lindera.mode, "Penalty")
    assert hasattr(lindera.metadata, "Metadata")
    assert hasattr(lindera.schema, "Schema")
    assert hasattr(lindera.error, "LinderaError")


@pytest.mark.parametrize("name", SUBMODULES)
def test_a_submodule_can_be_imported(name):
    """Test that `import` finds a submodule, in a process that has none yet.

    The submodules were only attributes of the module up to 7.5.0 (#1775).
    """
    script = (
        f"import lindera.{name}\n"
        f"from lindera import {name} as attribute\n"
        f"assert lindera.{name} is attribute\n"
        "import importlib\n"
        f"assert importlib.import_module('lindera.{name}') is attribute\n"
    )
    done = subprocess.run(
        [sys.executable, "-c", script], check=False, capture_output=True, text=True
    )
    assert done.returncode == 0, done.stderr


def test_names_can_be_imported_from_a_submodule():
    """Test `from lindera.<submodule> import <name>` (#1775)."""
    from lindera.error import LinderaError
    from lindera.trainer import train

    assert LinderaError is lindera.LinderaError
    assert train is lindera.train


def test_submodule_api_usage():
    """Test using the API via submodules."""
    # Load dictionary using submodule function
    dictionary = lindera.dictionary.load_dictionary("embedded://ipadic")
    assert isinstance(dictionary, lindera.dictionary.Dictionary)

    # Create tokenizer using submodule class
    tokenizer = lindera.tokenizer.Tokenizer(dictionary)

    # Tokenize
    tokens = tokenizer.tokenize("関西国際空港")

    # Verify results
    assert len(tokens) > 0
    # Every token should be an instance of lindera.token.Token
    assert isinstance(tokens[0], lindera.token.Token)
    assert tokens[0].surface.startswith("関西")


def test_top_level_aliases():
    """Test that top-level aliases are still working for backward compatibility."""
    assert lindera.Tokenizer is lindera.tokenizer.Tokenizer
    assert lindera.Dictionary is lindera.dictionary.Dictionary
    assert lindera.load_dictionary is lindera.dictionary.load_dictionary
    assert lindera.Token is lindera.token.Token


def test_the_description_of_a_field_can_be_left_out():
    """Test that `description` is None when it is left out (#1775)."""
    field = lindera.FieldDefinition(3, "cost", lindera.FieldType.Cost)
    assert field.index == 3
    assert field.name == "cost"
    assert field.description is None

    field = lindera.FieldDefinition(
        3, "cost", lindera.FieldType.Cost, description="Word cost"
    )
    assert field.description == "Word cost"


def test_the_exceptions_are_those_of_python_and_of_lindera():
    """Test the bases of the exceptions (#1775)."""
    assert issubclass(lindera.LinderaError, Exception)
    assert issubclass(lindera.LinderaValueError, lindera.LinderaError)
    assert issubclass(lindera.LinderaValueError, ValueError)
    assert issubclass(lindera.LinderaIOError, lindera.LinderaError)
    assert issubclass(lindera.LinderaIOError, IOError)
    assert not issubclass(lindera.LinderaError, (ValueError, IOError))
    assert lindera.error.LinderaError is lindera.LinderaError

    error = lindera.LinderaError("a message")
    assert error.message == str(error) == "a message"


@pytest.mark.parametrize(
    "call, exception",
    [
        pytest.param(
            lambda: lindera.load_dictionary("/no/such/dictionary"),
            lindera.LinderaValueError,
            id="load_dictionary",
        ),
        pytest.param(
            lambda: lindera.TokenizerBuilder().from_file("/no/such/file.json"),
            lindera.LinderaIOError,
            id="from_file",
        ),
        pytest.param(
            lambda: lindera.Metadata.from_json_file("/no/such/metadata.json"),
            lindera.LinderaIOError,
            id="from_json_file",
        ),
        pytest.param(
            lambda: lindera.Mode.from_str("no such mode"),
            lindera.LinderaValueError,
            id="from_str",
        ),
        pytest.param(
            lambda: lindera.Schema(["surface"]).validate_record([]),
            lindera.LinderaValueError,
            id="validate_record",
        ),
        pytest.param(
            lambda: lindera.export("/no/such/model.bin", "/no/such/directory"),
            lindera.LinderaValueError,
            id="export",
        ),
    ],
)
def test_what_lindera_raises_is_a_lindera_error(call, exception):
    """Test that `except LinderaError` catches it, as `except ValueError` or
    `except IOError` does (#1775)."""
    with pytest.raises(lindera.LinderaError) as excinfo:
        call()
    assert type(excinfo.value) is exception
    assert excinfo.value.message == str(excinfo.value) != ""

    # `multiprocessing` and `concurrent.futures` send an exception pickled.
    copy = pickle.loads(pickle.dumps(excinfo.value))
    assert type(copy) is exception
    assert str(copy) == str(excinfo.value)


def test_a_wrong_argument_is_the_error_of_python():
    """Test that the errors of the conversion of arguments are no
    LinderaError."""
    with pytest.raises(TypeError) as excinfo:
        lindera.load_dictionary(1)
    assert not isinstance(excinfo.value, lindera.LinderaError)


if __name__ == "__main__":
    test_module_structure()
    test_submodule_api_usage()
    test_top_level_aliases()
    print("Module structure tests PASSED!")
