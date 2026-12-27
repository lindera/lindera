package lindera

// #include "lindera.h"
import "C"

// What a function can be told and does not need is an option: a value a
// With... function gives, passed after the arguments the function needs.
//
//	tokenizer, err := lindera.NewTokenizer(dictionary, lindera.WithMode(lindera.DecomposeMode()))
//	results, err := tokenizer.TokenizeNBest(text, 3, lindera.WithUnique())
//
// Each function has the type of its options, and an option that several
// functions take has the types of all of them.

// TokenizerOption is an option of [NewTokenizer]: [WithMode],
// [WithUserDictionary], [WithSpacePenalty] or [WithSpacePenaltyJSON].
type TokenizerOption interface {
	applyTokenizer(*tokenizerOptions)
}

// tokenizerOptions are what the options of NewTokenizer set. The zero value
// is the defaults: the normal mode, no user dictionary, and the left-space
// penalty of the dictionary.
type tokenizerOptions struct {
	mode           Mode
	userDictionary *UserDictionary
	spacePenalty   string
	// err is the first error of an option.
	err error
}

type tokenizerOption func(*tokenizerOptions)

func (f tokenizerOption) applyTokenizer(o *tokenizerOptions) { f(o) }

// WithMode sets the mode of the tokenizer. The default is the normal mode.
func WithMode(mode Mode) TokenizerOption {
	return tokenizerOption(func(o *tokenizerOptions) { o.mode = mode })
}

// WithUserDictionary gives the tokenizer a user dictionary, of which it
// takes a copy. nil is none, which is the default.
func WithUserDictionary(userDictionary *UserDictionary) TokenizerOption {
	return tokenizerOption(func(o *tokenizerOptions) { o.userDictionary = userDictionary })
}

// WithSpacePenalty sets the left-space penalty (Korean) of the tokenizer: a
// value [TokenizerBuilder.SetSpacePenalty] takes. The default, and nil, is
// the rules the dictionary ships, if any.
func WithSpacePenalty(penalty any) TokenizerOption {
	return tokenizerOption(func(o *tokenizerOptions) {
		encoded, err := spacePenaltyText(penalty)
		if err != nil && o.err == nil {
			o.err = err
		}
		o.spacePenalty = encoded
	})
}

// WithSpacePenaltyJSON sets the left-space penalty (Korean) of the
// tokenizer, as JSON text, in the forms
// [TokenizerBuilder.SetSpacePenaltyJSON] takes. The default, and an empty
// text, is the rules the dictionary ships, if any.
func WithSpacePenaltyJSON(text string) TokenizerOption {
	return tokenizerOption(func(o *tokenizerOptions) { o.spacePenalty = text })
}

// NBestBatchOption is an option of [Tokenizer.TokenizeNBestBatch]: an
// [NBestOption] or a [BatchOption].
type NBestBatchOption interface {
	applyNBestBatch(*nbestBatchOptions)
}

// NBestOption is an option of the methods that give the N best
// tokenizations, [Tokenizer.TokenizeNBest] and
// [Tokenizer.TokenizeNBestBatch]: [WithUnique] or [WithCostThreshold].
type NBestOption interface {
	NBestBatchOption
	applyNBest(*nbestOptions)
}

// BatchOption is an option of the methods that tokenize several texts,
// [Tokenizer.TokenizeBatch], [Tokenizer.TokenizeSurfacesBatch] and
// [Tokenizer.TokenizeNBestBatch]: [WithMaxThreads].
type BatchOption interface {
	NBestBatchOption
	applyBatch(*batchOptions)
}

// ThreadsOption is the option [WithMaxThreads] gives: an option of every
// function that runs on several threads, the batches, [Train] and
// [TrainChunker].
type ThreadsOption interface {
	BatchOption
	TrainOption
	ChunkerOption
}

// nbestOptions are what the options of an N-best tokenization set. The zero
// value is the defaults: every tokenization, whatever it costs.
type nbestOptions struct {
	unique           bool
	hasCostThreshold bool
	costThreshold    int64
}

// batchOptions are what the options of a batch set. The zero value is the
// default: the number of threads the system reports.
type batchOptions struct {
	maxThreads int
}

// nbestBatchOptions are what the options of an N-best tokenization of
// several texts set.
type nbestBatchOptions struct {
	nbest nbestOptions
	batch batchOptions
}

type nbestOption func(*nbestOptions)

func (f nbestOption) applyNBest(o *nbestOptions)           { f(o) }
func (f nbestOption) applyNBestBatch(o *nbestBatchOptions) { f(&o.nbest) }

// WithUnique leaves out a tokenization whose word boundaries are those of
// one before it.
func WithUnique() NBestOption {
	return nbestOption(func(o *nbestOptions) { o.unique = true })
}

// WithCostThreshold leaves out the tokenizations that cost more than the
// best one plus threshold.
func WithCostThreshold(threshold int64) NBestOption {
	return nbestOption(func(o *nbestOptions) {
		o.hasCostThreshold = true
		o.costThreshold = threshold
	})
}

// WithMaxThreads sets the most threads the call runs on. 0, which is the
// default, is the number of threads the system reports. A negative number
// fails the call with an error of the kind [KindInvalidArgument].
func WithMaxThreads(n int) ThreadsOption {
	return threadsOption(n)
}

// threadsOption is the option of WithMaxThreads.
type threadsOption int

func (n threadsOption) applyBatch(o *batchOptions)           { o.maxThreads = int(n) }
func (n threadsOption) applyNBestBatch(o *nbestBatchOptions) { o.batch.maxThreads = int(n) }

func (n threadsOption) applyChunker(o *chunkerOptions) {
	if n < 0 {
		o.fail(invalidArgument("the number of threads is negative", nil))
		return
	}
	o.set = append(o.set, func(config *C.LinderaChunkerTrainerConfig, cerr **C.LinderaError) C.LinderaStatus {
		return C.lindera_chunker_trainer_config_set_threads(config, C.size_t(n), cerr)
	})
}

func (n threadsOption) applyTrain(o *trainOptions) {
	if n < 0 {
		if o.err == nil {
			o.err = invalidArgument("the number of threads is negative", nil)
		}
		return
	}
	o.set = append(o.set, func(config *C.LinderaTrainerConfig, cerr **C.LinderaError) C.LinderaStatus {
		return C.lindera_trainer_config_set_max_threads(config, C.size_t(n), cerr)
	})
}
