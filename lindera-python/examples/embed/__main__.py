"""Tokenizes a text with a dictionary that is in this package.

    python -m embed [<text>]

The files of a built dictionary are in the directory lindera-ipadic of the
package. They are read with importlib.resources, so the package can also be in
a zip archive, where the files have no path.
"""

import sys
from importlib.resources import files

from lindera import Tokenizer, load_dictionary_from_bytes


def main():
    text = sys.argv[1] if len(sys.argv) > 1 else "関西国際空港限定トートバッグ"

    directory = files(__package__) / "lindera-ipadic"
    dictionary = load_dictionary_from_bytes(
        {file.name: file.read_bytes() for file in directory.iterdir() if file.is_file()}
    )

    # The dictionary is one like any other.
    for token in Tokenizer(dictionary).tokenize(text):
        print(f"{token.surface}\t{','.join(token.details)}")
    print("EOS")


if __name__ == "__main__":
    main()
