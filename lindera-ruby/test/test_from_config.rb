# frozen_string_literal: true

require 'open3'
require 'rbconfig'

require_relative 'test_helper'

# `TokenizerBuilder.from_config` (#1721). That a configuration with filters
# gives the tokens of the shared cases is in `test_filter_objects.rb`.
class TestFromConfig < Minitest::Test
  VARIABLES = %w[LINDERA_CONFIG_FILE LINDERA_CONFIG_PATH].freeze
  WITH_A_FILTER = File.expand_path('../../lindera-analysis/tests/fixtures/uppercase-config.yaml', __dir__)

  # The variables of the shell that runs the tests do not reach them.
  def setup
    @variables = VARIABLES.to_h { |name| [name, ENV.delete(name)] }
  end

  def teardown
    @variables.each { |name, value| ENV[name] = value }
  end

  VARIABLES.each do |variable|
    define_method("test_it_does_not_read_the_file_of_#{variable}") do
      assert_equal ['a'], surfaces(Lindera::TokenizerBuilder.new)
      ENV[variable] = WITH_A_FILTER

      assert_equal ['A'], surfaces(Lindera::TokenizerBuilder.new)
      assert_equal ['a'], surfaces(Lindera::TokenizerBuilder.from_config({}))
    end
  end

  def test_a_missing_file_in_the_environment_does_not_matter
    ENV['LINDERA_CONFIG_FILE'] = '/no/such/lindera.yml'

    assert_raises(RuntimeError) { Lindera::TokenizerBuilder.new }
    assert_equal ['a'], surfaces(Lindera::TokenizerBuilder.from_config({}))
  end

  def test_a_configuration_can_be_changed_afterwards
    config = {
      'segmenter' => { 'dictionary' => '/no/such/dictionary' },
      'token_filters' => [{ 'kind' => 'uppercase' }]
    }
    builder = Lindera::TokenizerBuilder.from_config(config)
    # The builder has settings of its own.
    config['token_filters'].clear
    # A filter appended to it runs after those of the configuration.
    builder.append_token_filter('mapping', { 'mapping' => { 'A' => 'X' } })

    assert_equal ['X'], surfaces(builder)
  end

  def test_a_configuration_that_is_no_hash_is_refused
    [nil, [], 'lindera.yml', 1].each do |config|
      assert_raises(TypeError, config.inspect) { Lindera::TokenizerBuilder.from_config(config) }
    end
  end

  # A Symbol is refused, as in the arguments of a filter.
  def test_a_symbol_is_refused
    [{ segmenter: {} }, { 'segmenter' => { 'mode' => :normal } }].each do |config|
      assert_raises(TypeError, config.inspect) { Lindera::TokenizerBuilder.from_config(config) }
    end
  end

  def test_a_segmenter_that_is_no_hash_is_refused
    { [] => 'a list', 'normal' => 'a string', 1 => 'a number' }.each do |segmenter, found|
      error = assert_raises(RuntimeError) { Lindera::TokenizerBuilder.from_config({ 'segmenter' => segmenter }) }

      assert_equal "`segmenter` of the tokenizer configuration must be a mapping, got #{found}", error.message
    end
  end

  def test_an_invalid_setting_is_reported_by_build
    builder = Lindera::TokenizerBuilder.from_config({ 'token_filters' => [{ 'kind' => 'no_such' }] })
    builder.set_dictionary('embedded://ipadic')

    assert_raises(RuntimeError) { builder.build }
  end

  # In a process of its own: a warning is written once per process (#1728).
  def test_a_mistake_is_on_the_standard_error_once
    script = <<~RUBY
      require 'lindera'
      2.times do
        Lindera::TokenizerBuilder.from_config({ 'token_filter' => [] })
        Lindera::TokenFilter.new('length', { 'minimum' => 2 })
      end
    RUBY
    lib = File.expand_path('../lib', __dir__)
    _out, err, status = Open3.capture3(RbConfig.ruby, '-I', lib, '-e', script)

    assert_predicate status, :success?, err
    assert_equal [
      'Warning: unknown key `token_filter` in the tokenizer configuration, which takes `segmenter`, ' \
      '`character_filters` and `token_filters`; it is ignored, and will be an error in v8.0.0',
      'Warning: unknown argument `minimum` of the token filter `length`, which takes `min` and `max`; ' \
      'it is ignored, and will be an error in v8.0.0'
    ], err.lines(chomp: true)
  end

  private

  # The surfaces of a text that the filter of the file changes.
  def surfaces(builder)
    builder.set_dictionary('embedded://ipadic').build.tokenize('a').map(&:surface)
  end
end
