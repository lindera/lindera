package lindera

// #include "lindera.h"
import "C"

import "runtime"

// TrainFiles are the files a training reads and writes. Every one is
// needed.
type TrainFiles struct {
	// Seed is the seed lexicon: the words the dictionary starts from, as
	// CSV.
	Seed string
	// Corpus is the training corpus: text annotated with its words and
	// their features.
	Corpus string
	// CharDef is the character definition (char.def).
	CharDef string
	// UnkDef is the unknown word definition (unk.def).
	UnkDef string
	// FeatureDef is the feature definition (feature.def): the templates of
	// the features the model learns.
	FeatureDef string
	// RewriteDef is the rewrite rules (rewrite.def).
	RewriteDef string
	// Output is the model file the training writes. Its directory is made
	// if it is not there.
	Output string
}

// Regularization is a type of regularization of a training, by the name the
// library takes: [RegularizationL1], [RegularizationL2] or
// [RegularizationElasticNet].
type Regularization string

// The types of regularization of a training.
const (
	// RegularizationL1 is L1 regularization, which makes the weights of
	// many features 0.
	RegularizationL1 Regularization = "l1"
	// RegularizationL2 is L2 regularization, the default.
	RegularizationL2 Regularization = "l2"
	// RegularizationElasticNet mixes the two, by the ratio
	// [WithElasticNetL1Ratio] sets.
	RegularizationElasticNet Regularization = "elasticnet"
)

// TrainOption is an option of [Train]: [WithLambda], [WithMaxIter],
// [WithMaxThreads], [WithRegularization], [WithElasticNetL1Ratio] or
// [WithEta]. An option that is not given leaves the default of the library.
type TrainOption interface {
	applyTrain(*trainOptions)
}

// trainOptions are the settings an option of Train changes, each a call of
// the library on the settings of the training.
type trainOptions struct {
	set []func(config *C.LinderaTrainerConfig, cerr **C.LinderaError) C.LinderaStatus
	// err is the first setting that cannot be passed to the library.
	err error
}

type trainOption func(*trainOptions)

func (f trainOption) applyTrain(o *trainOptions) { f(o) }

// setting is the option of one setting of the library.
func setting(set func(config *C.LinderaTrainerConfig, cerr **C.LinderaError) C.LinderaStatus) TrainOption {
	return trainOption(func(o *trainOptions) { o.set = append(o.set, set) })
}

// WithLambda sets the regularization coefficient: a finite number, 0 or
// more. 0 disables regularization. For [Train], the default is 1.0, and
// with L2, MeCab's -c C is 1 / C, so 1.0 is MeCab's -c 1.0. For
// [TrainChunker], the default is the one of the dictionary: 0.5 for
// IPADIC, 0.25 for the three UniDic dictionaries.
func WithLambda(lambda float64) TrainingOption {
	return trainingOption{
		train: setting(func(config *C.LinderaTrainerConfig, cerr **C.LinderaError) C.LinderaStatus {
			return C.lindera_trainer_config_set_lambda(config, C.double(lambda), cerr)
		}).applyTrain,
		chunker: chunkerSetting(func(config *C.LinderaChunkerTrainerConfig, cerr **C.LinderaError) C.LinderaStatus {
			return C.lindera_chunker_trainer_config_set_lambda(config, C.double(lambda), cerr)
		}).applyChunker,
	}
}

// WithMaxIter sets the maximum number of iterations: 1 or more. The default
// is 100 for [Train] and 1000 for [TrainChunker]. Training stops earlier
// once the objective converges ([WithEta]).
func WithMaxIter(n int) TrainingOption {
	return trainingOption{
		train: func(o *trainOptions) {
			if n < 0 {
				if o.err == nil {
					o.err = invalidArgument("the maximum number of iterations is negative", nil)
				}
				return
			}
			o.set = append(o.set, func(config *C.LinderaTrainerConfig, cerr **C.LinderaError) C.LinderaStatus {
				return C.lindera_trainer_config_set_max_iter(config, C.uint64_t(n), cerr)
			})
		},
		chunker: func(o *chunkerOptions) {
			if n < 0 {
				o.fail(invalidArgument("the maximum number of iterations is negative", nil))
				return
			}
			o.set = append(o.set, func(config *C.LinderaChunkerTrainerConfig, cerr **C.LinderaError) C.LinderaStatus {
				return C.lindera_chunker_trainer_config_set_max_iterations(config, C.uint64_t(n), cerr)
			})
		},
	}
}

// WithRegularization sets the type of regularization. The default is
// [RegularizationL2] for [Train] and [RegularizationL1] for
// [TrainChunker], which takes no [RegularizationElasticNet]. The library
// takes the names in any case, and for [Train] the names "elastic_net" and
// "elastic-net" too; another name fails the training with an error of the
// kind [KindInvalidArgument].
func WithRegularization(regularization Regularization) TrainingOption {
	name := string(regularization)
	return trainingOption{
		train: setting(func(config *C.LinderaTrainerConfig, cerr **C.LinderaError) C.LinderaStatus {
			p, n := textArg(name)
			defer runtime.KeepAlive(name)
			return C.lindera_trainer_config_set_regularization(config, p, n, cerr)
		}).applyTrain,
		chunker: chunkerSetting(func(config *C.LinderaChunkerTrainerConfig, cerr **C.LinderaError) C.LinderaStatus {
			p, n := textArg(name)
			defer runtime.KeepAlive(name)
			return C.lindera_chunker_trainer_config_set_regularization(config, p, n, cerr)
		}).applyChunker,
	}
}

// WithElasticNetL1Ratio sets the L1 ratio of Elastic Net regularization: a
// number between 0 and 1. The default is 0.5. 0 uses only L2, 1 uses only
// L1. It is used only with [RegularizationElasticNet].
func WithElasticNetL1Ratio(ratio float64) TrainOption {
	return setting(func(config *C.LinderaTrainerConfig, cerr **C.LinderaError) C.LinderaStatus {
		return C.lindera_trainer_config_set_elastic_net_l1_ratio(config, C.double(ratio), cerr)
	})
}

// WithEta sets the tolerance of the convergence test: a finite number, 0 or
// more. The default is 5e-5, for [Train] and for [TrainChunker]. Training
// stops before the maximum number of iterations once the relative change of
// the objective stays below it for 3 iterations in a row. 0 disables the
// test.
func WithEta(eta float64) TrainingOption {
	return trainingOption{
		train: setting(func(config *C.LinderaTrainerConfig, cerr **C.LinderaError) C.LinderaStatus {
			return C.lindera_trainer_config_set_eta(config, C.double(eta), cerr)
		}).applyTrain,
		chunker: chunkerSetting(func(config *C.LinderaChunkerTrainerConfig, cerr **C.LinderaError) C.LinderaStatus {
			return C.lindera_chunker_trainer_config_set_eta(config, C.double(eta), cerr)
		}).applyChunker,
	}
}

// Train trains a model (a CRF) from a seed lexicon and an annotated corpus,
// and writes it to the output file, as `lindera dictionary train` does.
// [ExportModel] then writes the source files of a dictionary from the
// model, and [BuildDictionary] builds the dictionary. The call returns when
// the training is over. The library writes the progress to the standard
// output and to the standard error of the process.
//
// It fails with an error of the kind [KindInvalidArgument] when a file is
// not given or a setting is out of its range (the message has the range),
// of the kind [KindIO] when an input file does not exist or the model
// cannot be written, and of the kind [KindRuntime] when the files cannot be
// loaded or the training fails, and with a library that was built without
// the feature "train" ([HasFeature]).
func Train(files TrainFiles, opts ...TrainOption) error {
	if err := checkLibrary(); err != nil {
		return err
	}
	var o trainOptions
	for _, opt := range opts {
		if opt != nil {
			opt.applyTrain(&o)
		}
	}
	if o.err != nil {
		return o.err
	}
	config := C.lindera_trainer_config_new()
	if config == nil {
		return errNoObject("settings of a training")
	}
	defer C.lindera_trainer_config_free(config)

	paths := []struct {
		path string
		set  func(config *C.LinderaTrainerConfig, p *C.uint8_t, n C.size_t, cerr **C.LinderaError) C.LinderaStatus
	}{
		{files.Seed, func(c *C.LinderaTrainerConfig, p *C.uint8_t, n C.size_t, e **C.LinderaError) C.LinderaStatus {
			return C.lindera_trainer_config_set_seed(c, p, n, e)
		}},
		{files.Corpus, func(c *C.LinderaTrainerConfig, p *C.uint8_t, n C.size_t, e **C.LinderaError) C.LinderaStatus {
			return C.lindera_trainer_config_set_corpus(c, p, n, e)
		}},
		{files.CharDef, func(c *C.LinderaTrainerConfig, p *C.uint8_t, n C.size_t, e **C.LinderaError) C.LinderaStatus {
			return C.lindera_trainer_config_set_char_def(c, p, n, e)
		}},
		{files.UnkDef, func(c *C.LinderaTrainerConfig, p *C.uint8_t, n C.size_t, e **C.LinderaError) C.LinderaStatus {
			return C.lindera_trainer_config_set_unk_def(c, p, n, e)
		}},
		{files.FeatureDef, func(c *C.LinderaTrainerConfig, p *C.uint8_t, n C.size_t, e **C.LinderaError) C.LinderaStatus {
			return C.lindera_trainer_config_set_feature_def(c, p, n, e)
		}},
		{files.RewriteDef, func(c *C.LinderaTrainerConfig, p *C.uint8_t, n C.size_t, e **C.LinderaError) C.LinderaStatus {
			return C.lindera_trainer_config_set_rewrite_def(c, p, n, e)
		}},
		{files.Output, func(c *C.LinderaTrainerConfig, p *C.uint8_t, n C.size_t, e **C.LinderaError) C.LinderaStatus {
			return C.lindera_trainer_config_set_output(c, p, n, e)
		}},
	}
	for _, file := range paths {
		var cerr *C.LinderaError
		p, n := textArg(file.path)
		status := file.set(config, p, n, &cerr)
		runtime.KeepAlive(file.path)
		if err := takeError(status, cerr); err != nil {
			return err
		}
	}
	for _, set := range o.set {
		var cerr *C.LinderaError
		if err := takeError(set(config, &cerr), cerr); err != nil {
			return err
		}
	}

	var cerr *C.LinderaError
	status := C.lindera_trainer_train(config, &cerr)
	return takeError(status, cerr)
}

// ExportOption is an option of [ExportModel]: [WithMetadataFile].
type ExportOption interface {
	applyExport(*exportOptions)
}

// exportOptions are what the options of ExportModel set. The zero value is
// the default: no metadata.json.
type exportOptions struct {
	metadata string
}

type exportOption func(*exportOptions)

func (f exportOption) applyExport(o *exportOptions) { f(o) }

// WithMetadataFile gives an export the path of a metadata.json, which it
// updates with the values of the model (the default word cost, and a
// section model_info that records what the model was trained with) and
// writes with the other files, so that the directory builds into a
// dictionary as it is.
func WithMetadataFile(path string) ExportOption {
	return exportOption(func(o *exportOptions) { o.metadata = path })
}

// ExportModel writes the source files of a dictionary from a model that
// [Train] wrote, into outputDir, as `lindera dictionary export` does:
// lex.csv, matrix.def, unk.def, char.def, feature.def, rewrite.def,
// left-id.def and right-id.def, and the metadata.json of [WithMetadataFile].
// [BuildDictionary] builds a dictionary from them. The library lists the
// files it wrote on the standard output of the process.
//
// It fails with an error of the kind [KindIO] when the model or the
// metadata does not exist, and of the kind [KindRuntime] when the file is
// no model or the files cannot be written, and with a library that was
// built without the feature "train".
func ExportModel(model, outputDir string, opts ...ExportOption) error {
	if err := checkLibrary(); err != nil {
		return err
	}
	var o exportOptions
	for _, opt := range opts {
		if opt != nil {
			opt.applyExport(&o)
		}
	}
	var cerr *C.LinderaError
	mp, mn := textArg(model)
	op, on := textArg(outputDir)
	tp, tn := textArg(o.metadata)
	status := C.lindera_trainer_export(mp, mn, op, on, tp, tn, &cerr)
	runtime.KeepAlive(model)
	runtime.KeepAlive(outputDir)
	runtime.KeepAlive(o.metadata)
	return takeError(status, cerr)
}
