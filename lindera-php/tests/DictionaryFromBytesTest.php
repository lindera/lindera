<?php

declare(strict_types=1);

use Lindera\Dictionary;
use Lindera\Metadata;
use Lindera\Mode;
use Lindera\Tokenizer;
use Lindera\UserDictionary;
use PHPUnit\Framework\TestCase;

/**
 * Loading a dictionary and a user dictionary from the contents of their files
 * (`Lindera\Dictionary::loadFromBytes`, `loadUserFromBytesFor`,
 * `loadUserFromBytes` and `loadUserBinFromBytes`).
 */
final class DictionaryFromBytesTest extends TestCase
{
    /** The source of a dictionary with one entry, 東京. */
    private const FIXTURE = __DIR__ . '/../../resources/connection_id_mapping';

    /** The files a dictionary is loaded from. */
    private const DICTIONARY_FILES = [
        'metadata.json', 'char_def.bin', 'matrix.mtx', 'dict.trie', 'dict.valsidx', 'dict.vals', 'dict.wordsidx',
        'dict.words', 'unk.bin',
    ];

    /** The entry of the dictionary, and a word that is not in it. */
    private const TEXT = '東京都';

    private const USER_TEXT = '東京スカイツリーへ行く';

    private const SIMPLE_CSV = "東京スカイツリー,カスタム名詞,トウキョウスカイツリー\n";

    /** The context ID of line 2 is outside IPADIC's 1316 x 1316 connection matrix. */
    private const OUT_OF_RANGE_CSV
        = "東京タワー,1288,1288,-1000,名詞,固有名詞,一般,*,*,*,東京タワー,トウキョウタワー,トウキョウタワー\n"
        . "東京スカイツリー,60000,1288,-1000,名詞,固有名詞,一般,*,*,*,東京スカイツリー,トウキョウスカイツリー,トウキョウスカイツリー\n";

    /** The directory of the dictionary built from the fixture. */
    private static string $directory;

    /** @var array<string, string> The contents of its files, by their names. */
    private static array $files;

    private static Dictionary $ipadic;

    public static function setUpBeforeClass(): void
    {
        self::$directory = sys_get_temp_dir() . '/lindera-from-bytes-' . bin2hex(random_bytes(8));
        mkdir(self::$directory);
        $metadata = Metadata::fromJsonFile(self::FIXTURE . '/metadata.json');
        Dictionary::build(self::FIXTURE . '/source', self::$directory . '/dictionary', $metadata);
        self::$files = [];
        foreach (array_diff(scandir(self::$directory . '/dictionary'), ['.', '..']) as $name) {
            self::$files[$name] = file_get_contents(self::$directory . "/dictionary/{$name}");
        }
        self::$ipadic = Dictionary::load('embedded://ipadic');
    }

    public static function tearDownAfterClass(): void
    {
        foreach ([self::$directory . '/dictionary', self::$directory] as $directory) {
            foreach (array_filter(glob("{$directory}/*"), is_file(...)) as $file) {
                unlink($file);
            }
            rmdir($directory);
        }
    }

    /**
     * Returns the tokens of `$text` as arrays.
     *
     * @return list<array<string, mixed>>
     */
    private static function tokens(Dictionary $dictionary, string $text, ?UserDictionary $userDictionary = null): array
    {
        $tokens = (new Tokenizer($dictionary, Mode::normal(), $userDictionary))->tokenize($text);
        return array_map(static fn($token) => $token->toArray(), $tokens);
    }

    /**
     * Returns the class and the message of what `$fn` throws.
     */
    private static function failure(callable $fn): string
    {
        try {
            $fn();
        } catch (\Throwable $e) {
            return get_class($e) . ': ' . $e->getMessage();
        }
        return 'nothing was thrown';
    }

    /**
     * Asserts that `$files` give the dictionary that its directory gives.
     *
     * @param array<int|string, string> $files
     */
    private function assertLoads(array $files, string $message = ''): void
    {
        $expected = self::tokens(Dictionary::load(self::$directory . '/dictionary'), self::TEXT);
        self::assertSame($expected, self::tokens(Dictionary::loadFromBytes($files), self::TEXT), $message);
    }

    public function testADictionaryIsLoadedFromTheContentsOfItsFiles(): void
    {
        self::assertSame([], array_diff(self::DICTIONARY_FILES, array_keys(self::$files)));
        $dictionary = Dictionary::loadFromBytes(self::$files);
        self::assertSame(['東京', '都'], array_column(self::tokens($dictionary, self::TEXT), 'surface'));
        self::assertSame('connection_id_mapping', $dictionary->metadataName());
        self::assertSame('UTF-8', $dictionary->metadataEncoding());
        self::assertEquals(
            Dictionary::load(self::$directory . '/dictionary')->metadata()->toArray(),
            $dictionary->metadata()->toArray(),
        );

        $this->assertLoads(self::$files);
        $reversed = array_reverse(array_intersect_key(self::$files, array_flip(self::DICTIONARY_FILES)));
        self::assertCount(count(self::DICTIONARY_FILES), $reversed);
        $this->assertLoads($reversed, 'only its files, in reverse');
    }

    public function testOtherFilesCanBeAmongThem(): void
    {
        $others = ['NOTICE.txt' => 'a notice', 'empty' => '', '' => 'no name', '辞書.txt' => "\xFF",
            "caf\xE9.txt" => 'a name that is not UTF-8', "a\0b" => 'a name with a NUL byte'];
        $this->assertLoads($others + self::$files);

        // PHP makes this key an int.
        $numbered = ['2026' => 'a name of digits'] + self::$files;
        self::assertSame(2026, array_key_first($numbered));
        $this->assertLoads($numbered);
    }

    public function testAContentCanBeAReference(): void
    {
        $files = self::$files;
        foreach ($files as &$content) {
            $references[] = &$content;
        }
        self::assertCount(count(self::$files), $references);
        $this->assertLoads($files);
    }

    /**
     * As an application in a PHAR reads the files it has, and a program those
     * of a release archive.
     */
    public function testTheFilesCanBeReadThroughTheStreamPhar(): void
    {
        $archive = self::$directory . '/dictionary.zip';
        $zip = new \PharData($archive);
        foreach (self::$files as $name => $content) {
            $zip->addFromString("dictionary/{$name}", $content);
        }
        unset($zip);

        $directory = "phar://{$archive}/dictionary";
        self::assertStringStartsWith(
            'ValueError: Failed to load dictionary from ',
            self::failure(static fn() => Dictionary::load($directory)),
        );
        $files = [];
        foreach (scandir($directory) as $name) {
            $files[$name] = file_get_contents("{$directory}/{$name}");
        }
        $this->assertLoads($files);
    }

    public function testTheProgramCanChangeTheContentsAfterTheCall(): void
    {
        $files = [];
        foreach (array_keys(self::$files) as $name) {
            $files[$name] = file_get_contents(self::$directory . "/dictionary/{$name}");
        }
        $dictionary = Dictionary::loadFromBytes($files);
        $expected = self::tokens($dictionary, self::TEXT);
        foreach (array_keys($files) as $name) {
            // In place, as no other variable has the string.
            for ($i = 0; $i < strlen($files[$name]); $i++) {
                $files[$name][$i] = "\0";
            }
        }
        unset($files);
        self::assertSame($expected, self::tokens($dictionary, self::TEXT));
        $this->assertLoads(self::$files, 'the contents of the other tests');
    }

    public function testAFileThatIsMissingIsNamed(): void
    {
        foreach (self::DICTIONARY_FILES as $name) {
            $files = array_diff_key(self::$files, [$name => '']);
            self::assertMatchesRegularExpression(
                '/^ValueError: Failed to load dictionary from bytes: .*have no ' . preg_quote($name, '/') . '\)$/',
                self::failure(static fn() => Dictionary::loadFromBytes($files)),
            );
        }
        // An array without the names is one without the files.
        foreach ([[], array_values(self::$files)] as $files) {
            self::assertStringContainsString(
                'have no metadata.json',
                self::failure(static fn() => Dictionary::loadFromBytes($files)),
            );
        }
    }

    public function testADictionaryOfAnotherFormatVersionIsRefused(): void
    {
        $metadata = json_decode(self::$files['metadata.json'], true, flags: JSON_THROW_ON_ERROR);
        $metadata['format_version'] = 9999;
        $files = ['metadata.json' => json_encode($metadata, JSON_THROW_ON_ERROR)] + self::$files;
        $failure = self::failure(static fn() => Dictionary::loadFromBytes($files));
        self::assertStringStartsWith('ValueError: Failed to load dictionary from bytes: ', $failure);
        self::assertStringContainsString('has format version 9999, but this build', $failure);
    }

    public function testAContentThatIsCutIsRefused(): void
    {
        foreach (['metadata.json', 'matrix.mtx', 'unk.bin'] as $name) {
            $files = [$name => substr(self::$files[$name], 0, 5)] + self::$files;
            self::assertStringStartsWith(
                'ValueError: Failed to load dictionary from bytes: ',
                self::failure(static fn() => Dictionary::loadFromBytes($files)),
                $name,
            );
        }
    }

    public function testAContentOfAnotherTypeIsRefused(): void
    {
        $contents = [null, 5, 1.5, false, ['a'], new \SplFileInfo('dict.vals'), new \Exception('a Stringable')];
        $expected = [];
        $got = [];
        foreach ($contents as $content) {
            $expected[] = 'TypeError: files["dict.vals"] must be a string, got ' . get_debug_type($content);
            $files = ['dict.vals' => $content] + self::$files;
            $got[] = self::failure(static fn() => Dictionary::loadFromBytes($files));
        }
        self::assertSame($expected, $got);

        // A file that is not read is checked too: `false` is what
        // file_get_contents() gives for a file it cannot read.
        $files = self::$files + ['LICENSE' => false];
        self::assertSame(
            'TypeError: files["LICENSE"] must be a string, got bool',
            self::failure(static fn() => Dictionary::loadFromBytes($files)),
        );
    }

    public function testFilesThatAreNotAnArrayAreRefused(): void
    {
        foreach ([null, 'metadata.json', 5, new \ArrayObject(self::$files)] as $files) {
            self::assertSame(
                'TypeError: Invalid value given for argument `files`.',
                self::failure(static fn() => Dictionary::loadFromBytes($files)),
                get_debug_type($files),
            );
        }
    }

    public function testAUserDictionaryIsLoadedFromTheContentOfItsFile(): void
    {
        $csv = self::$directory . '/userdic.csv';
        $bin = self::$directory . '/userdic.bin';
        file_put_contents($csv, self::SIMPLE_CSV);
        Dictionary::buildUserFor($csv, $bin, self::$ipadic);
        $metadata = self::$ipadic->metadata();
        $tokens = static fn(UserDictionary $user): array => self::tokens(self::$ipadic, self::USER_TEXT, $user);

        $expected = $tokens(Dictionary::loadUserFor($csv, self::$ipadic));
        self::assertSame(['東京スカイツリー', 'カスタム名詞'], [$expected[0]['surface'], $expected[0]['details'][0]]);
        self::assertNotSame($expected, self::tokens(self::$ipadic, self::USER_TEXT));

        self::assertSame($expected, $tokens(Dictionary::loadUserFromBytesFor(self::SIMPLE_CSV, self::$ipadic)));
        self::assertSame(
            $tokens(Dictionary::loadUser($csv, $metadata)),
            $tokens(Dictionary::loadUserFromBytes(self::SIMPLE_CSV, $metadata)),
        );
        self::assertSame($expected, $tokens(Dictionary::loadUserBinFromBytes(file_get_contents($bin))));
    }

    public function testAUserDictionaryIsBuiltWithTheMetadataItIsGiven(): void
    {
        // At the highest cost, the word is not taken.
        $user = Dictionary::loadUserFromBytes(self::SIMPLE_CSV, new Metadata(default_word_cost: 32767));
        $surfaces = array_column(self::tokens(self::$ipadic, self::USER_TEXT, $user), 'surface');
        self::assertNotContains('東京スカイツリー', $surfaces);
    }

    public function testTheContextIdsOfAUserDictionaryAreChecked(): void
    {
        $failure = self::failure(
            static fn() => Dictionary::loadUserFromBytesFor(self::OUT_OF_RANGE_CSV, self::$ipadic),
        );
        self::assertStringStartsWith('ValueError: Failed to load user dictionary from bytes: ', $failure);
        self::assertStringContainsString("line 2 (surface: '東京スカイツリー')", $failure);
        self::assertStringContainsString('left context id 60000 is out of range', $failure);

        // Without the dictionary, when the two are combined.
        $user = Dictionary::loadUserFromBytes(self::OUT_OF_RANGE_CSV, self::$ipadic->metadata());
        self::assertStringContainsString(
            'left context id 60000 is out of range',
            self::failure(static fn() => self::tokens(self::$ipadic, self::USER_TEXT, $user)),
        );
    }

    public function testAUserDictionaryThatCannotBeReadIsRefused(): void
    {
        $metadata = self::$ipadic->metadata();
        $calls = [
            'a CSV for a dictionary' => static fn() => Dictionary::loadUserFromBytesFor("one field\n", self::$ipadic),
            'a CSV with metadata' => static fn() => Dictionary::loadUserFromBytes("one field\n", $metadata),
            'a .bin' => static fn() => Dictionary::loadUserBinFromBytes(self::SIMPLE_CSV),
        ];
        foreach ($calls as $what => $call) {
            self::assertStringStartsWith(
                'ValueError: Failed to load user dictionary from bytes: ',
                self::failure($call),
                $what,
            );
        }
    }

    public function testAUserDictionaryOfAnotherTypeIsRefused(): void
    {
        $metadata = self::$ipadic->metadata();
        foreach ([null, 5, new \Exception('a Stringable')] as $value) {
            $failures = [
                self::failure(static fn() => Dictionary::loadUserFromBytesFor($value, self::$ipadic)),
                self::failure(static fn() => Dictionary::loadUserFromBytes($value, $metadata)),
                self::failure(static fn() => Dictionary::loadUserBinFromBytes($value)),
            ];
            self::assertSame([
                'TypeError: Invalid value given for argument `csv`.',
                'TypeError: Invalid value given for argument `csv`.',
                'TypeError: Invalid value given for argument `bin`.',
            ], $failures, get_debug_type($value));
        }
    }
}
