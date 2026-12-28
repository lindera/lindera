from lindera import (
    CharacterFilter,
    TokenFilter,
    Tokenizer,
    TokenizerBuilder,
    load_dictionary,
)


def main():
    text = "㍿リンデラの本を読んだ。"
    print(f"text: {text}")

    dictionary = load_dictionary("embedded://ipadic")

    # A filter is an object, which can be used for any number of texts
    normalize = CharacterFilter("unicode_normalize", {"kind": "nfkc"})
    base_form = TokenFilter("japanese_base_form")
    stop_tags = TokenFilter(
        "japanese_stop_tags",
        {"tags": ["助詞,連体化", "助詞,格助詞,一般", "助動詞", "記号,句点"]},
    )

    # Use the filters one by one, around a tokenizer without filters
    filtered = normalize.apply(text)
    print(f"filtered text: {filtered.text}")

    tokens = Tokenizer(dictionary).tokenize(filtered.text)
    tokens = base_form.apply(tokens, dictionary)
    tokens = stop_tags.apply(tokens, dictionary)

    # The offsets of these tokens are those of the filtered text
    original = text.encode()
    print("\none by one:")
    for token in tokens:
        start = filtered.correct_start_offset(token.byte_start)
        end = filtered.correct_end_offset(token.byte_end)
        print(f"{token.surface}\t{start}-{end}\t{original[start:end].decode()}")

    # Put the same filters together in a tokenizer, which corrects the offsets
    tokenizer = (
        TokenizerBuilder()
        .set_dictionary(dictionary)
        .append_character_filter(normalize)
        .append_token_filter(base_form)
        .append_token_filter(stop_tags)
        .build()
    )
    print("\nin a tokenizer:")
    for token in tokenizer.tokenize(text):
        start, end = token.byte_start, token.byte_end
        print(f"{token.surface}\t{start}-{end}\t{original[start:end].decode()}")


if __name__ == "__main__":
    main()
