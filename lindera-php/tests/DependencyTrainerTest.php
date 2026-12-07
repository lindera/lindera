<?php

declare(strict_types=1);

use PHPUnit\Framework\TestCase;

/**
 * The training of a dependency model (lindera/lindera#1544):
 * `Lindera\Trainer::trainChunker()` and `trainParser()`, on the training data
 * of the tests of the bindings.
 */
class DependencyTrainerTest extends TestCase
{
    private const TRAINING = __DIR__ . '/../../resources/dependency/training/train.lattice';
    private const TEXT = '彼は本を読んだ。';
    private const MISSING = '/nonexistent/issue1544';

    protected function setUp(): void
    {
        if (!method_exists(Lindera\Trainer::class, 'trainChunker')) {
            $this->markTestSkipped('train feature not available');
        }
    }

    /**
     * Calls `$fn` with a new directory, which is removed afterwards.
     */
    private static function withDirectory(callable $fn): mixed
    {
        $dir = sys_get_temp_dir() . '/lindera-dependency-' . bin2hex(random_bytes(8));
        mkdir($dir);
        try {
            return $fn($dir);
        } finally {
            foreach ((array) glob($dir . '/*') as $file) {
                unlink((string) $file);
            }
            rmdir($dir);
        }
    }

    /**
     * Trains a chunker and then a parser into one model file in `$dir`, and
     * returns its path.
     *
     * @param array<string, mixed> $parserSettings
     */
    private static function train(string $dir, array $parserSettings = []): string
    {
        $chunker = $dir . '/chunker.bin';
        $model = $dir . '/model.bin';
        Lindera\Trainer::trainChunker(self::TRAINING, $chunker, threads: 1);
        Lindera\Trainer::trainParser(self::TRAINING, $model, ...['chunker' => $chunker, ...$parserSettings]);
        return $model;
    }

    public function testTheTokenFilterReadsATrainedModel(): void
    {
        self::withDirectory(function (string $dir): void {
            $builder = new Lindera\TokenizerBuilder();
            $builder->setDictionary('embedded://ipadic');
            $builder->appendTokenFilter('japanese_dependency', ['model' => self::train($dir)]);
            $tokens = $builder->build()->tokenize(self::TEXT);
            $this->assertNotEmpty($tokens);
            foreach ($tokens as $token) {
                $this->assertNotNull($token->dependency, $token->surface);
            }
        });
    }

    public function testTheSameSettingsGiveTheSameModelAndAnotherSettingAnother(): void
    {
        $settings = ['algorithm' => 'pa', 'cost' => 0.002, 'iterations' => 3, 'seed' => 7];
        $models = array_map(
            fn(array $each): string => (string) self::withDirectory(
                fn(string $dir): string => (string) file_get_contents(self::train($dir, $each)),
            ),
            [$settings, $settings, ['quantization' => 'f32', 'min_count' => 2]],
        );
        $this->assertSame($models[0], $models[1]);
        $this->assertNotSame($models[0], $models[2]);
    }

    /**
     * A setting that is not accepted throws a `ValueError` before any file
     * is read.
     */
    public function testASettingIsCheckedBeforeAnyFile(): void
    {
        $cases = [
            [fn() => Lindera\Trainer::trainChunker(self::MISSING, self::MISSING, dictionary: 'jumandic'),
                'there is no schema for the dictionary jumandic; there are schemas for ipadic, unidic, unidic-cwj, unidic-csj'],
            [fn() => Lindera\Trainer::trainChunker(self::MISSING, self::MISSING, lambda: -1.0),
                'lambda must be a finite number >= 0, got -1'],
            [fn() => Lindera\Trainer::trainChunker(self::MISSING, self::MISSING, max_iterations: 0),
                'max_iterations must be an integer between 1 and 18446744073709551615, got 0'],
            [fn() => Lindera\Trainer::trainParser(self::MISSING, self::MISSING, quantization: 'f16'),
                "quantization must be 'f32', 'i16' or 'i8', got 'f16'"],
            [fn() => Lindera\Trainer::trainParser(self::MISSING, self::MISSING, bits: 31),
                'bits must be an integer from 1 to 30, got 31'],
        ];
        foreach ($cases as [$call, $message]) {
            try {
                $call();
                $this->fail('accepted: ' . $message);
            } catch (ValueError $e) {
                $this->assertSame(ValueError::class, $e::class);
                $this->assertSame($message, $e->getMessage());
            }
        }
    }

    public function testAFailureOnceTheFilesAreReadIsAValueError(): void
    {
        self::withDirectory(function (string $dir): void {
            $missing = $dir . '/missing.lattice';
            try {
                Lindera\Trainer::trainChunker($missing, $dir . '/model.bin');
                $this->fail('trained from a missing file');
            } catch (ValueError $e) {
                $this->assertStringStartsWith("cannot open {$missing}: ", $e->getMessage());
            }
        });
    }

    public function testTheModelFileOfAParserIsNotAChunker(): void
    {
        self::withDirectory(function (string $dir): void {
            $parserOnly = $dir . '/parser.bin';
            Lindera\Trainer::trainParser(self::TRAINING, $parserOnly);
            try {
                Lindera\Trainer::trainParser(self::TRAINING, $dir . '/model.bin', chunker: $parserOnly);
                $this->fail('took the model file of a parser as a chunker');
            } catch (ValueError $e) {
                $this->assertSame("{$parserOnly}: the model has no chunker", $e->getMessage());
            }
        });
    }
}
