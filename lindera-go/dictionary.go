package lindera

// #include "lindera.h"
import "C"

import (
	"runtime"
	"sync"
)

// Dictionary is a dictionary that is loaded. [LoadDictionary] and
// [LoadDictionaryFromBytes] give one, and Close frees it. [NewTokenizer]
// makes a tokenizer from one, and [LoadUserDictionaryFor] loads a user
// dictionary for one.
//
// Goroutines may use one Dictionary at the same time.
type Dictionary struct {
	_ noCopy

	// mu keeps Close apart from the calls that use ptr.
	mu  sync.RWMutex
	ptr *C.LinderaDictionary
	// What is read once, when the dictionary is loaded.
	name     string
	encoding string
	// cleanup frees ptr when the Dictionary is unreachable and was not
	// closed.
	cleanup runtime.Cleanup
}

// LoadDictionary loads a dictionary. uri is the path of a directory that
// holds a built dictionary, or "embedded://<name>" (for example
// "embedded://ipadic") for a dictionary the library was built with.
//
// It fails with an error of the kind [KindIO] when the path does not exist,
// and of the kind [KindDictionary] when the library was not built with the
// embedded dictionary that is named. [LoadDictionaryFromBytes] loads a
// dictionary whose files are in memory.
func LoadDictionary(uri string) (*Dictionary, error) {
	if err := checkLibrary(); err != nil {
		return nil, err
	}
	var out *C.LinderaDictionary
	var cerr *C.LinderaError
	p, n := textArg(uri)
	status := C.lindera_dictionary_load(p, n, &out, &cerr)
	runtime.KeepAlive(uri)
	if err := takeError(status, cerr); err != nil {
		return nil, err
	}
	return newDictionary(out), nil
}

// newDictionary makes the Dictionary of a dictionary of the library, which it
// owns from then on.
func newDictionary(ptr *C.LinderaDictionary) *Dictionary {
	d := &Dictionary{
		ptr:      ptr,
		name:     goString(C.lindera_dictionary_metadata_name(ptr)),
		encoding: goString(C.lindera_dictionary_metadata_encoding(ptr)),
	}
	d.cleanup = runtime.AddCleanup(d, func(ptr *C.LinderaDictionary) {
		C.lindera_dictionary_free(ptr)
	}, ptr)
	return d
}

// Name returns the name of the dictionary, from its metadata (for example
// "ipadic").
func (d *Dictionary) Name() string {
	return d.name
}

// Encoding returns the character encoding of the source files of the
// dictionary, from its metadata (for example "UTF-8").
func (d *Dictionary) Encoding() string {
	return d.encoding
}

// use runs a call of the library with the dictionary, which is not closed
// while the call runs (the lock keeps the Dictionary reachable, so it is not
// freed by the garbage collector either). It fails for no dictionary, and
// with ErrClosed after Close.
func (d *Dictionary) use(call func(ptr *C.LinderaDictionary) error) error {
	if d == nil {
		return invalidArgument("the dictionary is nil", nil)
	}
	d.mu.RLock()
	defer d.mu.RUnlock()
	if d.ptr == nil {
		return ErrClosed
	}
	return call(d.ptr)
}

// Close frees the dictionary. A second call does nothing. It waits for the
// calls that are using the dictionary. A tokenizer that was made from the
// dictionary does not need it afterwards.
func (d *Dictionary) Close() error {
	d.mu.Lock()
	defer d.mu.Unlock()
	if d.ptr != nil {
		d.cleanup.Stop()
		C.lindera_dictionary_free(d.ptr)
		d.ptr = nil
	}
	return nil
}
