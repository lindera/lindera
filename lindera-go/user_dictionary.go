package lindera

// #include "lindera.h"
import "C"

import (
	"runtime"
	"sync"
)

// UserDictionary is a user dictionary that is loaded: words a program adds
// to those of a dictionary. [LoadUserDictionaryFor] gives one for a
// dictionary and [LoadUserDictionary] one with a metadata, and Close frees
// it. [LoadUserDictionaryFromBytesFor], [LoadUserDictionaryFromBytes] and
// [LoadUserDictionaryBinFromBytes] give one from the content of its file.
//
// A tokenizer that was made with a user dictionary has a copy of it, and
// does not need it afterwards. Goroutines may use one UserDictionary at the
// same time.
type UserDictionary struct {
	_ noCopy

	// mu keeps Close apart from the calls that use ptr.
	mu  sync.RWMutex
	ptr *C.LinderaUserDictionary
	// cleanup frees ptr when the UserDictionary is unreachable and was
	// not closed.
	cleanup runtime.Cleanup
}

// LoadUserDictionaryFor loads a user dictionary for a dictionary. uri is the
// path of a .csv file, which is built with the metadata of the dictionary
// and checked against its connection matrix, or of a .bin file, a user
// dictionary that was built before.
//
// A line of the simplest CSV is a surface, a part of speech and a reading:
//
//	東京スカイツリー,カスタム名詞,トウキョウスカイツリー
//
// A line of a CSV that the dictionary cannot hold fails the call, and the
// message names the line and the surface.
func LoadUserDictionaryFor(uri string, dictionary *Dictionary) (*UserDictionary, error) {
	if err := checkLibrary(); err != nil {
		return nil, err
	}
	var out *C.LinderaUserDictionary
	err := dictionary.use(func(ptr *C.LinderaDictionary) error {
		var cerr *C.LinderaError
		p, n := textArg(uri)
		status := C.lindera_user_dictionary_load_for(p, n, ptr, &out, &cerr)
		runtime.KeepAlive(uri)
		return takeError(status, cerr)
	})
	if err != nil {
		return nil, err
	}
	return newUserDictionary(out), nil
}

// newUserDictionary makes the UserDictionary of a user dictionary of the
// library, which it owns from then on.
func newUserDictionary(ptr *C.LinderaUserDictionary) *UserDictionary {
	u := &UserDictionary{ptr: ptr}
	u.cleanup = runtime.AddCleanup(u, func(ptr *C.LinderaUserDictionary) {
		C.lindera_user_dictionary_free(ptr)
	}, ptr)
	return u
}

// use runs a call of the library with the user dictionary, which is not
// closed while the call runs (the lock keeps the UserDictionary reachable,
// so it is not freed by the garbage collector either). No user dictionary
// (nil) is none for the library too.
func (u *UserDictionary) use(call func(ptr *C.LinderaUserDictionary) error) error {
	if u == nil {
		return call(nil)
	}
	u.mu.RLock()
	defer u.mu.RUnlock()
	if u.ptr == nil {
		return ErrClosed
	}
	return call(u.ptr)
}

// Close frees the user dictionary. A second call does nothing. It waits for
// the calls that are using the user dictionary.
func (u *UserDictionary) Close() error {
	u.mu.Lock()
	defer u.mu.Unlock()
	if u.ptr != nil {
		u.cleanup.Stop()
		C.lindera_user_dictionary_free(u.ptr)
		u.ptr = nil
	}
	return nil
}
