package lindera

// #include <stdlib.h>
// #include "lindera.h"
import "C"

import (
	"fmt"
	"runtime"
	"sync"
	"unsafe"
)

// TokenFilter is a token filter on its own: it changes, joins or removes
// tokens, as it does after a tokenizer with the filter tokenized a text.
// [NewTokenFilter] makes one and Close frees it.
//
// A filter does not change after it is made. It can be applied to the tokens
// of any number of texts, by several goroutines at the same time, and
// appended to several builders
// ([TokenizerBuilder.AppendTokenFilterInstance]).
type TokenFilter struct {
	_ noCopy

	// mu keeps Close apart from the calls that use ptr.
	mu  sync.RWMutex
	ptr *C.LinderaTokenFilter
	// cleanup frees ptr when the TokenFilter is unreachable and was not
	// closed.
	cleanup runtime.Cleanup
}

// NewTokenFilter makes a token filter. kind is the name of the filter, for
// example "japanese_stop_tags", and args its arguments, as those of
// [TokenizerBuilder.AppendTokenFilter]: nil for none, or a value that
// encoding/json encodes as a JSON object.
//
// It fails when the name is not that of a token filter, when the filter cannot
// work with the arguments, and when a file they name cannot be read. Some
// mistakes, such as an argument that the filter does not know, are ignored with
// a warning in v7, and will be errors in v8.0.0.
func NewTokenFilter(kind string, args any) (*TokenFilter, error) {
	if err := checkLibrary(); err != nil {
		return nil, err
	}
	encoded, err := filterArgs(args)
	if err != nil {
		return nil, err
	}
	var out *C.LinderaTokenFilter
	var cerr *C.LinderaError
	kp, kn := textArg(kind)
	ap, an := textArg(encoded)
	status := C.lindera_token_filter_new(kp, kn, ap, an, &out, &cerr)
	runtime.KeepAlive(kind)
	runtime.KeepAlive(encoded)
	if err := takeError(status, cerr); err != nil {
		return nil, err
	}
	f := &TokenFilter{ptr: out}
	f.cleanup = runtime.AddCleanup(f, func(ptr *C.LinderaTokenFilter) {
		C.lindera_token_filter_free(ptr)
	}, out)
	return f, nil
}

// use runs a call of the library with the filter, which is not closed while
// the call runs (the lock keeps the TokenFilter reachable, so it is not
// freed by the garbage collector either). It fails for no filter, and with
// ErrClosed after Close.
func (f *TokenFilter) use(call func(ptr *C.LinderaTokenFilter) error) error {
	if f == nil {
		return invalidArgument("the token filter is nil", nil)
	}
	f.mu.RLock()
	defer f.mu.RUnlock()
	if f.ptr == nil {
		return ErrClosed
	}
	return call(f.ptr)
}

// Apply applies the filter to tokens, in the order of the text, and returns
// the filtered tokens. They are the tokens of a [Tokenizer], or tokens the
// program made itself. The tokens passed in are not changed, and the ones
// returned share nothing with them.
//
// dictionary is the dictionary the tokens are from: the filters read its
// name and its schema, which names the details. The details of the tokens
// are taken as they are, and a word is never looked up again.
//
// It fails with an error of the kind [KindInvalidArgument] for no dictionary
// (nil) and for a token that cannot be one: a string is not UTF-8, ByteEnd
// is less than ByteStart, or a number is negative. A PositionLength of 0 is
// taken as 1. It fails with [ErrClosed] after Close, and for a dictionary
// that is closed.
func (f *TokenFilter) Apply(tokens []Token, dictionary *Dictionary) ([]Token, error) {
	var filtered []Token
	err := f.use(func(filter *C.LinderaTokenFilter) error {
		return dictionary.use(func(d *C.LinderaDictionary) error {
			array, free, err := tokensArg(tokens)
			if err != nil {
				return err
			}
			defer free()
			var result *C.LinderaResult
			var list C.LinderaTokens
			var cerr *C.LinderaError
			status := C.lindera_token_filter_apply(filter, unsafe.SliceData(array), C.size_t(len(array)), d, &result, &list, &cerr)
			if err := takeError(status, cerr); err != nil {
				return err
			}
			defer C.lindera_result_free(result)
			filtered, err = tokensOf(list)
			return err
		})
	})
	return filtered, err
}

// Close frees the filter. A second call does nothing. It waits for the calls
// that are using the filter. The tokens it gave and the builders it was
// appended to do not need it afterwards.
func (f *TokenFilter) Close() error {
	f.mu.Lock()
	defer f.mu.Unlock()
	if f.ptr != nil {
		f.cleanup.Stop()
		C.lindera_token_filter_free(f.ptr)
		f.ptr = nil
	}
	return nil
}

// tokensArg is tokens as the array the library takes: one block of C memory
// that holds the array and, after it, the arrays of the details, the
// dependencies and a copy of the bytes of every string. The caller frees it
// with free, after the call. It fails for a number the library has no value
// for; the library checks the rest.
//
// The strings are copied for the reason textsArg gives.
func tokensArg(tokens []Token) (array []C.LinderaToken, free func(), err error) {
	if len(tokens) == 0 {
		return nil, func() {}, nil
	}
	details, dependencies, total := 0, 0, 0
	for i := range tokens {
		token := &tokens[i]
		if err := checkToken(i, token); err != nil {
			return nil, nil, err
		}
		total += len(token.Surface)
		for _, detail := range token.Details {
			total += len(detail)
		}
		details += len(token.Details)
		if token.Dependency != nil {
			dependencies++
		}
	}
	// The three kinds of structs are aligned to 8 bytes, and so are their
	// sizes: each array can start where the one before it ends.
	detailsAt := len(tokens) * int(unsafe.Sizeof(C.LinderaToken{}))
	dependenciesAt := detailsAt + details*int(unsafe.Sizeof(C.LinderaStr{}))
	bytesAt := dependenciesAt + dependencies*int(unsafe.Sizeof(C.LinderaTokenDependency{}))
	// Zeroed, and one byte more than the strings have, for the reasons
	// textsArg gives.
	memory := C.calloc(1, C.size_t(bytesAt+total+1))
	array = unsafe.Slice((*C.LinderaToken)(memory), len(tokens))
	allDetails := unsafe.Slice((*C.LinderaStr)(unsafe.Add(memory, detailsAt)), details)
	allDependencies := unsafe.Slice((*C.LinderaTokenDependency)(unsafe.Add(memory, dependenciesAt)), dependencies)
	bytes := unsafe.Slice((*byte)(unsafe.Add(memory, bytesAt)), total+1)
	str := func(s string) C.LinderaStr {
		copied := C.LinderaStr{ptr: (*C.uint8_t)(unsafe.Pointer(unsafe.SliceData(bytes))), len: C.size_t(len(s))}
		bytes = bytes[copy(bytes, s):]
		return copied
	}
	for i := range tokens {
		token := &tokens[i]
		c := &array[i]
		c.surface = str(token.Surface)
		c.byte_start = C.size_t(token.ByteStart)
		c.byte_end = C.size_t(token.ByteEnd)
		c.position = C.size_t(token.Position)
		c.position_length = C.size_t(max(token.PositionLength, 1))
		if len(token.Details) > 0 {
			own := allDetails[:len(token.Details)]
			allDetails = allDetails[len(own):]
			for j, detail := range token.Details {
				own[j] = str(detail)
			}
			c.details = unsafe.SliceData(own)
			c.details_len = C.size_t(len(own))
		}
		if token.Dependency != nil {
			allDependencies[0] = dependencyArg(token.Dependency)
			c.dependency = &allDependencies[0]
			allDependencies = allDependencies[1:]
		}
		c.word_id = C.uint32_t(token.WordID)
		if token.Unknown {
			c.flags = C.LINDERA_TOKEN_FLAG_UNKNOWN
		}
	}
	return array, func() { C.free(memory) }, nil
}

// checkToken checks the numbers of a token a program passed, of which the
// library has no negative ones, and no more than 32 bits of those of a
// dependency.
func checkToken(index int, token *Token) error {
	for _, field := range [...]struct {
		name  string
		value int
	}{
		{"ByteStart", token.ByteStart},
		{"ByteEnd", token.ByteEnd},
		{"Position", token.Position},
		{"PositionLength", token.PositionLength},
	} {
		if field.value < 0 {
			return invalidArgument(fmt.Sprintf("tokens[%d].%s is negative: %d", index, field.name, field.value), nil)
		}
	}
	if token.Dependency == nil {
		return nil
	}
	head := token.Dependency.Head
	if head == NoHead {
		head = 0
	}
	for _, field := range [...]struct {
		name  string
		value int
	}{
		{"Sentence", token.Dependency.Sentence},
		{"Bunsetsu", token.Dependency.Bunsetsu},
		{"Head", head},
	} {
		// The largest number of 32 bits stands for no head.
		if field.value < 0 || uint64(field.value) >= C.LINDERA_NO_HEAD {
			return invalidArgument(fmt.Sprintf("tokens[%d].Dependency.%s is out of range: %d", index, field.name, field.value), nil)
		}
	}
	return nil
}

// dependencyArg is the dependency of a token as the library takes it. Its
// numbers were checked by checkToken.
func dependencyArg(d *Dependency) C.LinderaTokenDependency {
	head := C.uint32_t(C.LINDERA_NO_HEAD)
	if d.Head != NoHead {
		head = C.uint32_t(d.Head)
	}
	return C.LinderaTokenDependency{
		score:    C.double(d.Score),
		sentence: C.uint32_t(d.Sentence),
		bunsetsu: C.uint32_t(d.Bunsetsu),
		head:     head,
		role:     C.LinderaBunsetsuRole(d.Role),
	}
}
