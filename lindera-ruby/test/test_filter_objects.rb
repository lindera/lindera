# frozen_string_literal: true

require 'json'
require 'tmpdir'
require_relative 'test_helper'

# The filters as objects of their own (#1702).
#
# The cases are the ones every binding runs, written from the results of the
# tokenizer of Rust: `lindera-binding/tests/filter_cases.json`. The Korean ones
# need ko-dic, which the build of these tests does not have.
module FilterCases
  ROOT = File.expand_path('../..', __dir__)
  SHARED = JSON.parse(
    File.read(File.join(ROOT, 'lindera-binding/tests/filter_cases.json'), encoding: 'UTF-8').gsub('$ROOT', ROOT)
  )
  CASES = SHARED['cases'].select { |c| c['dictionary'] == 'embedded://ipadic' }
  DICTIONARY = Lindera.load_dictionary('embedded://ipadic')
  TEXT = '彼は本を読んだ。'

  # The loaded user dictionary of a case, or nil.
  def user_dictionary(example)
    path = example['user_dictionary']
    path && Lindera.load_user_dictionary_for(path, DICTIONARY)
  end

  # The tokens of a case, as `Token#to_h` gives them.
  def expected(example)
    # The offsets in UTF-16 are for Java and C#.
    example['tokens'].map do |token|
      token = JSON.parse(JSON.generate(token), symbolize_names: true)
      token.except(:start, :end)
    end
  end

  # The tokens as hashes.
  def hashes(tokens)
    tokens.map(&:to_h)
  end

  # The surfaces of the tokens.
  def surfaces(tokens)
    tokens.map(&:surface)
  end
end

# Each kind of filter gives the same tokens alone as in a tokenizer.
class TestSharedFilterCases < Minitest::Test
  include FilterCases

  def test_the_shared_cases_are_all_there
    # A case file without cases would leave the class without the tests below.
    kinds = CASES.flat_map { |c| c['token_filters'].map { |filter| filter['kind'] } }

    assert_operator CASES.length, :>=, 30
    assert_includes kinds, 'japanese_compound_word'
    assert(CASES.any? { |c| c['character_filters'].any? })
  end

  CASES.each do |example|
    define_method("test_by_hand: #{example['name']}") { check_by_hand(example) }
    define_method("test_as_objects: #{example['name']}") { check_as_objects(example) }
    define_method("test_by_name: #{example['name']}") { check_by_name(example) }
    define_method("test_in_a_configuration: #{example['name']}") { check_in_a_configuration(example) }
  end

  private

  # The filters applied one by one.
  def check_by_hand(example)
    applied = []
    text = example['character_filters'].reduce(example['text']) do |before, filter|
      applied << Lindera::CharacterFilter.new(filter['kind'], filter['args']).apply(before)
      applied.last.text
    end

    assert_equal example['filtered_text'], text

    tokenizer = Lindera::Tokenizer.new(DICTIONARY, Lindera::Mode.from_str(example['mode']), user_dictionary(example))
    tokens = example['token_filters'].reduce(tokenizer.tokenize(text)) do |before, filter|
      given = hashes(before)
      after = Lindera::TokenFilter.new(filter['kind'], filter['args']).apply(before, DICTIONARY)
      # The tokens given stay as they are.
      assert_equal given, hashes(before)
      after
    end
    result = hashes(tokens).each do |token|
      applied.reverse_each do |filtered|
        token[:byte_start] = filtered.correct_start_offset(token[:byte_start])
        token[:byte_end] = filtered.correct_end_offset(token[:byte_end])
      end
    end

    assert_equal expected(example), result
  end

  # The filters appended to a builder as objects.
  def check_as_objects(example)
    builder = Lindera::TokenizerBuilder.new
                                       .set_dictionary(DICTIONARY)
                                       .set_mode(Lindera::Mode.from_str(example['mode']))
    builder.set_user_dictionary(user_dictionary(example)) if example['user_dictionary']
    example['character_filters'].each do |filter|
      builder.append_character_filter(Lindera::CharacterFilter.new(filter['kind'], filter['args']))
    end
    example['token_filters'].each do |filter|
      builder.append_token_filter(Lindera::TokenFilter.new(filter['kind'], filter['args']))
    end

    assert_equal expected(example), hashes(builder.build.tokenize(example['text']))
  end

  # The filters appended to a builder by their names.
  def check_by_name(example)
    builder = Lindera::TokenizerBuilder.new
                                       .set_dictionary(example['dictionary'])
                                       .set_mode(Lindera::Mode.from_str(example['mode']))
    builder.set_user_dictionary(example['user_dictionary']) if example['user_dictionary']
    example['character_filters'].each { |f| builder.append_character_filter(f['kind'], f['args']) }
    example['token_filters'].each { |f| builder.append_token_filter(f['kind'], f['args']) }

    assert_equal expected(example), hashes(builder.build.tokenize(example['text']))
  end

  # The settings and the filters as one configuration.
  def check_in_a_configuration(example)
    segmenter = example.slice('dictionary', 'mode', 'user_dictionary').compact
    config = example.slice('character_filters', 'token_filters').merge('segmenter' => segmenter)
    tokenizer = Lindera::TokenizerBuilder.from_config(config).build

    assert_equal expected(example), hashes(tokenizer.tokenize(example['text']))
  end
end

# How a filter is made and applied, and how a program makes tokens.
class TestFilterObjects < Minitest::Test
  include FilterCases

  def test_a_wrong_filter_fails_when_it_is_made
    makers = { 'character_filter' => Lindera::CharacterFilter, 'token_filter' => Lindera::TokenFilter }

    refute_empty SHARED['refused']
    SHARED['refused'].each do |refused|
      error = assert_raises(RuntimeError) { makers[refused['filter']].new(refused['kind'], refused['args']) }

      assert_equal refused['message'], error.message
    end
  end

  def test_a_file_a_filter_cannot_read_is_an_error
    error = assert_raises(RuntimeError) do
      Lindera::TokenFilter.new('japanese_dependency', { 'model' => '/no/such.model' })
    end

    assert_includes error.message, 'cannot read the dependency model'
  end

  def test_arguments_that_cannot_be_converted_are_refused
    [Lindera::CharacterFilter, Lindera::TokenFilter].each do |filter|
      [{ 'mapping' => Object.new }, { 'mapping' => 2**70 }, { 'mapping' => Float::NAN }, [], '{}', 3].each do |args|
        assert_raises(TypeError, args.inspect) { filter.new('mapping', args) }
      end
      assert_raises(TypeError) { filter.new(3) }
      assert_raises(ArgumentError) { filter.new }
      assert_raises(ArgumentError) { filter.new('mapping', {}, {}) }
    end
  end

  def test_the_arguments_of_a_filter_can_be_left_out
    tokens = [Lindera::Token.new('ABC', 0, 3, 0)]
    [[], [nil], [{}]].each do |args|
      assert_equal ['abc'], surfaces(Lindera::TokenFilter.new('lowercase', *args).apply(tokens, DICTIONARY))
      assert_equal ['b'], surfaces(
        Lindera::TokenizerBuilder.new.set_dictionary(DICTIONARY).append_token_filter('lowercase', *args)
                                 .build.tokenize('B')
      )
    end
  end

  # A hash without braces as the last argument is the hash, not keywords.
  def test_the_arguments_of_a_filter_can_have_no_braces
    normalize = Lindera::CharacterFilter.new('unicode_normalize', 'kind' => 'nfkc')

    assert_equal '株式会社', normalize.apply('㍿').text
    stop_tags = Lindera::TokenFilter.new('japanese_stop_tags', 'tags' => ['助詞,係助詞'])
    tokenizer = Lindera::TokenizerBuilder.new.set_dictionary(DICTIONARY)
                                         .append_character_filter('unicode_normalize', 'kind' => 'nfkc')
                                         .append_token_filter('japanese_stop_tags', 'tags' => ['助詞,係助詞'])
                                         .build
    tokens = Lindera::Tokenizer.new(DICTIONARY).tokenize(TEXT)

    assert_equal %w[彼 本 を 読ん だ 。], surfaces(stop_tags.apply(tokens, DICTIONARY))
    assert_equal %w[株式会社 彼 本], surfaces(tokenizer.tokenize('㍿彼は本'))
  end

  def test_a_filtered_text_corrects_offsets
    filtered = Lindera::CharacterFilter.new('unicode_normalize', { 'kind' => 'nfkc' }).apply('㍿の本')

    assert_instance_of Lindera::FilteredText, filtered
    assert_equal '株式会社の本', filtered.text
    assert_equal Encoding::UTF_8, filtered.text.encoding
    # The replacement of 12 bytes, の, 本, and offsets past the end.
    %i[correct_start_offset correct_end_offset].each do |correct|
      corrected = [0, 12, 15, 18, 1000].map { |offset| filtered.public_send(correct, offset) }

      assert_equal [0, 3, 6, 9, 9], corrected
    end
    assert_equal "#<Lindera::FilteredText text='株式会社の本'>", filtered.inspect
    # A change of the string returned is not one of the filtered text.
    filtered.text << '屋'

    assert_equal '株式会社の本', filtered.text
  end

  def test_deleted_text_is_before_a_start_and_after_an_end
    without_tags = Lindera::CharacterFilter.new('regex', { 'pattern' => '</?b>', 'replacement' => '' })
    filtered = without_tags.apply('<b>東京</b>都')
    # The start and the end of the text, and the end of 東京, the start of 都.
    offsets = [0, 6, 9]

    assert_equal '東京都', filtered.text
    assert_equal([3, 13, 16], offsets.map { |offset| filtered.correct_start_offset(offset) })
    assert_equal([0, 9, 16], offsets.map { |offset| filtered.correct_end_offset(offset) })
  end

  def test_what_is_not_an_offset_or_a_text_is_refused
    normalize = Lindera::CharacterFilter.new('unicode_normalize', { 'kind' => 'nfkc' })
    filtered = normalize.apply('㍿')
    %i[correct_start_offset correct_end_offset].each do |correct|
      [-1, 2**64].each do |offset|
        error = assert_raises(RangeError) { filtered.public_send(correct, offset) }

        assert_match(/\Aoffset must be an integer between 0 and \d+, got #{offset}\z/, error.message)
      end
      assert_raises(TypeError) { filtered.public_send(correct, '0') }
    end
    [nil, 1, :a].each { |text| assert_raises(TypeError) { normalize.apply(text) } }
  end

  def test_a_program_makes_a_token
    token = Lindera::Token.new('東京', 3, 9, 1)

    assert_equal({ surface: '東京', byte_start: 3, byte_end: 9, position: 1, position_length: 1, word_id: 0,
                   is_unknown: false, details: [], dependency: nil }, token.to_h)
    assert_nil token.get_detail(0)

    dependency = Lindera::TokenDependency.new(0, 1, nil, 'head_function', 0.5)
    token = Lindera::Token.new('東京', 3, 9, 1, position_length: 2, word_id: 5, is_unknown: true,
                                              details: %w[名詞 固有名詞], dependency: dependency)

    assert_equal 2, token.position_length
    assert_predicate token, :unknown?
    assert_equal({ surface: '東京', byte_start: 3, byte_end: 9, position: 1, position_length: 2, word_id: 5,
                   is_unknown: true, details: %w[名詞 固有名詞], dependency: dependency.to_h }, token.to_h)
    assert_equal [], Lindera::Token.new('東京', 3, 9, 1, details: nil, dependency: nil).details
  end

  def test_a_program_makes_a_dependency
    dependency = Lindera::TokenDependency.new(3, 1, 2, 'function', 0.5)

    assert_equal({ sentence: 3, bunsetsu: 1, head: 2, role: 'function', score: 0.5 }, dependency.to_h)
    assert_nil Lindera::TokenDependency.new(0, 0, nil, 'head').head
    assert_in_delta 0.0, Lindera::TokenDependency.new(0, 0, 1, 'head').score, 0.0
    error = assert_raises(RuntimeError) { Lindera::TokenDependency.new(0, 0, 1, 'tail') }

    assert_includes error.message, 'got "tail"'
  end

  def test_a_wrong_value_of_a_token_is_named
    token = Lindera::Token.method(:new)
    dependency = Lindera::TokenDependency.method(:new)
    [
      ['byte_start', -> { token.call('A', -1, 1, 0) }],
      ['byte_end', -> { token.call('A', 0, 2**64, 0) }],
      ['position', -> { token.call('A', 0, 1, -1) }],
      ['position_length', -> { token.call('A', 0, 1, 0, position_length: -1) }],
      ['word_id', -> { token.call('A', 0, 1, 0, word_id: 2**32) }],
      ['sentence', -> { dependency.call(-1, 0, 1, 'head') }],
      ['bunsetsu', -> { dependency.call(0, 2**32, 1, 'head') }],
      ['head', -> { dependency.call(0, 0, -1, 'head') }]
    ].each do |name, make|
      error = assert_raises(RangeError, name, &make)

      assert_match(/\A#{name} must be an integer between 0 and \d+, got /, error.message)
    end
  end

  def test_a_value_of_another_type_makes_no_token
    token = Lindera::Token.method(:new)
    [
      -> { token.call(1, 0, 1, 0) }, -> { token.call('A', '0', 1, 0) },
      -> { token.call('A', 0, 1, 0, position_length: nil) }, -> { token.call('A', 0, 1, 0, details: '名詞') },
      -> { token.call('A', 0, 1, 0, details: [1]) }, -> { token.call('A', 0, 1, 0, dependency: {}) }
    ].each { |make| assert_raises(TypeError, &make) }
    [
      -> { token.call('A', 0, 1) }, -> { token.call('A', 0, 1, 0, 2) }, -> { token.call('A', 0, 1, 0, feature: 1) }
    ].each { |make| assert_raises(ArgumentError, &make) }
  end

  def test_tokens_made_from_hashes_are_filtered_as_those_of_the_tokenizer
    model = File.join(ROOT, 'resources/dependency/test_model_ipadic.bin')
    dependency = Lindera::TokenFilter.new('japanese_dependency', { 'model' => model })
    pairs = Lindera::TokenFilter.new('japanese_dependency_pair', { 'form' => 'word_particle' })
    tokens = dependency.apply(Lindera::Tokenizer.new(DICTIONARY).tokenize(TEXT), DICTIONARY)
    made = hashes(tokens).map { |hash| token_of(hash) }

    assert_equal hashes(tokens), hashes(made)
    assert_equal hashes(pairs.apply(tokens, DICTIONARY)), hashes(pairs.apply(made, DICTIONARY))
  end

  def test_tokens_that_cannot_be_are_refused
    lowercase = Lindera::TokenFilter.new('lowercase')
    good = Lindera::Token.new('A', 0, 1, 0)
    error = assert_raises(RuntimeError) { lowercase.apply([good, Lindera::Token.new('B', 2, 1, 1)], DICTIONARY) }

    assert_match(/token 1 .*"B".* ends at 1, before/, error.message)
    error = assert_raises(RuntimeError) do
      lowercase.apply([Lindera::Token.new('A', 0, 1, 0, position_length: 0)], DICTIONARY)
    end

    assert_match(/token 0 .* position length 0/, error.message)
    # The filter stays usable.
    assert_equal ['a'], surfaces(lowercase.apply([good], DICTIONARY))
    assert_equal [], lowercase.apply([], DICTIONARY)
  end

  def test_what_is_not_a_token_or_a_dictionary_is_a_type_error
    lowercase = Lindera::TokenFilter.new('lowercase')
    good = Lindera::Token.new('A', 0, 1, 0)
    error = assert_raises(TypeError) { lowercase.apply([good, good.to_h], DICTIONARY) }

    assert_equal 'tokens[1] must be a Lindera::Token, got Hash', error.message
    ['A', good, nil].each { |tokens| assert_raises(TypeError) { lowercase.apply(tokens, DICTIONARY) } }
    assert_raises(TypeError) { lowercase.apply([], 'embedded://ipadic') }
  end

  # The tokens are borrowed from the array while the filter runs.
  def test_a_filter_is_applied_under_gc_stress
    base_form = Lindera::TokenFilter.new('japanese_base_form')
    tokens = Lindera::Tokenizer.new(DICTIONARY).tokenize(TEXT)
    # An object that is not an array gives one that nothing else holds.
    maker = Object.new
    maker.define_singleton_method(:to_ary) { tokens.map { |token| Lindera::Token.new(*token.to_h.values.first(4)) } }
    GC.stress = true
    begin
      filtered = surfaces(base_form.apply(tokens, DICTIONARY))
      made = surfaces(Lindera::TokenFilter.new('lowercase').apply(maker, DICTIONARY))
    ensure
      GC.stress = false
    end

    assert_equal %w[彼 は 本 を 読む だ 。], filtered
    assert_equal surfaces(tokens), made
  end

  private

  # A token of the values of a hash of `Token#to_h`.
  def token_of(hash)
    position = hash.slice(:surface, :byte_start, :byte_end, :position).values
    dependency = hash[:dependency] && Lindera::TokenDependency.new(*hash[:dependency].values)
    Lindera::Token.new(*position, **hash.slice(:position_length, :word_id, :is_unknown, :details),
                       dependency: dependency)
  end
end

# The filters and the loaded dictionaries in a builder, whose methods can be
# chained.
class TestBuilderObjects < Minitest::Test
  include FilterCases

  def setup
    @lowercase = Lindera::TokenFilter.new('lowercase')
    @mapping = Lindera::CharacterFilter.new('mapping', { 'mapping' => { 'a' => 'b' } })
  end

  def test_every_method_returns_the_builder
    builder = Lindera::TokenizerBuilder.new
    [
      [:set_mode, Lindera::Mode.normal], [:set_dictionary, 'embedded://ipadic'], [:set_dictionary, DICTIONARY],
      [:set_user_dictionary, File.join(ROOT, 'resources/user_dict/ipadic_simple_userdic.csv')],
      [:set_keep_whitespace, true], [:set_skip_whitespace, nil], [:set_break_characters, nil],
      [:set_space_penalty, nil], [:append_character_filter, 'unicode_normalize', { 'kind' => 'nfkc' }],
      [:append_character_filter, @mapping], [:append_token_filter, 'lowercase'], [:append_token_filter, @lowercase]
    ].each { |name, *args| assert_same builder, builder.public_send(name, *args), name }
  end

  def test_the_builder_takes_a_name_or_an_object_and_nothing_else
    builder = Lindera::TokenizerBuilder.new
    [
      [:append_character_filter, [@lowercase], 'a Lindera::CharacterFilter, got Lindera::TokenFilter'],
      [:append_character_filter, [1], 'a Lindera::CharacterFilter, got Integer'],
      [:append_token_filter, [@mapping], 'a Lindera::TokenFilter, got Lindera::CharacterFilter'],
      [:append_token_filter, [nil], 'a Lindera::TokenFilter, got NilClass'],
      [:set_dictionary, [1], 'a Lindera::Dictionary, got Integer'],
      [:set_user_dictionary, [DICTIONARY], 'a Lindera::UserDictionary, got Lindera::Dictionary']
    ].each do |name, args, message|
      error = assert_raises(TypeError) { builder.public_send(name, *args) }

      assert_equal "expected a String or #{message}", error.message
    end
    [[:append_character_filter, @mapping], [:append_token_filter, @lowercase]].each do |name, filter|
      error = assert_raises(ArgumentError) { builder.public_send(name, filter, {}) }

      assert_equal 'args cannot be given with a filter object, which has its own', error.message
      assert_raises(ArgumentError) { builder.public_send(name) }
    end
    # None of them was appended.
    tokenizer = builder.set_dictionary(DICTIONARY).append_character_filter(@mapping, nil)
                       .append_token_filter('uppercase', nil).build

    assert_equal ['B'], surfaces(tokenizer.tokenize('a'))
  end

  # An object that converts itself to a String is a name, as for the other
  # arguments that are strings.
  def test_a_name_can_convert_itself
    name = Object.new
    def name.to_str = 'uppercase'
    tokenizer = Lindera::TokenizerBuilder.new.set_dictionary(DICTIONARY).append_token_filter(name).build

    assert_equal ['A'], surfaces(tokenizer.tokenize('a'))
  end

  def test_the_last_dictionary_set_is_used
    [[DICTIONARY, '/no/such/dictionary'], ['/no/such/dictionary', DICTIONARY]].each do |first, last|
      builder = Lindera::TokenizerBuilder.new.set_dictionary(first).set_dictionary(last)
      if last == DICTIONARY
        assert_equal %w[彼 は], surfaces(builder.build.tokenize('彼は'))
      else
        assert_raises(RuntimeError) { builder.build }
      end
    end
  end

  def test_objects_and_names_run_in_the_order_they_were_appended
    mapping = ->(old, new) { ['mapping', { 'mapping' => { old => new } }] }
    tokenizer = Lindera::TokenizerBuilder.new.set_dictionary(DICTIONARY)
                                         .append_character_filter(*mapping.call('a', 'b'))
                                         .append_character_filter(Lindera::CharacterFilter.new(*mapping.call('b', 'c')))
                                         .append_character_filter(*mapping.call('c', 'd'))
                                         .append_token_filter(Lindera::TokenFilter.new(*mapping.call('d', 'e')))
                                         .append_token_filter(*mapping.call('e', 'f'))
                                         .append_token_filter(Lindera::TokenFilter.new(*mapping.call('f', 'g')))
                                         .build

    assert_equal ['g'], surfaces(tokenizer.tokenize('a'))
  end

  def test_one_filter_serves_builders_and_threads
    normalize = Lindera::CharacterFilter.new('unicode_normalize', { 'kind' => 'nfkc' })
    base_form = Lindera::TokenFilter.new('japanese_base_form')
    text = '㍿の本を読んだ。'
    results = Array.new(2) do
      hashes(Lindera::TokenizerBuilder.new.set_dictionary(DICTIONARY).append_character_filter(normalize)
                                      .append_token_filter(base_form).build.tokenize(text))
    end

    assert_equal results[0], results[1]
    assert_includes results[0].map { |token| token[:surface] }, '読む'

    tokens = Lindera::Tokenizer.new(DICTIONARY).tokenize(normalize.apply(text).text)
    expected = hashes(base_form.apply(tokens, DICTIONARY))
    threads = Array.new(8) { Thread.new { Array.new(25) { hashes(base_form.apply(tokens, DICTIONARY)) } } }

    threads.each { |thread| assert_equal [expected] * 25, thread.value }
  end

  def test_a_filter_is_appended_after_those_of_a_file
    Dir.mktmpdir do |dir|
      path = File.join(dir, 'lindera.yml')
      File.write(path, <<~YAML)
        segmenter:
          mode: "normal"
          dictionary: "embedded://ipadic"
        token_filters:
          - kind: "uppercase"
      YAML
      mapping = Lindera::TokenFilter.new('mapping', { 'mapping' => { 'A' => 'X' } })
      tokenizer = Lindera::TokenizerBuilder.from_file(path).append_token_filter(mapping).build

      assert_equal ['X'], surfaces(tokenizer.tokenize('a'))
    end
  end
end
