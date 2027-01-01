<?php

/**
 * Stubs for the lindera PHP extension (Packagist: lindera/lindera).
 *
 * Generated from the compiled extension by lindera-php/tools/generate-stubs.php;
 * do not edit by hand. Point PHPStan (stubFiles) or Psalm (stubs) at this file.
 * Never include it at runtime next to the real extension: the classes would be
 * declared twice.
 *
 * @generated
 */

namespace Lindera;

class CharacterFilter
{
    public function __construct(string $kind, ?array $args = null) {}

    public function apply(string $text): FilteredText {}
}

class Dictionary implements \Stringable
{
    /** Not constructible from PHP: instances come from the extension. */
    private function __construct() {}

    public function __toString(): string {}

    public static function build(string $input_dir, string $output_dir, Metadata $metadata, ?string $context_id_freq = null): void {}

    public static function buildUser(string $_kind, string $input_file, string $output_dir, ?Metadata $metadata = null): void {}

    public static function buildUserFor(string $input_file, string $output_file, Dictionary $dictionary): void {}

    public static function load(string $uri): Dictionary {}

    public static function loadFromBytes(array $files): Dictionary {}

    public static function loadUser(string $uri, Metadata $metadata): UserDictionary {}

    public static function loadUserBinFromBytes(string $bin): UserDictionary {}

    public static function loadUserFor(string $uri, Dictionary $dictionary): UserDictionary {}

    public static function loadUserFromBytes(string $csv, Metadata $metadata): UserDictionary {}

    public static function loadUserFromBytesFor(string $csv, Dictionary $dictionary): UserDictionary {}

    public function metadata(): Metadata {}

    public function metadataEncoding(): string {}

    public function metadataName(): string {}

    public static function version(): string {}
}

class FieldDefinition implements \Stringable
{
    /** @var string|null */
    public $description;

    /** @var string */
    public $field_type;

    /** @var int */
    public $index;

    /** @var string */
    public $name;

    public function __construct(int $index, string $name, string $field_type, ?string $description = null) {}

    public function __toString(): string {}
}

class FieldType implements \Stringable
{
    /** @var string */
    public $value;

    public function __construct(string $value) {}

    public function __toString(): string {}
}

class FilteredText implements \Stringable
{
    /** @var string */
    public $text;

    /** Not constructible from PHP: instances come from the extension. */
    private function __construct() {}

    public function __toString(): string {}

    public function correctEndOffset(int $offset): int {}

    public function correctStartOffset(int $offset): int {}
}

class Metadata implements \Stringable
{
    /** @var string */
    public $default_field_value;

    /** @var int */
    public $default_left_context_id;

    /** @var int */
    public $default_right_context_id;

    /** @var int */
    public $default_word_cost;

    /** @var list<string> */
    public $dictionary_schema_fields;

    /** @var string */
    public $encoding;

    /** @var bool */
    public $flexible_csv;

    /** @var string */
    public $name;

    /** @var bool */
    public $skip_invalid_cost_or_id;

    /** @var list<string> */
    public $user_dictionary_schema_fields;

    public function __construct(?string $name = null, ?string $encoding = null, ?int $default_word_cost = null, ?int $default_left_context_id = null, ?int $default_right_context_id = null, ?string $default_field_value = null, ?bool $flexible_csv = null, ?bool $skip_invalid_cost_or_id = null) {}

    public function __toString(): string {}

    public static function createDefault(): Metadata {}

    public static function fromJsonFile(string $path): Metadata {}

    public function toArray(): array {}
}

class Mode implements \Stringable
{
    /** @var string */
    public $name;

    /** @var Penalty|null */
    public $penalty;

    /** Not constructible from PHP: instances come from the extension. */
    private function __construct() {}

    public function __toString(): string {}

    public static function decompose(?Penalty $penalty = null): Mode {}

    public static function fromStr(string $name): Mode {}

    public function isDecompose(): bool {}

    public function isNormal(): bool {}

    public static function normal(): Mode {}
}

class NbestResult implements \Stringable
{
    /** @var int */
    public $cost;

    /** @var list<Token> */
    public $tokens;

    /** Not constructible from PHP: instances come from the extension. */
    private function __construct() {}

    public function __toString(): string {}
}

class Penalty implements \Stringable
{
    /** @var int */
    public $kanji_penalty_length_penalty;

    /** @var int */
    public $kanji_penalty_length_threshold;

    /** @var int */
    public $other_penalty_length_penalty;

    /** @var int */
    public $other_penalty_length_threshold;

    public function __construct(?int $kanji_penalty_length_threshold = null, ?int $kanji_penalty_length_penalty = null, ?int $other_penalty_length_threshold = null, ?int $other_penalty_length_penalty = null) {}

    public function __toString(): string {}
}

class Schema implements \Stringable
{
    /** @var list<string> */
    public $fields;

    public function __construct(array $fields) {}

    public function __toString(): string {}

    public static function createDefault(): Schema {}

    public function fieldCount(): int {}

    public function getAllFields(): array {}

    public function getCustomFields(): array {}

    public function getFieldByName(string $name): ?FieldDefinition {}

    public function getFieldIndex(string $field_name): int {}

    public function getFieldName(int $index): ?string {}

    public function validateRecord(array $record): void {}
}

class Token implements \Stringable
{
    /** @var int */
    public $byte_end;

    /** @var int */
    public $byte_start;

    /** @var TokenDependency|null */
    public $dependency;

    /** @var list<string> */
    public $details;

    /** @var bool */
    public $is_unknown;

    /** @var int */
    public $position;

    /** @var int */
    public $position_length;

    /** @var string */
    public $surface;

    /** @var int */
    public $word_id;

    public function __construct(string $surface, int $byte_start, int $byte_end, int $position, ?int $position_length = null, ?int $word_id = null, ?bool $is_unknown = null, ?array $details = null, ?TokenDependency $dependency = null) {}

    public function __toString(): string {}

    public function getDetail(int $index): ?string {}

    public function toArray(): array {}
}

class TokenDependency implements \Stringable
{
    /** @var int */
    public $bunsetsu;

    /** @var int|null */
    public $head;

    /** @var string */
    public $role;

    /** @var float */
    public $score;

    /** @var int */
    public $sentence;

    public function __construct(int $sentence, int $bunsetsu, ?int $head, string $role, ?float $score = null) {}

    public function __toString(): string {}

    public function toArray(): array {}
}

class TokenFilter
{
    public function __construct(string $kind, ?array $args = null) {}

    public function apply(array $tokens, Dictionary $dictionary): array {}
}

class Tokenizer
{
    public function __construct(Dictionary $dictionary, ?Mode $mode = null, ?UserDictionary $user_dictionary = null, mixed $space_penalty = null) {}

    public function tokenize(string $text): array {}

    public function tokenizeBatch(array $texts, ?int $max_threads = null): array {}

    public function tokenizeNbest(string $text, int $n, ?bool $unique = null, ?int $cost_threshold = null): array {}

    public function tokenizeNbestBatch(array $texts, int $n, ?bool $unique = null, ?int $cost_threshold = null, ?int $max_threads = null): array {}

    public function tokenizeSurfaces(string $text): array {}

    public function tokenizeSurfacesBatch(array $texts, ?int $max_threads = null): array {}
}

class TokenizerBuilder
{
    public function __construct() {}

    /** @param string|CharacterFilter $kind */
    public function appendCharacterFilter(mixed $kind, mixed $args = null): TokenizerBuilder {}

    /** @param string|TokenFilter $kind */
    public function appendTokenFilter(mixed $kind, mixed $args = null): TokenizerBuilder {}

    public function build(): Tokenizer {}

    public static function fromConfig(array $config): TokenizerBuilder {}

    public static function fromFile(string $file_path): TokenizerBuilder {}

    public function setBreakCharacters(mixed $break_characters): TokenizerBuilder {}

    /** @param string|Dictionary $path */
    public function setDictionary(mixed $path): TokenizerBuilder {}

    public function setKeepWhitespace(bool $keep_whitespace): TokenizerBuilder {}

    public function setMode(Mode $mode): TokenizerBuilder {}

    public function setSkipWhitespace(mixed $skip_whitespace): TokenizerBuilder {}

    public function setSpacePenalty(mixed $value): TokenizerBuilder {}

    /** @param string|UserDictionary $uri */
    public function setUserDictionary(mixed $uri): TokenizerBuilder {}
}

class Trainer
{
    /** Not constructible from PHP: instances come from the extension. */
    private function __construct() {}

    public static function export(string $model, string $output, ?string $metadata = null): void {}

    public static function train(string $seed, string $corpus, string $char_def, string $unk_def, string $feature_def, string $rewrite_def, string $output, ?float $lambda = null, ?int $max_iter = null, ?int $max_threads = null, ?string $regularization = null, ?float $elastic_net_l1_ratio = null, ?float $eta = null): void {}

    public static function trainChunker(string $input, string $output, ?string $dictionary = null, ?string $template = null, ?string $columns = null, ?string $regularization = null, ?float $lambda = null, ?int $max_iterations = null, ?float $eta = null, ?int $threads = null, ?bool $sentences_only = null): void {}

    public static function trainParser(string $input, string $output, ?string $chunker = null, ?string $dictionary = null, ?string $features = null, ?string $algorithm = null, ?float $cost = null, ?int $iterations = null, ?bool $averaged = null, ?string $pairs = null, ?int $min_support = null, ?int $bits = null, ?int $min_count = null, ?float $pair_threshold = null, ?string $quantization = null, ?int $seed = null): void {}
}

class UserDictionary implements \Stringable
{
    /** Not constructible from PHP: instances come from the extension. */
    private function __construct() {}

    public function __toString(): string {}
}
