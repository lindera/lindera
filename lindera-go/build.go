package lindera

// #include "lindera.h"
import "C"

import "runtime"

// BuildOption is an option of [BuildDictionary]: [WithContextIDFreq].
type BuildOption interface {
	applyBuild(*buildOptions)
}

// buildOptions are what the options of BuildDictionary set. The zero value
// is the default: no histogram of the context IDs.
type buildOptions struct {
	contextIDFreq string
}

type buildOption func(*buildOptions)

func (f buildOption) applyBuild(o *buildOptions) { f(o) }

// WithContextIDFreq gives a build the path of a histogram of the context
// IDs, such as the context_id_freq.txt of a dictionary. It is read only when
// the metadata turns connection_id_mapping on, as the metadata.json of
// ko-dic and of UniDic does: the build then relabels the context IDs of the
// connection matrix by how often they are read, by the counts of the
// histogram or, without one, by the count of the entries. The relabelling
// changes the speed of tokenizing, never its result.
func WithContextIDFreq(path string) BuildOption {
	return buildOption(func(o *buildOptions) { o.contextIDFreq = path })
}

// BuildDictionary builds a dictionary from its source files, as
// `lindera dictionary build` does. inputDir is the directory of the source
// files (the lexicons as CSV, matrix.def, char.def, unk.def), outputDir the
// directory the dictionary is written to, which is made if it is not there,
// and metadata says how the source files are read: it is normally read from
// the metadata.json of the dictionary, with [LoadMetadata].
//
// It fails with an error of the kind [KindInvalidArgument] for no metadata
// (nil), of the kind [KindIO] when the source directory or the histogram
// cannot be read, and of the kind of what went wrong when the source does
// not build. The message starts with "Failed to build dictionary: ".
func BuildDictionary(inputDir, outputDir string, metadata *Metadata, opts ...BuildOption) error {
	if err := checkLibrary(); err != nil {
		return err
	}
	var o buildOptions
	for _, opt := range opts {
		if opt != nil {
			opt.applyBuild(&o)
		}
	}
	return metadata.use(func(m *C.LinderaMetadata) error {
		var cerr *C.LinderaError
		ip, in := textArg(inputDir)
		op, on := textArg(outputDir)
		fp, fn := textArg(o.contextIDFreq)
		status := C.lindera_dictionary_build(ip, in, op, on, m, fp, fn, &cerr)
		runtime.KeepAlive(inputDir)
		runtime.KeepAlive(outputDir)
		runtime.KeepAlive(o.contextIDFreq)
		return takeError(status, cerr)
	})
}

// BuildUserDictionary builds a user dictionary from a CSV file with a
// metadata, and writes it to a file. outputFile should end with ".bin": the
// functions that load a user dictionary choose how to read a file by its
// extension. metadata is normally that of the dictionary the user
// dictionary is used with; nil is the default metadata ([NewMetadata]).
//
// The context IDs of the rows are not checked here: a tokenizer checks them
// when it is made with the user dictionary. [BuildUserDictionaryFor] checks
// them as it builds.
//
// It fails with an error of the kind [KindIO] when the CSV cannot be read.
// The message starts with "Failed to build user dictionary: ".
func BuildUserDictionary(inputFile, outputFile string, metadata *Metadata) error {
	if err := checkLibrary(); err != nil {
		return err
	}
	return metadata.use(func(m *C.LinderaMetadata) error {
		var cerr *C.LinderaError
		ip, in := textArg(inputFile)
		op, on := textArg(outputFile)
		status := C.lindera_user_dictionary_build(ip, in, op, on, m, &cerr)
		runtime.KeepAlive(inputFile)
		runtime.KeepAlive(outputFile)
		return takeError(status, cerr)
	})
}

// BuildUserDictionaryFor builds a user dictionary from a CSV file for a
// dictionary, and writes it to a file, which should end with ".bin". The
// CSV is built with the metadata of the dictionary, and the context IDs of
// every row are checked against its connection matrix: a row outside the
// matrix fails the build with an error of the kind [KindParse], with the
// line and the surface in the message, and no file is written.
//
// It fails with an error of the kind [KindInvalidArgument] for no
// dictionary (nil), and with [ErrClosed] for one that is closed.
func BuildUserDictionaryFor(inputFile, outputFile string, dictionary *Dictionary) error {
	if err := checkLibrary(); err != nil {
		return err
	}
	return dictionary.use(func(d *C.LinderaDictionary) error {
		var cerr *C.LinderaError
		ip, in := textArg(inputFile)
		op, on := textArg(outputFile)
		status := C.lindera_user_dictionary_build_for(ip, in, op, on, d, &cerr)
		runtime.KeepAlive(inputFile)
		runtime.KeepAlive(outputFile)
		return takeError(status, cerr)
	})
}

// LoadUserDictionary loads a user dictionary with a metadata. uri is the
// path of a .csv file, which is built with the metadata (normally that of
// the dictionary the user dictionary is used with), or of a .bin file, a
// user dictionary that was built before.
//
// The context IDs of a CSV are not checked here: a tokenizer checks them
// when it is made with the user dictionary, and names an entry outside the
// connection matrix by its word ID. [LoadUserDictionaryFor] checks them as
// it builds the CSV, and names the line.
//
// It fails with an error of the kind [KindInvalidArgument] for no metadata
// (nil), and of the kind [KindIO] when the file cannot be read.
func LoadUserDictionary(uri string, metadata *Metadata) (*UserDictionary, error) {
	if err := checkLibrary(); err != nil {
		return nil, err
	}
	var out *C.LinderaUserDictionary
	err := metadata.use(func(m *C.LinderaMetadata) error {
		var cerr *C.LinderaError
		p, n := textArg(uri)
		status := C.lindera_user_dictionary_load(p, n, m, &out, &cerr)
		runtime.KeepAlive(uri)
		return takeError(status, cerr)
	})
	if err != nil {
		return nil, err
	}
	return newUserDictionary(out), nil
}
