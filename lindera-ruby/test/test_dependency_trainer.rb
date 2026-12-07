# frozen_string_literal: true

require 'tmpdir'
require_relative 'test_helper'

# The training of a dependency model (#1544): Lindera.train_chunker and
# Lindera.train_parser, on the training data of the tests of the bindings.
class TestDependencyTrainer < Minitest::Test
  TRAINING = File.expand_path('../../resources/dependency/training/train.lattice', __dir__)
  TEXT = '彼は本を読んだ。'
  MISSING = '/nonexistent/issue1544'

  def setup
    skip 'train feature not available' unless Lindera.respond_to?(:train_chunker)
  end

  # Trains a chunker and then a parser into one model file in `dir`, and
  # returns its path.
  def train(dir, **parser_settings)
    chunker = File.join(dir, 'chunker.bin')
    model = File.join(dir, 'model.bin')
    Lindera.train_chunker(TRAINING, chunker, threads: 1)
    Lindera.train_parser(TRAINING, model, chunker: chunker, **parser_settings)
    model
  end

  def test_the_token_filter_reads_a_trained_model
    Dir.mktmpdir('lindera-dependency-') do |dir|
      builder = Lindera::TokenizerBuilder.new
      builder.set_dictionary('embedded://ipadic')
      builder.append_token_filter('japanese_dependency', { 'model' => train(dir) })
      tokens = builder.build.tokenize(TEXT)

      refute_empty tokens
      tokens.each { |token| refute_nil token.dependency, token.surface }
    end
  end

  def test_the_same_settings_give_the_same_model_and_another_setting_another
    settings = { algorithm: 'pa', cost: 0.002, iterations: 3, seed: 7 }
    models = [settings, settings, { quantization: 'f32', min_count: 2 }].map do |each|
      Dir.mktmpdir('lindera-dependency-') { |dir| File.binread(train(dir, **each)) }
    end

    assert_equal models[0], models[1]
    refute_equal models[0], models[2]
  end

  # A name that is not accepted is an ArgumentError, a number outside its
  # range a RangeError, before any file is read.
  def test_a_setting_is_checked_before_any_file
    [
      [ArgumentError, -> { Lindera.train_chunker(MISSING, MISSING, dictionary: 'jumandic') },
       'there is no schema for the dictionary jumandic; there are schemas for ipadic, unidic, unidic-cwj, unidic-csj'],
      [ArgumentError, -> { Lindera.train_chunker(MISSING, MISSING, regularization: 'elasticnet') },
       "regularization must be 'l1' or 'l2', got 'elasticnet'"],
      [RangeError, -> { Lindera.train_chunker(MISSING, MISSING, lambda: -1.0) },
       'lambda must be a finite number >= 0, got -1'],
      [RangeError, -> { Lindera.train_chunker(MISSING, MISSING, max_iterations: 0) },
       'max_iterations must be an integer between 1 and 18446744073709551615, got 0'],
      [ArgumentError, -> { Lindera.train_parser(MISSING, MISSING, algorithm: 'sgd') },
       "algorithm must be 'dcd' or 'pa', got 'sgd'"],
      [RangeError, -> { Lindera.train_parser(MISSING, MISSING, bits: 31) },
       'bits must be an integer from 1 to 30, got 31'],
      [RangeError, -> { Lindera.train_parser(MISSING, MISSING, seed: -1) },
       'seed must be an integer between 0 and 18446744073709551615, got -1']
    ].each do |error, call, message|
      raised = assert_raises(error) { call.call }

      assert_equal message, raised.message
    end
  end

  # A keyword the function does not take, in either half of those of
  # train_parser, is an ArgumentError, not ignored.
  def test_an_unknown_keyword_is_an_argument_error
    assert_raises(ArgumentError) { Lindera.train_chunker(MISSING, MISSING, max_iter: 1) }
    assert_raises(ArgumentError) { Lindera.train_parser(MISSING, MISSING, max_iterations: 1) }
    assert_raises(ArgumentError) { Lindera.train_parser(MISSING, MISSING, seed: 1, unknown: 1) }
    assert_raises(TypeError) { Lindera.train_parser(MISSING, MISSING, quantization: :i8) }
  end

  def test_a_failure_once_the_files_are_read_is_a_runtime_error
    Dir.mktmpdir('lindera-dependency-') do |dir|
      missing = File.join(dir, 'missing.lattice')
      raised = assert_raises(RuntimeError) { Lindera.train_chunker(missing, File.join(dir, 'model.bin')) }

      assert_instance_of RuntimeError, raised
      assert raised.message.start_with?("cannot open #{missing}: "), raised.message
    end
  end

  def test_the_model_file_of_a_parser_is_not_a_chunker
    Dir.mktmpdir('lindera-dependency-') do |dir|
      parser_only = File.join(dir, 'parser.bin')
      Lindera.train_parser(TRAINING, parser_only)
      raised = assert_raises(ArgumentError) do
        Lindera.train_parser(TRAINING, File.join(dir, 'model.bin'), chunker: parser_only)
      end

      assert_equal "#{parser_only}: the model has no chunker", raised.message
    end
  end
end
