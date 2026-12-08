package lindera

// #include "lindera.h"
import "C"

import (
	"math"
	"runtime"
	"strconv"
)

// Algorithm is the algorithm of the training of a parser, by the name the
// library takes: [AlgorithmDCD] or [AlgorithmPA].
type Algorithm string

// The algorithms of the training of a parser.
const (
	// AlgorithmDCD is dual coordinate descent on a support vector machine,
	// as CaboCha trains: the default.
	AlgorithmDCD Algorithm = "dcd"
	// AlgorithmPA is passive-aggressive training, as J.DepP trains.
	AlgorithmPA Algorithm = "pa"
)

// Pairs is the table of the weights of the pairs of features of a parser,
// by the name the library takes: [PairsHashed] or [PairsExact].
type Pairs string

// The tables of the pairs of features.
const (
	// PairsHashed is a table of a fixed size the pairs share
	// ([WithBits]): the default.
	PairsHashed Pairs = "hashed"
	// PairsExact is a weight for every pair ([WithMinSupport],
	// [WithPairThreshold]).
	PairsExact Pairs = "exact"
)

// Quantization is how the weights of a parser are written in its model
// file, by the name the library takes: [QuantizationI8], [QuantizationI16]
// or [QuantizationF32].
type Quantization string

// The quantizations of the weights of a parser.
const (
	// QuantizationI8 writes each weight in 1 byte, as a whole number times
	// a scale: the default.
	QuantizationI8 Quantization = "i8"
	// QuantizationI16 writes each weight in 2 bytes, as a whole number
	// times a scale.
	QuantizationI16 Quantization = "i16"
	// QuantizationF32 writes each weight as it is, in 4 bytes.
	QuantizationF32 Quantization = "f32"
)

// ChunkerOption is an option of [TrainChunker]: [WithDependencyDictionary],
// [WithTemplate], [WithColumns], [WithRegularization], [WithLambda],
// [WithMaxIter], [WithEta], [WithMaxThreads] or [WithSentencesOnly]. An
// option that is not given leaves the default of `lindera dependency
// train-chunker`.
type ChunkerOption interface {
	applyChunker(*chunkerOptions)
}

// ParserOption is an option of [TrainParser]: [WithDependencyDictionary],
// [WithChunker], [WithFeatures], [WithAlgorithm], [WithCost],
// [WithIterations], [WithAveraged], [WithPairs], [WithMinSupport],
// [WithBits], [WithMinCount], [WithPairThreshold], [WithQuantization] or
// [WithSeed]. An option that is not given leaves the default of `lindera
// dependency train-parser`.
type ParserOption interface {
	applyParser(*parserOptions)
}

// DependencyOption is an option of both trainings of a dependency model:
// [WithDependencyDictionary].
type DependencyOption interface {
	ChunkerOption
	ParserOption
}

// TrainingOption is an option of the training of a dictionary and of the
// training of a chunker: [WithLambda], [WithMaxIter], [WithRegularization]
// and [WithEta].
type TrainingOption interface {
	TrainOption
	ChunkerOption
}

// chunkerOptions are the settings the options of TrainChunker change, each
// a call of the library on the settings of the training.
type chunkerOptions struct {
	set []func(config *C.LinderaChunkerTrainerConfig, cerr **C.LinderaError) C.LinderaStatus
	// err is the first setting that cannot be passed to the library.
	err error
}

// parserOptions are the settings the options of TrainParser change, each a
// call of the library on the settings of the training.
type parserOptions struct {
	set []func(config *C.LinderaParserTrainerConfig, cerr **C.LinderaError) C.LinderaStatus
	// err is the first setting that cannot be passed to the library.
	err error
}

// fail keeps the first setting that cannot be passed to the library.
func (o *chunkerOptions) fail(err error) {
	if o.err == nil {
		o.err = err
	}
}

// fail keeps the first setting that cannot be passed to the library.
func (o *parserOptions) fail(err error) {
	if o.err == nil {
		o.err = err
	}
}

type chunkerOption func(*chunkerOptions)

func (f chunkerOption) applyChunker(o *chunkerOptions) { f(o) }

type parserOption func(*parserOptions)

func (f parserOption) applyParser(o *parserOptions) { f(o) }

// trainingOption is an option of Train and of TrainChunker.
type trainingOption struct {
	train   func(*trainOptions)
	chunker func(*chunkerOptions)
}

func (o trainingOption) applyTrain(t *trainOptions)     { o.train(t) }
func (o trainingOption) applyChunker(c *chunkerOptions) { o.chunker(c) }

// dependencyOption is an option of TrainChunker and of TrainParser.
type dependencyOption struct {
	chunker func(*chunkerOptions)
	parser  func(*parserOptions)
}

func (o dependencyOption) applyChunker(c *chunkerOptions) { o.chunker(c) }
func (o dependencyOption) applyParser(p *parserOptions)   { o.parser(p) }

// chunkerSetting is the option of one setting of the library for
// TrainChunker.
func chunkerSetting(set func(config *C.LinderaChunkerTrainerConfig, cerr **C.LinderaError) C.LinderaStatus) ChunkerOption {
	return chunkerOption(func(o *chunkerOptions) { o.set = append(o.set, set) })
}

// parserSetting is the option of one setting of the library for
// TrainParser.
func parserSetting(set func(config *C.LinderaParserTrainerConfig, cerr **C.LinderaError) C.LinderaStatus) ParserOption {
	return parserOption(func(o *parserOptions) { o.set = append(o.set, set) })
}

// uint32Arg is a count of the settings of a parser for the library: an
// invalid-argument error, which names it, when it is negative or larger
// than the largest uint32.
func uint32Arg(what string, n int) (C.uint32_t, error) {
	if n < 0 {
		return 0, invalidArgument(what+" is negative", nil)
	}
	if uint64(n) > math.MaxUint32 {
		return 0, invalidArgument(what+" is larger than "+strconv.FormatUint(math.MaxUint32, 10), nil)
	}
	return C.uint32_t(n), nil
}

// parserCount is the option of a count of the settings of a parser, which
// set passes to the library.
func parserCount(what string, n int, set func(config *C.LinderaParserTrainerConfig, n C.uint32_t, cerr **C.LinderaError) C.LinderaStatus) ParserOption {
	return parserOption(func(o *parserOptions) {
		count, err := uint32Arg(what, n)
		if err != nil {
			o.fail(err)
			return
		}
		o.set = append(o.set, func(config *C.LinderaParserTrainerConfig, cerr **C.LinderaError) C.LinderaStatus {
			return set(config, count, cerr)
		})
	})
}

// WithDependencyDictionary sets the dictionary a dependency model is for,
// whose schema and defaults the training takes: "ipadic" (the default),
// "unidic", "unidic-cwj" or "unidic-csj", in lower case. Another name fails
// the training with an error of the kind [KindInvalidArgument].
func WithDependencyDictionary(name string) DependencyOption {
	return dependencyOption{
		chunker: func(o *chunkerOptions) {
			o.set = append(o.set, func(config *C.LinderaChunkerTrainerConfig, cerr **C.LinderaError) C.LinderaStatus {
				p, n := textArg(name)
				defer runtime.KeepAlive(name)
				return C.lindera_chunker_trainer_config_set_dictionary(config, p, n, cerr)
			})
		},
		parser: func(o *parserOptions) {
			o.set = append(o.set, func(config *C.LinderaParserTrainerConfig, cerr **C.LinderaError) C.LinderaStatus {
				p, n := textArg(name)
				defer runtime.KeepAlive(name)
				return C.lindera_parser_trainer_config_set_dictionary(config, p, n, cerr)
			})
		},
	}
}

// WithTemplate gives the training of a chunker a file with the template of
// its features, in the format of CRF++, in place of the one of the
// dictionary.
func WithTemplate(path string) ChunkerOption {
	return chunkerSetting(func(config *C.LinderaChunkerTrainerConfig, cerr **C.LinderaError) C.LinderaStatus {
		p, n := textArg(path)
		defer runtime.KeepAlive(path)
		return C.lindera_chunker_trainer_config_set_template(config, p, n, cerr)
	})
}

// WithColumns sets the columns the template of a chunker reads, as
// "surface,pos,cform": "surface", "pos", "ctype", "cform" and "base". The
// default is the columns of the dictionary. Columns that cannot be read
// fail the training with an error of the kind [KindInvalidArgument].
func WithColumns(columns string) ChunkerOption {
	return chunkerSetting(func(config *C.LinderaChunkerTrainerConfig, cerr **C.LinderaError) C.LinderaStatus {
		p, n := textArg(columns)
		defer runtime.KeepAlive(columns)
		return C.lindera_chunker_trainer_config_set_columns(config, p, n, cerr)
	})
}

// WithSentencesOnly trains a chunker on the sentences of the training data
// alone, without the texts that do not end as a sentence, which the
// training makes from them by default.
func WithSentencesOnly() ChunkerOption {
	return chunkerSetting(func(config *C.LinderaChunkerTrainerConfig, cerr **C.LinderaError) C.LinderaStatus {
		return C.lindera_chunker_trainer_config_set_sentences_only(config, true, cerr)
	})
}

// WithChunker gives the training of a parser the model file of a chunker
// for the same dictionary: the training adds the parser to it, which the
// token filter japanese_dependency needs. Without it, the training writes a
// model file with the parser alone.
func WithChunker(path string) ParserOption {
	return parserSetting(func(config *C.LinderaParserTrainerConfig, cerr **C.LinderaError) C.LinderaStatus {
		p, n := textArg(path)
		defer runtime.KeepAlive(path)
		return C.lindera_parser_trainer_config_set_chunker(config, p, n, cerr)
	})
}

// WithFeatures sets the groups of features of a parser, as `lindera
// dependency train-parser --features` takes them: names among "distance",
// "source", "target", "left", "right", "children", "gap", "after" and
// "agree", separated by commas. The default is every group but "agree".
// Groups that cannot be read fail the training with an error of the kind
// [KindInvalidArgument].
func WithFeatures(groups string) ParserOption {
	return parserSetting(func(config *C.LinderaParserTrainerConfig, cerr **C.LinderaError) C.LinderaStatus {
		p, n := textArg(groups)
		defer runtime.KeepAlive(groups)
		return C.lindera_parser_trainer_config_set_features(config, p, n, cerr)
	})
}

// WithAlgorithm sets the algorithm of the training of a parser. The default
// is [AlgorithmDCD]. The library takes the names in any case; another name
// fails the training with an error of the kind [KindInvalidArgument].
func WithAlgorithm(algorithm Algorithm) ParserOption {
	return parserSetting(func(config *C.LinderaParserTrainerConfig, cerr **C.LinderaError) C.LinderaStatus {
		name := string(algorithm)
		p, n := textArg(name)
		defer runtime.KeepAlive(name)
		return C.lindera_parser_trainer_config_set_algorithm(config, p, n, cerr)
	})
}

// WithCost sets the cost of the training of a parser: the most one training
// decision adds to the weights, a finite number above 0. The default is the
// one of the algorithm: 0.0015 for [AlgorithmDCD], 0.001 for
// [AlgorithmPA].
func WithCost(cost float64) ParserOption {
	return parserSetting(func(config *C.LinderaParserTrainerConfig, cerr **C.LinderaError) C.LinderaStatus {
		return C.lindera_parser_trainer_config_set_cost(config, C.double(cost), cerr)
	})
}

// WithIterations sets the passes of [AlgorithmPA] over the training
// decisions: 1 or more. The default is 10.
func WithIterations(n int) ParserOption {
	return parserCount("the number of passes", n, func(config *C.LinderaParserTrainerConfig, n C.uint32_t, cerr **C.LinderaError) C.LinderaStatus {
		return C.lindera_parser_trainer_config_set_iterations(config, n, cerr)
	})
}

// WithAveraged makes [AlgorithmPA] average the weights after every
// decision.
func WithAveraged() ParserOption {
	return parserSetting(func(config *C.LinderaParserTrainerConfig, cerr **C.LinderaError) C.LinderaStatus {
		return C.lindera_parser_trainer_config_set_averaged(config, true, cerr)
	})
}

// WithPairs sets the table of the weights of the pairs of features of a
// parser. The default is [PairsHashed]. The library takes the names in any
// case; another name fails the training with an error of the kind
// [KindInvalidArgument].
func WithPairs(pairs Pairs) ParserOption {
	return parserSetting(func(config *C.LinderaParserTrainerConfig, cerr **C.LinderaError) C.LinderaStatus {
		name := string(pairs)
		p, n := textArg(name)
		defer runtime.KeepAlive(name)
		return C.lindera_parser_trainer_config_set_pairs(config, p, n, cerr)
	})
}

// WithMinSupport sets, for [PairsExact], the training decisions a pair has
// to be in to get a weight. The default is 1.
func WithMinSupport(n int) ParserOption {
	return parserCount("the support of a pair", n, func(config *C.LinderaParserTrainerConfig, n C.uint32_t, cerr **C.LinderaError) C.LinderaStatus {
		return C.lindera_parser_trainer_config_set_min_support(config, n, cerr)
	})
}

// WithBits sets, for [PairsHashed], the bits of the table, which has
// 2^bits weights: 1 to 30. The default is 22.
func WithBits(bits int) ParserOption {
	return parserCount("the number of bits of the table", bits, func(config *C.LinderaParserTrainerConfig, n C.uint32_t, cerr **C.LinderaError) C.LinderaStatus {
		return C.lindera_parser_trainer_config_set_bits(config, n, cerr)
	})
}

// WithMinCount sets the training decisions a feature of a parser has to be
// in to be used. The default is 1.
func WithMinCount(n int) ParserOption {
	return parserCount("the count of a feature", n, func(config *C.LinderaParserTrainerConfig, n C.uint32_t, cerr **C.LinderaError) C.LinderaStatus {
		return C.lindera_parser_trainer_config_set_min_count(config, n, cerr)
	})
}

// WithPairThreshold sets, for [PairsExact], how close to 0 the weight of a
// pair is left out: a pair whose weight is closer is. A finite number, 0 or
// more. The default is 0.
func WithPairThreshold(threshold float64) ParserOption {
	return parserSetting(func(config *C.LinderaParserTrainerConfig, cerr **C.LinderaError) C.LinderaStatus {
		return C.lindera_parser_trainer_config_set_pair_threshold(config, C.double(threshold), cerr)
	})
}

// WithQuantization sets how the weights of a parser are written in its
// model file. The default is [QuantizationI8]. The library takes the names
// in any case; another name fails the training with an error of the kind
// [KindInvalidArgument].
func WithQuantization(quantization Quantization) ParserOption {
	return parserSetting(func(config *C.LinderaParserTrainerConfig, cerr **C.LinderaError) C.LinderaStatus {
		name := string(quantization)
		p, n := textArg(name)
		defer runtime.KeepAlive(name)
		return C.lindera_parser_trainer_config_set_quantization(config, p, n, cerr)
	})
}

// WithSeed sets, for [AlgorithmDCD], the seed of the order of the training
// decisions. The default is 1.
func WithSeed(seed uint64) ParserOption {
	return parserSetting(func(config *C.LinderaParserTrainerConfig, cerr **C.LinderaError) C.LinderaStatus {
		return C.lindera_parser_trainer_config_set_seed(config, C.uint64_t(seed), cerr)
	})
}

// TrainChunker trains the chunker of a dependency model on training data in
// the lattice format (input), and writes a model file with the chunker
// alone (output), as `lindera dependency train-chunker` does; the same
// training data and options give the same model file. [TrainParser] then
// adds a parser to it. The call returns when the training is over. The
// library writes a line for each iteration of its optimizer and the
// summary of the command to the standard error of the process.
//
// It fails with an error of the kind [KindInvalidArgument] when a path is
// empty, an option is out of its range (the message names it) or the
// template cannot be parsed, of the kind [KindIO] when a file cannot be
// opened, read or written, and of the kind [KindRuntime] when the training
// data cannot be trained on, and with a library that was built without the
// feature "train" ([HasFeature]).
func TrainChunker(input, output string, opts ...ChunkerOption) error {
	if err := checkLibrary(); err != nil {
		return err
	}
	var o chunkerOptions
	for _, opt := range opts {
		if opt != nil {
			opt.applyChunker(&o)
		}
	}
	if o.err != nil {
		return o.err
	}
	config := C.lindera_chunker_trainer_config_new()
	if config == nil {
		return errNoObject("settings of the training of a chunker")
	}
	defer C.lindera_chunker_trainer_config_free(config)

	sets := []func(config *C.LinderaChunkerTrainerConfig, cerr **C.LinderaError) C.LinderaStatus{
		func(config *C.LinderaChunkerTrainerConfig, cerr **C.LinderaError) C.LinderaStatus {
			p, n := textArg(input)
			defer runtime.KeepAlive(input)
			return C.lindera_chunker_trainer_config_set_input(config, p, n, cerr)
		},
		func(config *C.LinderaChunkerTrainerConfig, cerr **C.LinderaError) C.LinderaStatus {
			p, n := textArg(output)
			defer runtime.KeepAlive(output)
			return C.lindera_chunker_trainer_config_set_output(config, p, n, cerr)
		},
	}
	for _, set := range append(sets, o.set...) {
		var cerr *C.LinderaError
		if err := takeError(set(config, &cerr), cerr); err != nil {
			return err
		}
	}

	var cerr *C.LinderaError
	status := C.lindera_chunker_trainer_train(config, &cerr)
	return takeError(status, cerr)
}

// TrainParser trains the parser of a dependency model on training data in
// the lattice format (input), and writes it to a model file (output), as
// `lindera dependency train-parser` does; the same training data and
// options give the same model file. With [WithChunker], the model file
// starts from the one of a chunker, as the token filter japanese_dependency
// needs; without it, it has the parser alone. The call returns when the
// training is over. The library writes the summary of the command to the
// standard error of the process.
//
// It fails with an error of the kind [KindInvalidArgument] when a path is
// empty, an option is out of its range (the message names it), or the
// model file of the chunker is for another dictionary or has no chunker, of
// the kind [KindIO] when a file cannot be opened, read or written, and of
// the kind [KindRuntime] when the training data cannot be trained on, and
// with a library that was built without the feature "train"
// ([HasFeature]).
func TrainParser(input, output string, opts ...ParserOption) error {
	if err := checkLibrary(); err != nil {
		return err
	}
	var o parserOptions
	for _, opt := range opts {
		if opt != nil {
			opt.applyParser(&o)
		}
	}
	if o.err != nil {
		return o.err
	}
	config := C.lindera_parser_trainer_config_new()
	if config == nil {
		return errNoObject("settings of the training of a parser")
	}
	defer C.lindera_parser_trainer_config_free(config)

	sets := []func(config *C.LinderaParserTrainerConfig, cerr **C.LinderaError) C.LinderaStatus{
		func(config *C.LinderaParserTrainerConfig, cerr **C.LinderaError) C.LinderaStatus {
			p, n := textArg(input)
			defer runtime.KeepAlive(input)
			return C.lindera_parser_trainer_config_set_input(config, p, n, cerr)
		},
		func(config *C.LinderaParserTrainerConfig, cerr **C.LinderaError) C.LinderaStatus {
			p, n := textArg(output)
			defer runtime.KeepAlive(output)
			return C.lindera_parser_trainer_config_set_output(config, p, n, cerr)
		},
	}
	for _, set := range append(sets, o.set...) {
		var cerr *C.LinderaError
		if err := takeError(set(config, &cerr), cerr); err != nil {
			return err
		}
	}

	var cerr *C.LinderaError
	status := C.lindera_parser_trainer_train(config, &cerr)
	return takeError(status, cerr)
}
