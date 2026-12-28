<?php

declare(strict_types=1);

use Lindera\TokenFilter;
use Lindera\TokenizerBuilder;
use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\Attributes\TestWith;
use PHPUnit\Framework\TestCase;

/**
 * `TokenizerBuilder::fromConfig()` (lindera/lindera#1721). That a
 * configuration with filters gives the tokens of the shared cases is in
 * `FilterObjectsTest`.
 */
class FromConfigTest extends TestCase
{
    private const VARIABLES = ['LINDERA_CONFIG_FILE', 'LINDERA_CONFIG_PATH'];

    private const WITH_A_FILTER = __DIR__ . '/../../lindera-analysis/tests/fixtures/uppercase-config.yaml';

    /** @var array<string, string|false> */
    private array $variables = [];

    /** The variables of the shell that runs the tests do not reach them. */
    protected function setUp(): void
    {
        foreach (self::VARIABLES as $name) {
            $this->variables[$name] = getenv($name);
            putenv($name);
        }
    }

    protected function tearDown(): void
    {
        foreach ($this->variables as $name => $value) {
            putenv($value === false ? $name : "$name=$value");
        }
    }

    /**
     * The surfaces of a text that the filter of the file changes.
     *
     * @return array<string>
     */
    private static function surfaces(TokenizerBuilder $builder): array
    {
        return $builder->setDictionary('embedded://ipadic')->build()->tokenizeSurfaces('a');
    }

    #[TestWith(['LINDERA_CONFIG_FILE'])]
    #[TestWith(['LINDERA_CONFIG_PATH'])]
    public function testItDoesNotReadTheFileTheEnvironmentNames(string $variable): void
    {
        $this->assertSame(['a'], self::surfaces(new TokenizerBuilder()));
        putenv("$variable=" . self::WITH_A_FILTER);
        $this->assertSame(['A'], self::surfaces(new TokenizerBuilder()));
        $this->assertSame(['a'], self::surfaces(TokenizerBuilder::fromConfig([])));
    }

    public function testAMissingFileInTheEnvironmentDoesNotMatter(): void
    {
        putenv('LINDERA_CONFIG_FILE=/no/such/lindera.yml');
        try {
            new TokenizerBuilder();
            $this->fail('nothing was thrown');
        } catch (ValueError $e) {
            $this->assertStringContainsString('/no/such/lindera.yml', $e->getMessage());
        }
        $this->assertSame(['a'], self::surfaces(TokenizerBuilder::fromConfig([])));
    }

    public function testAFilterIsAppendedAfterThoseOfTheConfiguration(): void
    {
        $builder = TokenizerBuilder::fromConfig(['token_filters' => [['kind' => 'uppercase']]]);
        $builder->appendTokenFilter(new TokenFilter('mapping', ['mapping' => ['A' => 'X']]));
        $this->assertSame(['X'], self::surfaces($builder));
    }

    /** The keys of an array of filters may have gaps, as after array_filter and unset. The filters keep their order. */
    public function testFiltersWhoseKeysHaveGapsAreAList(): void
    {
        $xForA = ['kind' => 'mapping', 'args' => ['mapping' => ['A' => 'X']]];
        $filters = array_filter([null, 10 => ['kind' => 'uppercase'], 2 => $xForA]);
        $this->assertSame([10, 2], array_keys($filters));

        $builder = TokenizerBuilder::fromConfig(['token_filters' => $filters]);
        $this->assertSame(['X'], self::surfaces($builder));

        $normalized = [1 => ['kind' => 'unicode_normalize', 'args' => ['kind' => 'nfkc']]];
        $builder = TokenizerBuilder::fromConfig(['character_filters' => $normalized, 'token_filters' => $filters]);
        $this->assertSame(['X'], self::surfaces($builder));
    }

    /** `[]` is an empty list and an empty associative array: here it is the latter. */
    public function testAnEmptySegmenterHasNoSettings(): void
    {
        $this->assertSame(['a'], self::surfaces(TokenizerBuilder::fromConfig(['segmenter' => []])));
    }

    /**
     * @return array<string, array{array<mixed>, string}>
     */
    public static function refused(): array
    {
        $segmenter = '`segmenter` of the tokenizer configuration must be a mapping, got ';

        return [
            'a list' => [['lindera.yml'], 'the tokenizer configuration must be a mapping, got a list'],
            'a segmenter that is a list' => [['segmenter' => ['normal']], $segmenter . 'a list'],
            'a segmenter that is a string' => [['segmenter' => 'normal'], $segmenter . 'a string'],
            'a segmenter that is a number' => [['segmenter' => 1], $segmenter . 'a number'],
        ];
    }

    #[DataProvider('refused')]
    public function testWhatIsNoAssociativeArrayIsRefused(array $config, string $message): void
    {
        $this->expectException(ValueError::class);
        $this->expectExceptionMessageMatches('/^' . preg_quote($message, '/') . '$/');
        TokenizerBuilder::fromConfig($config);
    }

    #[TestWith([null])]
    #[TestWith(['lindera.yml'])]
    #[TestWith([1])]
    public function testAnotherTypeIsRefused(mixed $config): void
    {
        $this->expectException(TypeError::class);
        TokenizerBuilder::fromConfig($config);
    }

    public function testAValueWithoutJsonIsRefused(): void
    {
        $this->expectException(TypeError::class);
        $this->expectExceptionMessage(
            'config must hold only null, booleans, integers, finite floats, strings and arrays'
        );
        TokenizerBuilder::fromConfig(['segmenter' => ['mode' => new stdClass()]]);
    }

    public function testAnInvalidSettingIsReportedByBuild(): void
    {
        $builder = TokenizerBuilder::fromConfig(['token_filters' => [['kind' => 'no_such']]]);
        $this->expectException(ValueError::class);
        self::surfaces($builder);
    }

    /**
     * In a process of its own: a warning is written once per process (#1728).
     * The process loads the extension this one loaded, found in
     * `/proc/self/maps`. An empty array for `args` is no mistake: it is no
     * arguments.
     */
    public function testAMistakeIsOnTheStandardErrorOnce(): void
    {
        $maps = @file_get_contents('/proc/self/maps');
        if ($maps === false || preg_match('/\s(\/\S*liblindera_php\.so)$/m', $maps, $match) !== 1) {
            $this->markTestSkipped('needs /proc/self/maps to find the extension');
        }
        $script = <<<'PHP'
            for ($i = 0; $i < 2; $i++) {
                Lindera\TokenizerBuilder::fromConfig(['token_filter' => []]);
                new Lindera\TokenFilter('length', ['minimum' => 2]);
                new Lindera\TokenFilter('length', []);
            }
            PHP;
        $command = [PHP_BINARY, '-n', '-d', 'extension=' . $match[1], '-r', $script];
        $process = proc_open($command, [2 => ['pipe', 'w']], $pipes);
        $this->assertIsResource($process);
        $stderr = (string) stream_get_contents($pipes[2]);
        fclose($pipes[2]);
        $this->assertSame(0, proc_close($process), $stderr);
        $this->assertSame([
            'Warning: unknown key `token_filter` in the tokenizer configuration, which takes `segmenter`, '
                . '`character_filters` and `token_filters`; it is ignored, and will be an error in v8.0.0',
            'Warning: unknown argument `minimum` of the token filter `length`, which takes `min` and `max`; '
                . 'it is ignored, and will be an error in v8.0.0',
        ], explode("\n", rtrim($stderr)));
    }
}
