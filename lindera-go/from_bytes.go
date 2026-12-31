package lindera

// #include "lindera.h"
import "C"

import (
	"fmt"
	"runtime"
	"unicode/utf8"
	"unsafe"
)

// LoadDictionaryFromBytes loads a dictionary from the contents of its files,
// for a program that has them in no directory: embedded in the program
// (go:embed), in an archive, or in an object storage. files has the content
// of each file by its name in the directory of a built dictionary, such as
// "dict.trie". The files are metadata.json, char_def.bin, matrix.mtx,
// dict.trie, dict.valsidx, dict.vals, dict.wordsidx, dict.words and unk.bin.
// Others, such as NOTICE.txt, are ignored.
//
// The library has a copy of what it needs when the function returns: the
// program can change the contents, or let go of them. The whole dictionary is
// then in memory. [LoadDictionary] maps the large files of a directory
// instead, so that only the parts that are used are read.
//
// It fails with an error of the kind [KindDictionary] when a file is missing,
// with its name in the message, of the kind [KindParse] when the dictionary
// has another format version than the library reads or a content cannot be
// read, and of the kind [KindInvalidArgument] when a name is not UTF-8.
//
// The program examples/embed of the module loads a dictionary from an
// embed.FS.
func LoadDictionaryFromBytes(files map[string][]byte) (*Dictionary, error) {
	if err := checkLibrary(); err != nil {
		return nil, err
	}
	// The files are pinned until the library has read them, and are let go
	// when the call panics too.
	var pinner runtime.Pinner
	defer pinner.Unpin()
	array, err := filesArg(files, &pinner)
	if err != nil {
		return nil, err
	}
	var out *C.LinderaDictionary
	var cerr *C.LinderaError
	status := C.lindera_dictionary_load_from_bytes(unsafe.SliceData(array), C.size_t(len(array)), &out, &cerr)
	if err := takeError(status, cerr); err != nil {
		return nil, err
	}
	return newDictionary(out), nil
}

// filesArg is files as the array the library takes. The array points into
// the Go memory of the names and the contents, which are pinned: they are few
// and large, so that pinning them costs next to nothing, and a copy would
// have the dictionary in memory once more (the texts of a batch are the
// other way round, see textsArg). The caller unpins them after the call.
//
// It fails for a name that is not UTF-8. The library would name the file by
// its index in the array, and a map has no order.
func filesArg(files map[string][]byte, pinner *runtime.Pinner) ([]C.LinderaFile, error) {
	if len(files) == 0 {
		return nil, nil
	}
	array := make([]C.LinderaFile, 0, len(files))
	for name, content := range files {
		if !utf8.ValidString(name) {
			return nil, invalidArgument(fmt.Sprintf("the name of a file is not valid UTF-8: %q", name), nil)
		}
		var file C.LinderaFile
		file.name.ptr, file.name.len = textArg(name)
		if file.name.ptr != nil {
			pinner.Pin(file.name.ptr)
		}
		file.content, file.content_len = bytesArg(content)
		if file.content != nil {
			pinner.Pin(file.content)
		}
		array = append(array, file)
	}
	return array, nil
}

// bytesArg is the pointer and the length of a slice, as a C function takes
// the content of a file: the bytes are not copied. As with textArg, the
// caller keeps the slice alive until the call returns.
func bytesArg(b []byte) (*C.uint8_t, C.size_t) {
	if len(b) == 0 {
		return nil, 0
	}
	return (*C.uint8_t)(unsafe.Pointer(unsafe.SliceData(b))), C.size_t(len(b))
}

// LoadUserDictionaryFromBytesFor loads a user dictionary for a dictionary
// from the content of a CSV file. It is [LoadUserDictionaryFor] for a program
// that has the CSV in memory: the CSV is built with the metadata of the
// dictionary, and checked against its connection matrix. A line that the
// dictionary cannot hold fails the call, and the message names the line and
// the surface.
//
// The library has a copy of what it needs when the function returns.
func LoadUserDictionaryFromBytesFor(csv []byte, dictionary *Dictionary) (*UserDictionary, error) {
	if err := checkLibrary(); err != nil {
		return nil, err
	}
	var out *C.LinderaUserDictionary
	err := dictionary.use(func(ptr *C.LinderaDictionary) error {
		var cerr *C.LinderaError
		p, n := bytesArg(csv)
		status := C.lindera_user_dictionary_load_from_bytes_for(p, n, ptr, &out, &cerr)
		runtime.KeepAlive(csv)
		return takeError(status, cerr)
	})
	if err != nil {
		return nil, err
	}
	return newUserDictionary(out), nil
}

// LoadUserDictionaryFromBytes loads a user dictionary with a metadata from
// the content of a CSV file, as [LoadUserDictionary] does from a path. The
// metadata is normally that of the dictionary the user dictionary is used
// with.
//
// The context IDs of the CSV are not checked here: a tokenizer checks them
// when it is made with the user dictionary. [LoadUserDictionaryFromBytesFor]
// checks them as it builds the CSV, and names the line.
//
// It fails with an error of the kind [KindInvalidArgument] for no metadata
// (nil). The library has a copy of what it needs when the function returns.
func LoadUserDictionaryFromBytes(csv []byte, metadata *Metadata) (*UserDictionary, error) {
	if err := checkLibrary(); err != nil {
		return nil, err
	}
	var out *C.LinderaUserDictionary
	err := metadata.use(func(m *C.LinderaMetadata) error {
		var cerr *C.LinderaError
		p, n := bytesArg(csv)
		status := C.lindera_user_dictionary_load_from_bytes(p, n, m, &out, &cerr)
		runtime.KeepAlive(csv)
		return takeError(status, cerr)
	})
	if err != nil {
		return nil, err
	}
	return newUserDictionary(out), nil
}

// LoadUserDictionaryBinFromBytes loads a user dictionary from the content of
// a .bin file, a user dictionary that was built before
// ([BuildUserDictionaryFor], [BuildUserDictionary]). A tokenizer checks its
// context IDs when it is made with the user dictionary.
//
// The library has a copy of what it needs when the function returns.
func LoadUserDictionaryBinFromBytes(bin []byte) (*UserDictionary, error) {
	if err := checkLibrary(); err != nil {
		return nil, err
	}
	var out *C.LinderaUserDictionary
	var cerr *C.LinderaError
	p, n := bytesArg(bin)
	status := C.lindera_user_dictionary_load_bin_from_bytes(p, n, &out, &cerr)
	runtime.KeepAlive(bin)
	if err := takeError(status, cerr); err != nil {
		return nil, err
	}
	return newUserDictionary(out), nil
}
