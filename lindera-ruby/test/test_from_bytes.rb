# frozen_string_literal: true

require 'json'
require 'pathname'
require 'stringio'
require 'tmpdir'

require_relative 'test_helper'

# What the tests of a dictionary and of a user dictionary share.
module FromBytes
  def tokens(dictionary, text, user_dictionary = nil)
    Lindera::Tokenizer.new(dictionary, Lindera::Mode.normal, user_dictionary).tokenize(text).map(&:to_h)
  end

  # The message of the error of the block, with its class.
  def failure
    yield
    'nothing was raised'
  rescue StandardError => e
    "#{e.class}: #{e.message}"
  end
end

class TestDictionaryFromBytes < Minitest::Test
  include FromBytes

  # The source of a dictionary with one entry, 東京.
  FIXTURE = File.expand_path('../../resources/connection_id_mapping', __dir__)

  # The files a dictionary is loaded from.
  DICTIONARY_FILES = %w[
    metadata.json char_def.bin matrix.mtx dict.trie dict.valsidx dict.vals dict.wordsidx dict.words unk.bin
  ].freeze

  # The entry of the dictionary, and a word that is not in it.
  TEXT = '東京都'

  # An object that Ruby takes as a String.
  Content = Struct.new(:to_str)

  # Builds the dictionary once, and returns the contents of its files with the
  # tokens and the metadata of the dictionary loaded from its directory.
  def self.small
    @small ||= Dir.mktmpdir('lindera-from-bytes-') do |dir|
      metadata = Lindera::Metadata.from_json_file(File.join(FIXTURE, 'metadata.json'))
      Lindera.build_dictionary(File.join(FIXTURE, 'source'), dir, metadata)
      dictionary = Lindera.load_dictionary(dir)
      {
        files: Dir.children(dir).to_h { |name| [name, File.binread(File.join(dir, name)).freeze] }.freeze,
        tokens: Lindera::Tokenizer.new(dictionary).tokenize(TEXT).map(&:to_h),
        metadata: dictionary.metadata.to_h
      }
    end
  end

  def files
    self.class.small[:files].dup
  end

  def assert_loads(files, message = nil)
    dictionary = Lindera.load_dictionary_from_bytes(files)
    assert_equal self.class.small[:tokens], tokens(dictionary, TEXT), message
    dictionary
  end

  def test_a_dictionary_is_loaded_from_the_contents_of_its_files
    assert_equal(%w[東京 都], self.class.small[:tokens].map { |token| token[:surface] })
    assert_empty DICTIONARY_FILES - files.keys

    dictionary = assert_loads(files)
    assert_equal 'connection_id_mapping', dictionary.metadata_name
    assert_equal 'UTF-8', dictionary.metadata_encoding
    assert_equal self.class.small[:metadata], dictionary.metadata.to_h

    assert_loads(DICTIONARY_FILES.reverse.to_h { |name| [name, files[name]] }, 'only its files, in reverse')
  end

  def test_other_files_can_be_among_them
    others = { 'NOTICE.txt' => 'a notice', 'empty' => '', '' => 'no name', '辞書.txt' => "\xFF",
               "caf\xE9.txt" => 'a name that is not UTF-8', '辞書'.encode('Windows-31J') => '' }
    assert_loads(others.merge(files))
  end

  def test_a_content_is_read_as_bytes_whatever_its_encoding_says
    %w[UTF-8 US-ASCII Windows-31J UTF-16LE].each do |encoding|
      assert_loads(files.transform_values { |content| content.dup.force_encoding(encoding) }, encoding)
    end
    assert_loads(files.transform_keys(&:b), 'the names as binary')
  end

  def test_a_content_can_be_an_object_with_to_str
    assert_loads(files.transform_values { |content| Content.new(content) })
  end

  def test_the_program_can_change_the_contents_after_the_call
    contents = files.transform_values(&:dup)
    dictionary = Lindera.load_dictionary_from_bytes(contents)
    contents.each_value { |content| content.replace("\0" * content.bytesize) }
    contents.clear
    assert_equal self.class.small[:tokens], tokens(dictionary, TEXT)
  end

  def test_a_file_that_is_missing_is_named
    DICTIONARY_FILES.each do |name|
      error = assert_raises(RuntimeError, name) { Lindera.load_dictionary_from_bytes(files.except(name)) }
      assert_match(/\AFailed to load dictionary from bytes: .*have no #{Regexp.escape(name)}\)/, error.message)
    end
    error = assert_raises(RuntimeError) { Lindera.load_dictionary_from_bytes({}) }
    assert_includes error.message, 'have no metadata.json'
  end

  def test_a_dictionary_of_another_format_version_is_refused
    metadata = JSON.parse(files['metadata.json'])
    metadata['format_version'] = 9999
    error = assert_raises(RuntimeError) do
      Lindera.load_dictionary_from_bytes(files.merge('metadata.json' => JSON.generate(metadata)))
    end
    assert_includes error.message, 'has format version 9999, but this build'
  end

  def test_a_content_that_is_cut_is_refused
    %w[metadata.json matrix.mtx unk.bin].each do |name|
      error = assert_raises(RuntimeError, name) do
        Lindera.load_dictionary_from_bytes(files.merge(name => files[name][0, 5]))
      end
      assert_match(/\AFailed to load dictionary from bytes: /, error.message)
    end
  end

  def test_a_content_of_another_type_is_refused
    contents = [nil, 5, :a, [1, 2], Pathname('dict.vals'), StringIO.new('a')]
    expected = contents.map { |content| "TypeError: files[\"dict.vals\"] must be a String, got #{content.class}" }
    got = contents.map do |content|
      failure { Lindera.load_dictionary_from_bytes(files.merge('dict.vals' => content)) }
    end
    assert_equal expected, got

    # A file that is not read is checked too.
    assert_equal('TypeError: files["NOTICE.txt"] must be a String, got NilClass',
                 failure { Lindera.load_dictionary_from_bytes(files.merge('NOTICE.txt' => nil)) })
  end

  def test_the_error_of_to_str_is_raised
    content = Object.new
    def content.to_str = raise(IOError, 'not read')
    assert_equal('IOError: not read',
                 failure { Lindera.load_dictionary_from_bytes(files.merge('dict.vals' => content)) })
  end

  def test_a_name_that_is_not_a_string_is_refused
    # What `{ "dict.trie": content }` makes.
    assert_equal('TypeError: the name of a file must be a String, got Symbol',
                 failure { Lindera.load_dictionary_from_bytes(files.transform_keys(&:to_sym)) })
    assert_equal('TypeError: the name of a file must be a String, got Pathname',
                 failure { Lindera.load_dictionary_from_bytes(files.transform_keys { |name| Pathname(name) }) })
  end

  def test_files_that_are_not_a_hash_are_refused
    [nil, 'metadata.json', 5, files.to_a].each do |argument|
      assert_raises(TypeError, argument.class) { Lindera.load_dictionary_from_bytes(argument) }
    end
  end
end

class TestUserDictionaryFromBytes < Minitest::Test
  include FromBytes

  TEXT = '東京スカイツリーへ行く'
  SIMPLE_CSV = "東京スカイツリー,カスタム名詞,トウキョウスカイツリー\n"

  # The context ID of line 2 is outside IPADIC's 1316 x 1316 connection matrix.
  OUT_OF_RANGE_CSV =
    "東京タワー,1288,1288,-1000,名詞,固有名詞,一般,*,*,*,東京タワー,トウキョウタワー,トウキョウタワー\n" \
    "東京スカイツリー,60000,1288,-1000,名詞,固有名詞,一般,*,*,*,東京スカイツリー,トウキョウスカイツリー,トウキョウスカイツリー\n"

  def setup
    @dictionary = Lindera.load_dictionary('embedded://ipadic')
  end

  # Writes the CSV and the `.bin` built from it to a new temporary directory,
  # and yields their paths; the directory is removed afterwards.
  def with_user_dictionary_files
    Dir.mktmpdir('lindera-userdic-') do |dir|
      csv = File.join(dir, 'userdic.csv')
      bin = File.join(dir, 'userdic.bin')
      File.write(csv, SIMPLE_CSV, encoding: 'UTF-8')
      Lindera.build_user_dictionary_for(csv, bin, @dictionary)
      yield csv, bin
    end
  end

  def test_a_user_dictionary_is_loaded_from_the_content_of_its_file
    metadata = @dictionary.metadata
    with_user_dictionary_files do |csv, bin|
      expected = tokens(@dictionary, TEXT, Lindera.load_user_dictionary_for(csv, @dictionary))
      assert_equal %w[東京スカイツリー カスタム名詞], [expected[0][:surface], expected[0][:details][0]]
      refute_equal expected, tokens(@dictionary, TEXT)
      with_metadata = tokens(@dictionary, TEXT, Lindera.load_user_dictionary(csv, metadata))

      csv = File.binread(csv)
      bin = File.binread(bin)
      for_dictionary = Lindera.load_user_dictionary_from_bytes_for(csv, @dictionary)
      assert_equal expected, tokens(@dictionary, TEXT, for_dictionary)
      assert_equal with_metadata, tokens(@dictionary, TEXT, Lindera.load_user_dictionary_from_bytes(csv, metadata))
      assert_equal expected, tokens(@dictionary, TEXT, Lindera.load_user_dictionary_bin_from_bytes(bin))
    end
  end

  def test_a_user_dictionary_is_built_with_the_metadata_it_is_given
    # At the highest cost, the word is not taken.
    metadata = Lindera::Metadata.new(nil, nil, 32_767, nil, nil, nil, nil, nil)
    user_dictionary = Lindera.load_user_dictionary_from_bytes(SIMPLE_CSV, metadata)
    refute_includes(tokens(@dictionary, TEXT, user_dictionary).map { |token| token[:surface] }, '東京スカイツリー')
  end

  def test_a_csv_is_read_as_bytes_whatever_its_encoding_says
    %w[UTF-8 ASCII-8BIT Windows-31J].each do |encoding|
      csv = SIMPLE_CSV.dup.force_encoding(encoding)
      [Lindera.load_user_dictionary_from_bytes_for(csv, @dictionary),
       Lindera.load_user_dictionary_from_bytes(csv, @dictionary.metadata)].each do |user_dictionary|
        assert_equal '東京スカイツリー', tokens(@dictionary, TEXT, user_dictionary)[0][:surface], encoding
      end
    end
  end

  def test_the_context_ids_of_a_user_dictionary_are_checked
    error = assert_raises(RuntimeError) do
      Lindera.load_user_dictionary_from_bytes_for(OUT_OF_RANGE_CSV, @dictionary)
    end
    assert_match(/\AFailed to load user dictionary from bytes: /, error.message)
    assert_includes error.message, "line 2 (surface: '東京スカイツリー')"
    assert_includes error.message, 'left context id 60000 is out of range'

    # Without the dictionary, when the two are combined.
    user_dictionary = Lindera.load_user_dictionary_from_bytes(OUT_OF_RANGE_CSV, @dictionary.metadata)
    error = assert_raises(RuntimeError) { tokens(@dictionary, TEXT, user_dictionary) }
    assert_includes error.message, 'left context id 60000 is out of range'
  end

  def test_a_user_dictionary_that_cannot_be_read_is_refused
    message = /\ARuntimeError: Failed to load user dictionary from bytes: /
    assert_match(message, failure { Lindera.load_user_dictionary_from_bytes_for("one field\n", @dictionary) })
    assert_match(message, failure { Lindera.load_user_dictionary_from_bytes("one field\n", @dictionary.metadata) })
    assert_match(message, failure { Lindera.load_user_dictionary_bin_from_bytes(SIMPLE_CSV) })
  end

  def test_a_content_of_another_type_is_refused
    message = 'TypeError: csv must be a String, got Pathname'
    path = Pathname('userdic.csv')
    assert_equal(message, failure { Lindera.load_user_dictionary_from_bytes_for(path, @dictionary) })
    assert_equal(message, failure { Lindera.load_user_dictionary_from_bytes(path, @dictionary.metadata) })
    assert_equal('TypeError: bin must be a String, got NilClass',
                 failure { Lindera.load_user_dictionary_bin_from_bytes(nil) })
  end
end
