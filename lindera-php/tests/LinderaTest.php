<?php

declare(strict_types=1);

use PHPUnit\Framework\TestCase;

class LinderaTest extends TestCase
{
    public function testVersion(): void
    {
        $version = Lindera\Dictionary::version();
        $this->assertIsString($version);
        $this->assertNotEmpty($version);
    }

    public function testPenaltyDefault(): void
    {
        $penalty = new Lindera\Penalty();
        $this->assertEquals(2, $penalty->kanji_penalty_length_threshold);
        $this->assertEquals(3000, $penalty->kanji_penalty_length_penalty);
        $this->assertEquals(7, $penalty->other_penalty_length_threshold);
        $this->assertEquals(1700, $penalty->other_penalty_length_penalty);
    }

    public function testPenaltyCustom(): void
    {
        $penalty = new Lindera\Penalty(5, 4000, 10, 2000);
        $this->assertEquals(5, $penalty->kanji_penalty_length_threshold);
        $this->assertEquals(4000, $penalty->kanji_penalty_length_penalty);
        $this->assertEquals(10, $penalty->other_penalty_length_threshold);
        $this->assertEquals(2000, $penalty->other_penalty_length_penalty);
    }

    public function testSchemaDefault(): void
    {
        $schema = Lindera\Schema::createDefault();
        $this->assertEquals(13, $schema->fieldCount());
        $fields = $schema->fields;
        $this->assertEquals('surface', $fields[0]);
        $this->assertEquals('pronunciation', $fields[12]);
    }

    public function testSchemaGetFieldIndex(): void
    {
        $schema = Lindera\Schema::createDefault();
        $this->assertEquals(0, $schema->getFieldIndex('surface'));
        $this->assertEquals(3, $schema->getFieldIndex('cost'));
        $this->assertEquals(-1, $schema->getFieldIndex('nonexistent'));
    }

    public function testSchemaGetFieldByName(): void
    {
        $schema = Lindera\Schema::createDefault();
        $field = $schema->getFieldByName('surface');
        $this->assertNotNull($field);
        $this->assertEquals(0, $field->index);
        $this->assertEquals('surface', $field->name);
        $this->assertEquals('surface', $field->field_type);
    }

    public function testSchemaCustomFields(): void
    {
        $schema = Lindera\Schema::createDefault();
        $custom = $schema->getCustomFields();
        $this->assertEquals(9, count($custom));
        $this->assertEquals('major_pos', $custom[0]);
    }

    public function testMetadataDefault(): void
    {
        $metadata = Lindera\Metadata::createDefault();
        $this->assertEquals('default', $metadata->name);
        $this->assertEquals('UTF-8', $metadata->encoding);
        $this->assertEquals(-10000, $metadata->default_word_cost);
    }

    public function testMetadataCustom(): void
    {
        $metadata = new Lindera\Metadata('test', 'EUC-JP', -5000);
        $this->assertEquals('test', $metadata->name);
        $this->assertEquals('EUC-JP', $metadata->encoding);
        $this->assertEquals(-5000, $metadata->default_word_cost);
    }

    public function testMetadataToArrayOmitsSpacePenaltyByDefault(): void
    {
        $this->assertArrayNotHasKey('space_penalty', Lindera\Metadata::createDefault()->toArray());
    }

    // #1052: ko-dic's metadata.json ships the left-space penalty rules, and
    // Metadata keeps them so a dictionary built from it applies them too.
    public function testMetadataFromKoDicJsonKeepsSpacePenalty(): void
    {
        $metadata = Lindera\Metadata::fromJsonFile(__DIR__ . '/../../lindera-ko-dic/metadata.json');
        $array = $metadata->toArray();

        $this->assertArrayHasKey('space_penalty', $array);
        $this->assertStringContainsString('JKS', $array['space_penalty']);

        $config = json_decode($array['space_penalty'], true, flags: JSON_THROW_ON_ERROR);
        $this->assertCount(2, $config['rules']);
        $this->assertSame(6000, $config['rules'][1]['cost']);
        $this->assertContains('JKS', $config['rules'][1]['pos']);
    }

    public function testFieldType(): void
    {
        $ft = new Lindera\FieldType('surface');
        $this->assertEquals('surface', $ft->value);

        $ft2 = new Lindera\FieldType('custom');
        $this->assertEquals('custom', $ft2->value);
    }

    public function testFieldTypeInvalid(): void
    {
        $this->expectException(\ValueError::class);
        new Lindera\FieldType('invalid');
    }

    public function testTokenizerBuilderBuild(): void
    {
        $builder = new Lindera\TokenizerBuilder();
        $builder->setDictionary('embedded://ipadic');
        $tokenizer = $builder->build();
        $this->assertInstanceOf(Lindera\Tokenizer::class, $tokenizer);
    }

    public function testTokenize(): void
    {
        $builder = new Lindera\TokenizerBuilder();
        $builder->setDictionary('embedded://ipadic');
        $tokenizer = $builder->build();

        $tokens = $tokenizer->tokenize('関西国際空港');
        $this->assertIsArray($tokens);
        $this->assertGreaterThan(0, count($tokens));

        $token = $tokens[0];
        $this->assertInstanceOf(Lindera\Token::class, $token);
        $this->assertIsString($token->surface);
        $this->assertNotEmpty($token->surface);
        $this->assertIsInt($token->byte_start);
        $this->assertIsInt($token->byte_end);
        $this->assertIsInt($token->position);
        $this->assertIsInt($token->word_id);
        $this->assertIsBool($token->is_unknown);
        $this->assertIsArray($token->details);
    }

    public function testTokenizeSurfacesMatchesTokenize(): void
    {
        $builder = new Lindera\TokenizerBuilder();
        $builder->setDictionary('embedded://ipadic');
        $tokenizer = $builder->build();

        foreach (['すもももももももものうち', '関西国際空港限定トートバッグ', ''] as $text) {
            $expected = array_map(
                static fn($token) => $token->surface,
                $tokenizer->tokenize($text)
            );
            $surfaces = $tokenizer->tokenizeSurfaces($text);

            $this->assertIsArray($surfaces);
            $this->assertSame($expected, $surfaces);
        }
    }

    public function testTokenizeSurfacesRepeatedCallsAreStable(): void
    {
        // The tokenizer reuses an internal lattice across calls; repeated
        // calls on one instance must keep producing identical output.
        $builder = new Lindera\TokenizerBuilder();
        $builder->setDictionary('embedded://ipadic');
        $tokenizer = $builder->build();

        $text = 'すもももももももものうち';
        $first = $tokenizer->tokenizeSurfaces($text);
        for ($i = 0; $i < 100; $i++) {
            $this->assertSame($first, $tokenizer->tokenizeSurfaces($text));
        }
    }

    public function testTokenGetDetail(): void
    {
        $builder = new Lindera\TokenizerBuilder();
        $builder->setDictionary('embedded://ipadic');
        $tokenizer = $builder->build();

        $tokens = $tokenizer->tokenize('東京');
        $this->assertGreaterThan(0, count($tokens));

        $token = $tokens[0];
        $detail0 = $token->getDetail(0);
        $this->assertIsString($detail0);

        $detailNull = $token->getDetail(100);
        $this->assertNull($detailNull);
    }

    // #952: toArray() returns plain data with natural PHP types.
    public function testTokenToArray(): void
    {
        $builder = new Lindera\TokenizerBuilder();
        $builder->setDictionary('embedded://ipadic');
        $tokenizer = $builder->build();

        $tokens = $tokenizer->tokenize('東京');
        $this->assertGreaterThan(0, count($tokens));

        $token = $tokens[0];
        $array = $token->toArray();

        $this->assertIsArray($array);
        $this->assertSame($token->surface, $array['surface']);
        $this->assertIsInt($array['byte_start']);
        $this->assertSame($token->byte_start, $array['byte_start']);
        $this->assertSame($token->byte_end, $array['byte_end']);
        $this->assertSame($token->position, $array['position']);
        $this->assertSame($token->word_id, $array['word_id']);
        $this->assertIsBool($array['is_unknown']);
        $this->assertSame($token->is_unknown, $array['is_unknown']);
        $this->assertIsArray($array['details']);
        $this->assertSame($token->details, $array['details']);

        // Serializes without a custom encoder.
        $json = json_encode($array);
        $this->assertIsString($json);
        $this->assertSame($array, json_decode($json, true));
    }

    // toArray() can be called for millions of tokens, so its arrays share
    // their keys, as the arrays of a PHP program do.
    public function testTokenToArraySharesItsKeys(): void
    {
        $dependency = new Lindera\TokenDependency(0, 0, 1, 'head');
        $token = new Lindera\Token('', 0, 0, 0, dependency: $dependency);
        $used = static function (callable $make): int {
            $arrays = [];
            $before = memory_get_usage();
            for ($i = 0; $i < 1000; $i++) {
                $arrays[] = $make($i);
            }

            return intdiv(memory_get_usage() - $before, 1000);
        };
        $written = static fn(int $i): array => [
            'surface' => '', 'byte_start' => $i, 'byte_end' => 0, 'position' => 0, 'position_length' => 1,
            'word_id' => 0, 'is_unknown' => false, 'details' => [],
            'dependency' => ['sentence' => $i, 'bunsetsu' => 0, 'head' => 1, 'role' => str_repeat('a', 4), 'score' => 0.0],
        ];
        $this->assertSame(array_keys($written(0)), array_keys($token->toArray()));
        $this->assertSame(array_keys($written(0)['dependency']), array_keys($dependency->toArray()));

        // 14 keys of their own would take 32 bytes or more each.
        $this->assertLessThan($used($written) + 200, $used(static fn() => $token->toArray()));
    }

    public function testTokenizerBuilderSetMode(): void
    {
        $builder = new Lindera\TokenizerBuilder();
        $builder->setDictionary('embedded://ipadic');
        $builder->setMode(Lindera\Mode::normal());
        $tokenizer = $builder->build();

        $tokens = $tokenizer->tokenize('関西国際空港');
        $this->assertGreaterThan(0, count($tokens));
    }

    public function testTokenizerBuilderDecomposeMode(): void
    {
        $builder = new Lindera\TokenizerBuilder();
        $builder->setDictionary('embedded://ipadic');
        $builder->setMode(Lindera\Mode::decompose());
        $tokenizer = $builder->build();

        $tokens = $tokenizer->tokenize('関西国際空港');
        $this->assertGreaterThan(0, count($tokens));
    }

    // #1137: with whitespace skipped (the default for IPADIC), "が" connects
    // to the word before the space and reads as a particle (助詞), as in
    // MeCab; with the whitespace node in the lattice, as a conjunction (接続詞).
    // null goes back to the dictionary's default.
    public function testTokenizerBuilderSetSkipWhitespace(): void
    {
        // Returns the first POS tag of "が" after calling the setter with
        // each of the values in turn.
        $posOfGa = function (?bool ...$values): string {
            $builder = new Lindera\TokenizerBuilder();
            $builder->setDictionary('embedded://ipadic');
            foreach ($values as $value) {
                $this->assertSame($builder, $builder->setSkipWhitespace($value));
            }
            foreach ($builder->build()->tokenize('Google が 新しい') as $token) {
                if ($token->surface === 'が') {
                    return $token->getDetail(0);
                }
            }
            $this->fail('no token with surface が');
        };

        $this->assertSame('助詞', $posOfGa());
        $this->assertSame('助詞', $posOfGa(true));
        $this->assertSame('接続詞', $posOfGa(false));
        $this->assertSame('助詞', $posOfGa(false, null));
        // The last call wins.
        $this->assertSame('接続詞', $posOfGa(true, false));
    }

    public function testTokenizerBuilderSetSkipWhitespaceHasNoEffectWithKeptWhitespace(): void
    {
        $surfaces = static function (?bool $skip): array {
            $builder = new Lindera\TokenizerBuilder();
            $builder->setDictionary('embedded://ipadic');
            $builder->setKeepWhitespace(true);
            $builder->setSkipWhitespace($skip);

            return $builder->build()->tokenizeSurfaces('Google が 新しい');
        };

        $kept = $surfaces(null);
        $this->assertContains(' ', $kept);
        $this->assertSame($kept, $surfaces(true));
    }

    // A value of another type must not be read as null, which would silently
    // restore the default, and the argument is required.
    public function testTokenizerBuilderSetSkipWhitespaceRejectsNonBooleans(): void
    {
        $values = [
            'string' => 'false',
            'int' => 0,
            'array' => [],
            'object' => new \stdClass(),
        ];
        $builder = new Lindera\TokenizerBuilder();
        foreach ($values as $label => $value) {
            try {
                $builder->setSkipWhitespace($value);
                $this->fail("setSkipWhitespace accepted a non-boolean: {$label}");
            } catch (\TypeError $e) {
                $this->assertStringContainsString('skip_whitespace', $e->getMessage(), $label);
            }
        }

        $this->expectException(\ArgumentCountError::class);
        $builder->setSkipWhitespace();
    }

    // #1353: "レノン・ジョン" is not in IPADIC. With "・" as a break character
    // (the default), the unknown word stops at it; with none, the katakana
    // run, "・" included, is one unknown word, as in MeCab. null goes back to
    // the default.
    public function testTokenizerBuilderSetBreakCharacters(): void
    {
        $surfaces = function (?string ...$values): array {
            $builder = new Lindera\TokenizerBuilder();
            $builder->setDictionary('embedded://ipadic');
            foreach ($values as $value) {
                $this->assertSame($builder, $builder->setBreakCharacters($value));
            }

            return $builder->build()->tokenizeSurfaces('レノン・ジョン');
        };
        $split = ['レノン', '・', 'ジョン'];
        $whole = ['レノン・ジョン'];

        $this->assertSame($split, $surfaces());
        $this->assertSame($split, $surfaces('・'));
        $this->assertSame($whole, $surfaces(''));
        // Another set replaces the default.
        $this->assertSame($whole, $surfaces('ー'));
        $this->assertSame($split, $surfaces('', null));
        // The last call wins.
        $this->assertSame($whole, $surfaces('・', ''));
    }

    // A value of another type must not be read as null, which would silently
    // restore the default, and the argument is required.
    public function testTokenizerBuilderSetBreakCharactersRejectsNonStrings(): void
    {
        $values = [
            'int' => 0,
            'bool' => true,
            'array' => ['・'],
            'object' => new \stdClass(),
        ];
        $builder = new Lindera\TokenizerBuilder();
        foreach ($values as $label => $value) {
            try {
                $builder->setBreakCharacters($value);
                $this->fail("setBreakCharacters accepted a non-string: {$label}");
            } catch (\TypeError $e) {
                $this->assertStringContainsString('break_characters', $e->getMessage(), $label);
            }
        }

        $this->expectException(\ArgumentCountError::class);
        $builder->setBreakCharacters();
    }

    // #1052: setSpacePenalty takes the same values as segmenter.space_penalty
    // in a config file. IPADIC ships no rules, so everything but `true`
    // (which requires the dictionary's rules) builds.
    public function testTokenizerBuilderSetSpacePenaltyAcceptedValues(): void
    {
        $text = '関西国際空港限定トートバッグ';
        $builder = new Lindera\TokenizerBuilder();
        $builder->setDictionary('embedded://ipadic');
        $expected = $builder->build()->tokenizeSurfaces($text);

        $values = [
            'null' => null,
            'false' => false,
            'rules' => ['rules' => [['pos' => ['JKS'], 'cost' => 6000]]],
            'empty rules' => ['rules' => []],
        ];
        foreach ($values as $label => $value) {
            $builder = new Lindera\TokenizerBuilder();
            $builder->setDictionary('embedded://ipadic');
            $builder->setSpacePenalty($value);
            $tokenizer = $builder->build();

            // No IPADIC tag matches a ko-dic rule, and the text has no
            // spaces, so the output is unchanged; this only shows that each
            // value is accepted. The effect is checked in the next test.
            $this->assertSame($expected, $tokenizer->tokenizeSurfaces($text), "space penalty: {$label}");
        }
    }

    // The rules array has to reach the segmenter: penalizing 助詞 after a
    // space changes how IPADIC reads the particle "は" in a spaced text.
    public function testTokenizerBuilderSetSpacePenaltyRulesTakeEffect(): void
    {
        // Returns the tokens as "surface/first POS tag" strings.
        $analyze = static function (mixed $value): array {
            $builder = new Lindera\TokenizerBuilder();
            $builder->setDictionary('embedded://ipadic');
            $builder->setSpacePenalty($value);

            return array_map(
                static fn($token) => $token->surface . '/' . $token->getDetail(0),
                $builder->build()->tokenize('東京 は 晴れ です')
            );
        };

        $default = $analyze(null);
        $this->assertContains('は/助詞', $default);
        $this->assertSame($default, $analyze(false));

        $penalized = $analyze(['rules' => [['pos' => ['助詞'], 'cost' => 30000]]]);
        $this->assertNotEmpty($penalized);
        $this->assertNotContains('は/助詞', $penalized);
    }

    public function testTokenizerBuilderSetSpacePenaltyTrueFailsWithoutDictionaryRules(): void
    {
        $builder = new Lindera\TokenizerBuilder();
        $builder->setDictionary('embedded://ipadic');
        // Accepted by the setter; the dictionary is only checked by build().
        $builder->setSpacePenalty(true);

        try {
            $builder->build();
            $this->fail('build() succeeded although IPADIC ships no space penalty rules');
        } catch (\ValueError $e) {
            $this->assertNotEmpty($e->getMessage());
        }

        // null restores the default, so the same builder builds again.
        $builder->setSpacePenalty(null);
        $this->assertInstanceOf(Lindera\Tokenizer::class, $builder->build());
    }

    public function testTokenizerBuilderSetSpacePenaltyRejectsInvalidValues(): void
    {
        $values = [
            'number' => 1,
            'string' => 'false',
            'list' => ['JKS'],
            'rules as string' => ['rules' => 'JKS'],
            'rule without cost' => ['rules' => [['pos' => ['JKS']]]],
            // Objects and non-finite floats fail in the Zval conversion,
            // before the core sees them; they must still be a ValueError.
            'stdClass' => new \stdClass(),
            'json_decode object' => json_decode('{"rules":[{"pos":["JKS"],"cost":6000}]}'),
            'closure' => static fn() => null,
            'NAN' => NAN,
            'INF cost' => ['rules' => [['pos' => ['JKS'], 'cost' => INF]]],
        ];
        $builder = new Lindera\TokenizerBuilder();
        foreach ($values as $label => $value) {
            try {
                $builder->setSpacePenalty($value);
                $this->fail("setSpacePenalty accepted an invalid value: {$label}");
            } catch (\ValueError $e) {
                $this->assertStringContainsString('space_penalty', $e->getMessage(), $label);
            }
        }
    }

    // #1063: the Tokenizer constructor takes the same setting as
    // setSpacePenalty, and omitting it keeps the dictionary's default.
    public function testTokenizerConstructorSpacePenaltyTakesEffect(): void
    {
        // Returns the tokens as "surface/first POS tag" strings for a
        // Tokenizer built from IPADIC with these constructor arguments.
        $analyze = static function (mixed ...$args): array {
            $tokenizer = new Lindera\Tokenizer(Lindera\Dictionary::load('embedded://ipadic'), ...$args);

            return array_map(
                static fn($token) => $token->surface . '/' . $token->getDetail(0),
                $tokenizer->tokenize('東京 は 晴れ です')
            );
        };
        $rules = ['rules' => [['pos' => ['助詞'], 'cost' => 30000]]];

        $default = $analyze();
        $this->assertContains('は/助詞', $default);
        $this->assertSame($default, $analyze(Lindera\Mode::normal(), null, null));
        $this->assertSame($default, $analyze(space_penalty: false));

        $penalized = $analyze(space_penalty: $rules);
        $this->assertNotEmpty($penalized);
        $this->assertNotContains('は/助詞', $penalized);
        $this->assertSame($penalized, $analyze(Lindera\Mode::normal(), null, $rules));
    }

    public function testTokenizerConstructorRejectsInvalidSpacePenalty(): void
    {
        $values = [
            // IPADIC ships no rules to require, as build() reports.
            'true' => true,
            'number' => 1,
            'string' => 'false',
            'rules as string' => ['rules' => 'JKS'],
            'stdClass' => new \stdClass(),
        ];
        foreach ($values as $label => $value) {
            try {
                new Lindera\Tokenizer(Lindera\Dictionary::load('embedded://ipadic'), space_penalty: $value);
                $this->fail("the constructor accepted an invalid space penalty: {$label}");
            } catch (\ValueError $e) {
                $this->assertStringContainsString('space_penalty', $e->getMessage(), $label);
            }
        }
    }

    public function testTokenizerDirect(): void
    {
        $dict = Lindera\Dictionary::load('embedded://ipadic');
        $tokenizer = new Lindera\Tokenizer($dict, Lindera\Mode::normal());

        $tokens = $tokenizer->tokenize('すもももももももものうち');
        $this->assertGreaterThan(0, count($tokens));

        // Check that surfaces join back to original text
        $surfaces = array_map(fn($t) => $t->surface, $tokens);
        $this->assertEquals('すもももももももものうち', implode('', $surfaces));
    }

    public function testTokenizeNbest(): void
    {
        $builder = new Lindera\TokenizerBuilder();
        $builder->setDictionary('embedded://ipadic');
        $tokenizer = $builder->build();

        $results = $tokenizer->tokenizeNbest('東京都', 3);
        $this->assertIsArray($results);
        $this->assertGreaterThan(0, count($results));

        $result = $results[0];
        $this->assertInstanceOf(Lindera\NbestResult::class, $result);
        $this->assertIsArray($result->tokens);
        $this->assertIsInt($result->cost);
    }

    public function testLoadDictionary(): void
    {
        $dict = Lindera\Dictionary::load('embedded://ipadic');
        $this->assertInstanceOf(Lindera\Dictionary::class, $dict);
        $this->assertNotEmpty($dict->metadataName());
        $this->assertNotEmpty($dict->metadataEncoding());
    }

    public function testDictionaryMetadata(): void
    {
        $dict = Lindera\Dictionary::load('embedded://ipadic');
        $metadata = $dict->metadata();
        $this->assertInstanceOf(Lindera\Metadata::class, $metadata);
        $this->assertNotEmpty($metadata->name);
    }

    public function testSchemaValidateRecord(): void
    {
        $schema = new Lindera\Schema(['surface', 'pos']);

        // Valid record
        $schema->validateRecord(['東京', '名詞']);
        $this->assertTrue(true); // No exception

        // Too few fields
        $this->expectException(\ValueError::class);
        $schema->validateRecord(['東京']);
    }
}
