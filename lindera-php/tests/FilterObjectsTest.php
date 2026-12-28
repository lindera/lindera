<?php

declare(strict_types=1);

use Lindera\CharacterFilter;
use Lindera\Dictionary;
use Lindera\FilteredText;
use Lindera\Mode;
use Lindera\Token;
use Lindera\TokenDependency;
use Lindera\TokenFilter;
use Lindera\Tokenizer;
use Lindera\TokenizerBuilder;
use Lindera\UserDictionary;
use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\TestCase;

/**
 * The filters as objects of their own (lindera/lindera#1703).
 *
 * The cases are the ones every binding runs, written from the results of the
 * tokenizer of Rust: `lindera-binding/tests/filter_cases.json`. The Korean
 * ones need ko-dic, which the build of these tests does not have.
 */
class FilterObjectsTest extends TestCase
{
    private const ROOT = __DIR__ . '/../..';

    private const TEXT = '彼は本を読んだ。';

    private static ?Dictionary $dictionary = null;

    private static function dictionary(): Dictionary
    {
        return self::$dictionary ??= Dictionary::load('embedded://ipadic');
    }

    /**
     * @return array{cases: list<array<string, mixed>>, refused: list<array<string, mixed>>}
     */
    private static function shared(): array
    {
        $json = file_get_contents(self::ROOT . '/lindera-binding/tests/filter_cases.json');

        return json_decode(str_replace('$ROOT', self::ROOT, $json), true, flags: JSON_THROW_ON_ERROR);
    }

    /**
     * @return array<string, array{array<string, mixed>}>
     */
    public static function cases(): array
    {
        $cases = [];
        foreach (self::shared()['cases'] as $case) {
            if ($case['dictionary'] === 'embedded://ipadic') {
                $cases[$case['name']] = [$case];
            }
        }

        return $cases;
    }

    /** The loaded user dictionary of a case, or null. */
    private static function userDictionary(array $case): ?UserDictionary
    {
        return $case['user_dictionary'] === null
            ? null
            : Dictionary::loadUserFor($case['user_dictionary'], self::dictionary());
    }

    /**
     * The tokens of a case, as `Token::toArray()` gives them.
     *
     * @return list<array<string, mixed>>
     */
    private static function expected(array $case): array
    {
        // The offsets in UTF-16 are for Java and C#.
        return array_map(static fn(array $token) => array_diff_key($token, ['start' => 0, 'end' => 0]), $case['tokens']);
    }

    /**
     * @param array<Token> $tokens
     * @return array<array<string, mixed>>
     */
    private static function arrays(array $tokens): array
    {
        return array_map(static fn(Token $token) => $token->toArray(), $tokens);
    }

    /**
     * @param array<Token> $tokens
     * @return array<string>
     */
    private static function surfaces(array $tokens): array
    {
        return array_map(static fn(Token $token) => $token->surface, $tokens);
    }

    /** Returns what a call throws; fails when it throws nothing. */
    private static function thrown(callable $call): \Throwable
    {
        try {
            $call();
        } catch (\Throwable $e) {
            return $e;
        }
        self::fail('nothing was thrown');
    }

    /** Asserts the class and the message of what a call throws. */
    private static function assertThrows(string $class, string $message, callable $call): void
    {
        $e = self::thrown($call);
        self::assertSame([$class, $message], [$e::class, $e->getMessage()]);
    }

    public function testTheSharedCasesAreAllThere(): void
    {
        // Without cases, the tests that take them would not run.
        $cases = array_column(self::cases(), 0);
        $kinds = array_merge(...array_map(static fn(array $case) => array_column($case['token_filters'], 'kind'), $cases));

        $this->assertGreaterThanOrEqual(30, count($cases));
        $this->assertContains('japanese_compound_word', $kinds);
        $this->assertNotEmpty(array_filter(array_column($cases, 'character_filters')));
    }

    /** The filters applied one by one. */
    #[DataProvider('cases')]
    public function testASharedCaseByHand(array $case): void
    {
        $applied = [];
        $text = $case['text'];
        foreach ($case['character_filters'] as $filter) {
            $applied[] = $filtered = (new CharacterFilter($filter['kind'], $filter['args']))->apply($text);
            $text = $filtered->text;
        }
        $this->assertSame($case['filtered_text'], $text);

        $tokenizer = new Tokenizer(self::dictionary(), Mode::fromStr($case['mode']), self::userDictionary($case));
        $tokens = $tokenizer->tokenize($text);
        foreach ($case['token_filters'] as $filter) {
            $given = self::arrays($tokens);
            $after = (new TokenFilter($filter['kind'], $filter['args']))->apply($tokens, self::dictionary());
            // The tokens given stay as they are.
            $this->assertSame($given, self::arrays($tokens));
            $tokens = $after;
        }
        $result = self::arrays($tokens);
        foreach ($result as &$token) {
            foreach (array_reverse($applied) as $filtered) {
                $token['byte_start'] = $filtered->correctStartOffset($token['byte_start']);
                $token['byte_end'] = $filtered->correctEndOffset($token['byte_end']);
            }
        }
        unset($token);

        $this->assertSame(self::expected($case), $result);
    }

    /** The settings and the filters as one configuration. */
    #[DataProvider('cases')]
    public function testASharedCaseInAConfiguration(array $case): void
    {
        $segmenter = array_filter(array_intersect_key($case, ['dictionary' => 0, 'mode' => 0, 'user_dictionary' => 0]));
        $tokenizer = TokenizerBuilder::fromConfig([
            'segmenter' => $segmenter,
            'character_filters' => $case['character_filters'],
            'token_filters' => $case['token_filters'],
        ])->build();

        $this->assertSame(self::expected($case), self::arrays($tokenizer->tokenize($case['text'])));
    }

    /** The filters appended to a builder as objects. */
    #[DataProvider('cases')]
    public function testASharedCaseAsObjects(array $case): void
    {
        $builder = (new TokenizerBuilder())->setDictionary(self::dictionary())->setMode(Mode::fromStr($case['mode']));
        if ($case['user_dictionary'] !== null) {
            $builder->setUserDictionary(self::userDictionary($case));
        }
        foreach ($case['character_filters'] as $filter) {
            $builder->appendCharacterFilter(new CharacterFilter($filter['kind'], $filter['args']));
        }
        foreach ($case['token_filters'] as $filter) {
            $builder->appendTokenFilter(new TokenFilter($filter['kind'], $filter['args']));
        }

        $this->assertSame(self::expected($case), self::arrays($builder->build()->tokenize($case['text'])));
    }

    /** The filters appended to a builder by their names. */
    #[DataProvider('cases')]
    public function testASharedCaseByName(array $case): void
    {
        $builder = (new TokenizerBuilder())->setDictionary($case['dictionary'])->setMode(Mode::fromStr($case['mode']));
        if ($case['user_dictionary'] !== null) {
            $builder->setUserDictionary($case['user_dictionary']);
        }
        foreach ($case['character_filters'] as $filter) {
            $builder->appendCharacterFilter($filter['kind'], $filter['args']);
        }
        foreach ($case['token_filters'] as $filter) {
            $builder->appendTokenFilter($filter['kind'], $filter['args']);
        }

        $this->assertSame(self::expected($case), self::arrays($builder->build()->tokenize($case['text'])));
    }

    public function testAWrongFilterFailsWhenItIsMade(): void
    {
        $classes = ['character_filter' => CharacterFilter::class, 'token_filter' => TokenFilter::class];
        $refused = self::shared()['refused'];
        $this->assertNotEmpty($refused);
        foreach ($refused as $filter) {
            $class = $classes[$filter['filter']];
            self::assertThrows(
                ValueError::class,
                $filter['message'],
                static fn() => new $class($filter['kind'], $filter['args']),
            );
        }
    }

    public function testANameWithANulByteIsNamedInTheError(): void
    {
        foreach ([CharacterFilter::class, TokenFilter::class] as $class) {
            $e = self::thrown(static fn() => new $class("a\0b"));
            $this->assertSame(ValueError::class, $e::class);
            $this->assertStringContainsString('a\0b', $e->getMessage());
        }
    }

    public function testAFileAFilterCannotReadIsAnError(): void
    {
        $e = self::thrown(static fn() => new TokenFilter('japanese_dependency', ['model' => '/no/such.model']));

        $this->assertSame(ValueError::class, $e::class);
        $this->assertStringContainsString('cannot read the dependency model', $e->getMessage());
    }

    public function testArgumentsThatCannotBeConvertedAreRefused(): void
    {
        $deep = [];
        for ($i = 0; $i < 128; $i++) {
            $deep = ['mapping' => $deep];
        }
        foreach ([CharacterFilter::class, TokenFilter::class] as $class) {
            foreach ([new stdClass(), NAN, INF, ['a' => self::dictionary()]] as $value) {
                self::assertThrows(
                    TypeError::class,
                    'args must hold only null, booleans, integers, finite floats, strings and arrays',
                    static fn() => new $class('mapping', ['mapping' => $value]),
                );
            }
            $e = self::thrown(static fn() => new $class('mapping', $deep));
            $this->assertSame(ValueError::class, $e::class);
            $this->assertStringContainsString('nested more than 128 levels deep', $e->getMessage());
        }
    }

    /** A loop by reference leaves a reference in the array. */
    public function testTheArgumentsOfAFilterCanHoldReferences(): void
    {
        $tags = [' 助詞,係助詞', ' 助動詞'];
        foreach ($tags as &$tag) {
            $tag = trim($tag);
        }
        $args = ['tags' => &$tags];
        $tokenizer = new Tokenizer(self::dictionary());
        $tokens = (new TokenFilter('japanese_stop_tags', $args))->apply($tokenizer->tokenize('彼は読んだ'), self::dictionary());

        $this->assertSame(['彼', '読ん'], self::surfaces($tokens));
        $byName = (new TokenizerBuilder())
            ->setDictionary(self::dictionary())
            ->appendTokenFilter('japanese_stop_tags', $args)
            ->build();
        $this->assertSame(['彼', '読ん'], $byName->tokenizeSurfaces('彼は読んだ'));
    }

    public function testTheArgumentsOfAFilterCanBeLeftOut(): void
    {
        $tokens = [new Token('ABC', 0, 3, 0)];
        foreach ([[], [null], [[]]] as $args) {
            $this->assertSame(['abc'], self::surfaces((new TokenFilter('lowercase', ...$args))->apply($tokens, self::dictionary())));
            $tokenizer = (new TokenizerBuilder())
                ->setDictionary(self::dictionary())
                ->appendTokenFilter('lowercase', ...$args)
                ->build();
            $this->assertSame(['b'], $tokenizer->tokenizeSurfaces('B'));
        }
    }

    public function testAFilteredTextCorrectsOffsets(): void
    {
        $filtered = (new CharacterFilter('unicode_normalize', ['kind' => 'nfkc']))->apply('㍿の本');

        $this->assertInstanceOf(FilteredText::class, $filtered);
        $this->assertSame('株式会社の本', $filtered->text);
        // The replacement of 12 bytes, の, 本, and offsets past the end.
        foreach ([$filtered->correctStartOffset(...), $filtered->correctEndOffset(...)] as $correct) {
            $this->assertSame([0, 3, 6, 9, 9], array_map($correct, [0, 12, 15, 18, 1000]));
        }
        $this->assertSame("FilteredText(text='株式会社の本')", (string) $filtered);
    }

    public function testDeletedTextIsBeforeAStartAndAfterAnEnd(): void
    {
        $filtered = (new CharacterFilter('regex', ['pattern' => '</?b>', 'replacement' => '']))->apply('<b>東京</b>都');

        $this->assertSame('東京都', $filtered->text);
        // The start and the end of the text, and the end of 東京, the start of
        // 都.
        $this->assertSame([3, 13, 16], array_map($filtered->correctStartOffset(...), [0, 6, 9]));
        $this->assertSame([0, 9, 16], array_map($filtered->correctEndOffset(...), [0, 6, 9]));
    }

    public function testWhatIsNotAnOffsetOrATextIsRefused(): void
    {
        $normalize = new CharacterFilter('unicode_normalize', ['kind' => 'nfkc']);
        $filtered = $normalize->apply('㍿');
        foreach (['0', 1.5, null] as $offset) {
            $this->assertSame(TypeError::class, self::thrown(static fn() => $filtered->correctStartOffset($offset))::class);
            $this->assertSame(TypeError::class, self::thrown(static fn() => $filtered->correctEndOffset($offset))::class);
        }
        // The last one is not UTF-8.
        foreach ([null, 1, ['a'], "\xff"] as $text) {
            $this->assertSame(TypeError::class, self::thrown(static fn() => $normalize->apply($text))::class);
        }
    }

    public function testAProgramMakesAToken(): void
    {
        $token = new Token('東京', 3, 9, 1);

        $this->assertSame([
            'surface' => '東京', 'byte_start' => 3, 'byte_end' => 9, 'position' => 1, 'position_length' => 1,
            'word_id' => 0, 'is_unknown' => false, 'details' => [], 'dependency' => null,
        ], $token->toArray());
        $this->assertNull($token->getDetail(0));

        $dependency = new TokenDependency(0, 1, null, 'head_function', 0.5);
        $token = new Token('東京', 3, 9, 1, 2, 5, true, ['名詞', '固有名詞'], $dependency);

        $this->assertSame([
            'surface' => '東京', 'byte_start' => 3, 'byte_end' => 9, 'position' => 1, 'position_length' => 2,
            'word_id' => 5, 'is_unknown' => true, 'details' => ['名詞', '固有名詞'], 'dependency' => $dependency->toArray(),
        ], $token->toArray());
        $this->assertSame(2, $token->position_length);
        // The optional arguments by their names.
        $this->assertSame(['名詞'], (new Token('東京', 3, 9, 1, details: ['名詞']))->details);
    }

    public function testAProgramMakesADependency(): void
    {
        $dependency = new TokenDependency(3, 1, 2, 'function', 0.5);

        $this->assertSame(
            ['sentence' => 3, 'bunsetsu' => 1, 'head' => 2, 'role' => 'function', 'score' => 0.5],
            $dependency->toArray(),
        );
        $this->assertNull((new TokenDependency(0, 0, null, 'head'))->head);
        $this->assertSame(0.0, (new TokenDependency(0, 0, 1, 'head'))->score);
        $e = self::thrown(static fn() => new TokenDependency(0, 0, 1, 'tail'));
        $this->assertSame(ValueError::class, $e::class);
        $this->assertStringContainsString('got "tail"', $e->getMessage());
    }

    public function testDetailsThatAreNotStringsMakeNoToken(): void
    {
        foreach ([[1], ['名詞', null], [['名詞']]] as $details) {
            $this->assertSame(TypeError::class, self::thrown(static fn() => new Token('A', 0, 1, 0, details: $details))::class);
        }
    }

    public function testTokensMadeFromArraysAreFilteredAsThoseOfTheTokenizer(): void
    {
        $dependency = new TokenFilter(
            'japanese_dependency',
            ['model' => self::ROOT . '/resources/dependency/test_model_ipadic.bin'],
        );
        $pairs = new TokenFilter('japanese_dependency_pair', ['form' => 'word_particle']);
        $tokens = $dependency->apply((new Tokenizer(self::dictionary()))->tokenize(self::TEXT), self::dictionary());
        $made = array_map(static function (array $token): Token {
            $token['dependency'] = new TokenDependency(...$token['dependency']);
            return new Token(...$token);
        }, self::arrays($tokens));

        $this->assertSame(self::arrays($tokens), self::arrays($made));
        $expected = self::arrays($pairs->apply($tokens, self::dictionary()));
        $this->assertNotEmpty($expected);
        $this->assertSame($expected, self::arrays($pairs->apply($made, self::dictionary())));
    }

    /** What an array function or a loop by reference leaves is taken as well. */
    public function testTheArrayOfTokensCanHaveAnyKeysAndReferences(): void
    {
        $uppercase = new TokenFilter('uppercase');
        $tokens = [new Token('a', 0, 1, 0), new Token('b', 1, 2, 1), new Token('c', 2, 3, 2)];
        $some = array_filter($tokens, static fn(Token $token) => $token->surface !== 'a');
        $this->assertSame([1, 2], array_keys($some));
        $this->assertSame([0 => 'B', 1 => 'C'], self::surfaces($uppercase->apply($some, self::dictionary())));

        foreach ($tokens as &$token) {
            // $token stays a reference to the last element.
        }
        $this->assertSame(['A', 'B', 'C'], self::surfaces($uppercase->apply($tokens, self::dictionary())));
        // One token twice.
        $this->assertSame(['A', 'A'], self::surfaces($uppercase->apply([$tokens[0], $tokens[0]], self::dictionary())));
    }

    public function testTokensThatCannotBeAreRefused(): void
    {
        $lowercase = new TokenFilter('lowercase');
        $good = new Token('A', 0, 1, 0);
        $e = self::thrown(static fn() => $lowercase->apply([$good, new Token('B', 2, 1, 1)], self::dictionary()));
        $this->assertSame(ValueError::class, $e::class);
        $this->assertMatchesRegularExpression('/token 1 .*"B".* ends at 1, before/', $e->getMessage());
        $e = self::thrown(static fn() => $lowercase->apply([new Token('A', 0, 1, 0, 0)], self::dictionary()));
        $this->assertSame(ValueError::class, $e::class);
        $this->assertMatchesRegularExpression('/token 0 .* position length 0/', $e->getMessage());

        // The filter stays usable.
        $this->assertSame(['a'], self::surfaces($lowercase->apply([$good], self::dictionary())));
        $this->assertSame([], $lowercase->apply([], self::dictionary()));
    }

    public function testWhatIsNotATokenOrADictionaryIsATypeError(): void
    {
        $lowercase = new TokenFilter('lowercase');
        $good = new Token('A', 0, 1, 0);
        $others = [
            'array' => $good->toArray(), 'stdClass' => new stdClass(), 'Lindera\TokenFilter' => $lowercase,
            'null' => null, 'bool' => true, 'int' => 1, 'float' => 0.5, 'string' => 'A',
        ];
        foreach ($others as $type => $other) {
            self::assertThrows(
                TypeError::class,
                "tokens[1] must be a Lindera\\Token, got {$type}",
                static fn() => $lowercase->apply([$good, $other], self::dictionary()),
            );
        }
        // The key of the array, not the number of the token.
        self::assertThrows(
            TypeError::class,
            'tokens[5] must be a Lindera\Token, got string',
            static fn() => $lowercase->apply([3 => $good, 5 => 'A'], self::dictionary()),
        );
        // The name of an anonymous class goes on with a NUL byte and a path.
        self::assertThrows(
            TypeError::class,
            'tokens[a\0b] must be a Lindera\Token, got class@anonymous',
            static fn() => $lowercase->apply(["a\0b" => new class {}], self::dictionary()),
        );
        foreach (['A', $good, null] as $tokens) {
            $this->assertSame(TypeError::class, self::thrown(static fn() => $lowercase->apply($tokens, self::dictionary()))::class);
        }
        $this->assertSame(TypeError::class, self::thrown(static fn() => $lowercase->apply([], 'embedded://ipadic'))::class);
    }

    /** An object of a subclass that does not call the constructor has no value. */
    public function testAnObjectWithoutAValueIsAnError(): void
    {
        $token = new class extends Token {
            public function __construct() {}
        };
        $filter = new class extends TokenFilter {
            public function __construct() {}
        };
        $calls = [
            static fn() => (new TokenFilter('lowercase'))->apply([$token], self::dictionary()),
            static fn() => $filter->apply([], self::dictionary()),
            static fn() => (new TokenizerBuilder())->appendTokenFilter($filter),
        ];
        foreach ($calls as $call) {
            $e = self::thrown($call);
            $this->assertSame(Error::class, $e::class);
            $this->assertStringContainsString('is not initialized', $e->getMessage());
        }
    }

    public function testEveryMethodReturnsTheBuilder(): void
    {
        $builder = new class extends TokenizerBuilder {};
        $calls = [
            ['setMode', Mode::normal()],
            ['setDictionary', 'embedded://ipadic'],
            ['setDictionary', self::dictionary()],
            ['setUserDictionary', self::ROOT . '/resources/user_dict/ipadic_simple_userdic.csv'],
            ['setUserDictionary', Dictionary::loadUserFor(self::ROOT . '/resources/user_dict/ipadic_simple_userdic.csv', self::dictionary())],
            ['setKeepWhitespace', true],
            ['setSkipWhitespace', null],
            ['setBreakCharacters', null],
            ['setSpacePenalty', null],
            ['appendCharacterFilter', 'unicode_normalize', ['kind' => 'nfkc']],
            ['appendCharacterFilter', new CharacterFilter('unicode_normalize', ['kind' => 'nfkc'])],
            ['appendTokenFilter', 'lowercase'],
            ['appendTokenFilter', new TokenFilter('lowercase')],
        ];
        // Every method that sets or appends has a call.
        $methods = preg_grep('/^(set|append)/', get_class_methods(TokenizerBuilder::class));
        $this->assertSame([], array_diff($methods, array_column($calls, 0)));
        foreach ($calls as $arguments) {
            $method = array_shift($arguments);
            $this->assertSame($builder, $builder->$method(...$arguments), $method);
        }
        $this->assertSame(['東京スカイツリー'], $builder->build()->tokenizeSurfaces('東京スカイツリー'));
    }

    public function testTheBuilderTakesANameOrAnObjectAndNothingElse(): void
    {
        $builder = new TokenizerBuilder();
        $lowercase = new TokenFilter('lowercase');
        $mapping = new CharacterFilter('mapping', ['mapping' => ['a' => 'b']]);
        $wrong = [
            ['appendCharacterFilter', $lowercase, 'CharacterFilter, got Lindera\TokenFilter'],
            ['appendCharacterFilter', 1, 'CharacterFilter, got int'],
            ['appendTokenFilter', $mapping, 'TokenFilter, got Lindera\CharacterFilter'],
            ['appendTokenFilter', null, 'TokenFilter, got null'],
            ['setDictionary', 1, 'Dictionary, got int'],
            ['setDictionary', new class {}, 'Dictionary, got class@anonymous'],
            ['setUserDictionary', self::dictionary(), 'UserDictionary, got Lindera\Dictionary'],
        ];
        foreach ($wrong as [$method, $argument, $message]) {
            self::assertThrows(
                TypeError::class,
                "expected a string or a Lindera\\{$message}",
                static fn() => $builder->$method($argument),
            );
        }
        foreach (['appendCharacterFilter', 'appendTokenFilter', 'setDictionary', 'setUserDictionary'] as $method) {
            self::assertThrows(TypeError::class, 'expected a string in UTF-8', static fn() => $builder->$method("\xff"));
        }
        foreach ([['appendCharacterFilter', $mapping], ['appendTokenFilter', $lowercase]] as [$method, $filter]) {
            self::assertThrows(
                ValueError::class,
                'args cannot be given with a filter object, which has its own',
                static fn() => $builder->$method($filter, []),
            );
        }
        // None of them was appended.
        $tokenizer = $builder
            ->setDictionary(self::dictionary())
            ->appendCharacterFilter($mapping, null)
            ->appendTokenFilter('uppercase', null)
            ->build();
        $this->assertSame(['B'], $tokenizer->tokenizeSurfaces('a'));
    }

    public function testTheLastDictionarySetIsUsed(): void
    {
        $builder = (new TokenizerBuilder())->setDictionary('/no/such/dictionary')->setDictionary(self::dictionary());
        $this->assertSame(['彼', 'は'], $builder->build()->tokenizeSurfaces('彼は'));

        $builder->setDictionary('/no/such/dictionary');
        $this->assertSame(ValueError::class, self::thrown(static fn() => $builder->build())::class);
    }

    public function testObjectsAndNamesRunInTheOrderTheyWereAppended(): void
    {
        $mapping = static fn(string $old, string $new) => ['mapping', ['mapping' => [$old => $new]]];
        $tokenizer = (new TokenizerBuilder())
            ->setDictionary(self::dictionary())
            ->appendCharacterFilter(...$mapping('a', 'b'))
            ->appendCharacterFilter(new CharacterFilter(...$mapping('b', 'c')))
            ->appendCharacterFilter(...$mapping('c', 'd'))
            ->appendTokenFilter(new TokenFilter(...$mapping('d', 'e')))
            ->appendTokenFilter(...$mapping('e', 'f'))
            ->appendTokenFilter(new TokenFilter(...$mapping('f', 'g')))
            ->build();

        $this->assertSame(['g'], $tokenizer->tokenizeSurfaces('a'));
    }

    public function testOneFilterServesSeveralBuilders(): void
    {
        $normalize = new CharacterFilter('unicode_normalize', ['kind' => 'nfkc']);
        $baseForm = new TokenFilter('japanese_base_form');
        $results = [];
        for ($i = 0; $i < 2; $i++) {
            $tokenizer = (new TokenizerBuilder())
                ->setDictionary(self::dictionary())
                ->appendCharacterFilter($normalize)
                ->appendTokenFilter($baseForm)
                ->build();
            $results[] = self::arrays($tokenizer->tokenize('㍿の本を読んだ。'));
        }

        $this->assertSame($results[0], $results[1]);
        $this->assertContains('読む', array_column($results[0], 'surface'));
        // The filters stay usable alone.
        $this->assertSame('株式会社', $normalize->apply('㍿')->text);
    }

    public function testFromFileReturnsANewBuilder(): void
    {
        $path = tempnam(sys_get_temp_dir(), 'lindera');
        try {
            file_put_contents($path, <<<'YAML'
                segmenter:
                  mode: "normal"
                  dictionary: "embedded://ipadic"
                token_filters:
                  - kind: "uppercase"
                YAML);
            $mapping = new TokenFilter('mapping', ['mapping' => ['A' => 'X']]);
            $tokenizer = TokenizerBuilder::fromFile($path)->appendTokenFilter($mapping)->build();
            $this->assertSame(['X'], $tokenizer->tokenizeSurfaces('a'));

            // A call on a builder leaves that builder as it is.
            $builder = (new TokenizerBuilder())->setDictionary(self::dictionary());
            $loaded = $builder->fromFile($path);
            $this->assertNotSame($builder, $loaded);
            $this->assertSame(['a'], $builder->build()->tokenizeSurfaces('a'));
            $this->assertSame(['A'], $loaded->build()->tokenizeSurfaces('a'));
            // It is not of the class it is called on.
            $extended = new class extends TokenizerBuilder {};
            $this->assertSame(TokenizerBuilder::class, $extended::fromFile($path)::class);
        } finally {
            unlink($path);
        }
        $this->assertSame(ValueError::class, self::thrown(static fn() => TokenizerBuilder::fromFile('/no/such/file.yml'))::class);
    }
}
