# frozen_string_literal: true

require 'lindera'

text = '㍿リンデラの本を読んだ。'
puts "text: #{text}"

dictionary = Lindera.load_dictionary('embedded://ipadic')

# A filter is an object, which can be used for any number of texts
normalize = Lindera::CharacterFilter.new('unicode_normalize', { 'kind' => 'nfkc' })
base_form = Lindera::TokenFilter.new('japanese_base_form')
stop_tags = Lindera::TokenFilter.new(
  'japanese_stop_tags',
  { 'tags' => ['助詞,連体化', '助詞,格助詞,一般', '助動詞', '記号,句点'] }
)

# Use the filters one by one, around a tokenizer without filters
filtered = normalize.apply(text)
puts "filtered text: #{filtered.text}"

tokens = Lindera::Tokenizer.new(dictionary).tokenize(filtered.text)
tokens = base_form.apply(tokens, dictionary)
tokens = stop_tags.apply(tokens, dictionary)

# The offsets of these tokens are those of the filtered text
puts "\none by one:"
tokens.each do |token|
  first = filtered.correct_start_offset(token.byte_start)
  last = filtered.correct_end_offset(token.byte_end)
  puts "#{token.surface}\t#{first}-#{last}\t#{text.byteslice(first...last)}"
end

# Put the same filters together in a tokenizer, which corrects the offsets
tokenizer = Lindera::TokenizerBuilder.new
                                     .set_dictionary(dictionary)
                                     .append_character_filter(normalize)
                                     .append_token_filter(base_form)
                                     .append_token_filter(stop_tags)
                                     .build
puts "\nin a tokenizer:"
tokenizer.tokenize(text).each do |token|
  first = token.byte_start
  last = token.byte_end
  puts "#{token.surface}\t#{first}-#{last}\t#{text.byteslice(first...last)}"
end
