package lindera

// #include <stdlib.h>
// #include "lindera.h"
import "C"

import (
	"runtime"
	"sync"
	"unsafe"
)

// Tokenizer tokenizes texts. [TokenizerBuilder.Build] gives one, with the
// filters of the builder, and [NewTokenizer] one without filters, from a
// dictionary that is loaded. Close frees it.
//
// Goroutines may tokenize with one Tokenizer at the same time, and their
// calls run in parallel. A tokenizer of the library serves one call at a
// time, so the Tokenizer keeps copies of it, which share the dictionary: it
// makes one when a call finds none free, up to the number of CPUs the
// program uses (GOMAXPROCS when the Tokenizer was made), and a call beyond
// that waits for a copy.
//
// The methods that tokenize several texts in one call (TokenizeBatch and the
// like) run on threads of the library, and take turns.
type Tokenizer struct {
	_ noCopy

	// handles are the tokenizers of the library. It is an allocation of
	// its own, which the cleanup can hold without holding the Tokenizer.
	handles *handles
	// cleanup frees the handles when the Tokenizer is unreachable and was
	// not closed.
	cleanup runtime.Cleanup
}

// handle is a tokenizer of the library.
type handle = *C.LinderaTokenizer

// newTokenizer makes the Tokenizer of a tokenizer of the library, which it
// owns from then on.
func newTokenizer(first handle) *Tokenizer {
	h := &handles{
		first: first,
		idle:  []handle{first},
		all:   []handle{first},
		limit: max(1, runtime.GOMAXPROCS(0)),
	}
	h.changed.L = &h.mu
	h.batchFree.L = &h.mu
	t := &Tokenizer{handles: h}
	t.cleanup = runtime.AddCleanup(t, (*handles).close, h)
	return t
}

// NewTokenizer makes a tokenizer from a dictionary that is loaded, without
// a builder. The options are the mode ([WithMode]), a user dictionary
// ([WithUserDictionary]) and the left-space penalty ([WithSpacePenalty],
// [WithSpacePenaltyJSON]). The tokenizer takes what it needs of the
// dictionary and of the user dictionary, which can be closed before it.
//
// A tokenizer made this way has no filters; a [TokenizerBuilder] makes one
// with filters.
//
// It fails with an error of the kind [KindInvalidArgument] for no
// dictionary (nil) and for a mode whose penalty is not valid, with
// [ErrClosed] for a dictionary or a user dictionary that is closed, and
// when the dictionary cannot hold a word of the user dictionary.
func NewTokenizer(dictionary *Dictionary, opts ...TokenizerOption) (*Tokenizer, error) {
	if err := checkLibrary(); err != nil {
		return nil, err
	}
	var o tokenizerOptions
	for _, opt := range opts {
		if opt != nil {
			opt.applyTokenizer(&o)
		}
	}
	if o.err != nil {
		return nil, o.err
	}
	var out *C.LinderaTokenizer
	err := dictionary.use(func(d *C.LinderaDictionary) error {
		return o.userDictionary.use(func(u *C.LinderaUserDictionary) error {
			return o.mode.use(func(mode *C.LinderaMode) error {
				var cerr *C.LinderaError
				p, n := textArg(o.spacePenalty)
				status := C.lindera_tokenizer_new(d, mode, u, p, n, &out, &cerr)
				runtime.KeepAlive(o.spacePenalty)
				return takeError(status, cerr)
			})
		})
	})
	if err != nil {
		return nil, err
	}
	return newTokenizer(out), nil
}

// Tokenize tokenizes a text, which is UTF-8, and returns its tokens in the
// order of the text. A text without a token gives none.
//
// It fails with an error of the kind [KindInvalidArgument] for a text that
// is not UTF-8, and with [ErrClosed] after Close.
func (t *Tokenizer) Tokenize(text string) ([]Token, error) {
	defer runtime.KeepAlive(t)
	handle, err := t.handles.borrow()
	if err != nil {
		return nil, err
	}
	var result *C.LinderaResult
	var list C.LinderaTokens
	var cerr *C.LinderaError
	p, n := textArg(text)
	status := C.lindera_tokenizer_tokenize(handle, p, n, &result, &list, &cerr)
	runtime.KeepAlive(text)
	// The result does not need the tokenizer: the next call can have it
	// while the tokens are copied.
	t.handles.giveBack(handle)
	if err := takeError(status, cerr); err != nil {
		return nil, err
	}
	defer C.lindera_result_free(result)
	return tokensOf(list)
}

// TokenizeSurfaces tokenizes a text and returns the surfaces of its tokens
// alone, with where they are in the text and without their details: the
// fast way for a program that needs the words and no part of speech. The
// surfaces are those Tokenize gives.
//
// It fails as Tokenize does.
func (t *Tokenizer) TokenizeSurfaces(text string) ([]SurfaceToken, error) {
	defer runtime.KeepAlive(t)
	handle, err := t.handles.borrow()
	if err != nil {
		return nil, err
	}
	var result *C.LinderaResult
	var list C.LinderaSurfaces
	var cerr *C.LinderaError
	p, n := textArg(text)
	status := C.lindera_tokenizer_tokenize_surfaces(handle, p, n, &result, &list, &cerr)
	runtime.KeepAlive(text)
	t.handles.giveBack(handle)
	if err := takeError(status, cerr); err != nil {
		return nil, err
	}
	defer C.lindera_result_free(result)
	return surfacesOf(list)
}

// TokenizeNBest tokenizes a text and returns up to n tokenizations, the
// best first, each with its cost. The first is the one Tokenize gives. The
// options leave tokenizations out: [WithUnique] and [WithCostThreshold].
//
// It fails as Tokenize does, and with an error of the kind
// [KindInvalidArgument] for a negative n.
func (t *Tokenizer) TokenizeNBest(text string, n int, opts ...NBestOption) ([]NBestResult, error) {
	var o nbestOptions
	for _, opt := range opts {
		if opt != nil {
			opt.applyNBest(&o)
		}
	}
	count, err := nbestCount(n)
	if err != nil {
		return nil, err
	}
	defer runtime.KeepAlive(t)
	handle, err := t.handles.borrow()
	if err != nil {
		return nil, err
	}
	var result *C.LinderaResult
	var list C.LinderaNbest
	var cerr *C.LinderaError
	p, length := textArg(text)
	status := C.lindera_tokenizer_tokenize_nbest(handle, p, length, count, C.bool(o.unique), o.threshold(), &result, &list, &cerr)
	runtime.KeepAlive(text)
	t.handles.giveBack(handle)
	if err := takeError(status, cerr); err != nil {
		return nil, err
	}
	defer C.lindera_result_free(result)
	return nbestOf(list)
}

// TokenizeBatch tokenizes each of several texts as Tokenize does, on
// threads of the library, and returns the tokens of each text in the order
// of the texts. [WithMaxThreads] sets the most threads; the default is the
// number the system reports.
//
// The first text that fails, in the order of the texts, fails the call:
// the message of the error names it by its index. A call fails with an
// error of the kind [KindInvalidArgument] for a text that is not UTF-8 and
// for a negative number of threads, and with [ErrClosed] after Close.
func (t *Tokenizer) TokenizeBatch(texts []string, opts ...BatchOption) ([][]Token, error) {
	var o batchOptions
	for _, opt := range opts {
		if opt != nil {
			opt.applyBatch(&o)
		}
	}
	threads, err := o.threads()
	if err != nil {
		return nil, err
	}
	var result *C.LinderaResult
	var batch C.LinderaTokensBatch
	err = t.batch(texts, func(handle handle, array *C.LinderaStr, n C.size_t, cerr **C.LinderaError) C.LinderaStatus {
		return C.lindera_tokenizer_tokenize_batch(handle, array, n, threads, &result, &batch, cerr)
	})
	if err != nil {
		return nil, err
	}
	defer C.lindera_result_free(result)
	out := make([][]Token, int(batch.len))
	for i, list := range unsafe.Slice(batch.texts, len(out)) {
		if out[i], err = tokensOf(list); err != nil {
			return nil, err
		}
	}
	return out, nil
}

// TokenizeSurfacesBatch tokenizes each of several texts as TokenizeSurfaces
// does, on threads of the library, and returns the surfaces of each text in
// the order of the texts. Its option and its failures are those of
// TokenizeBatch.
func (t *Tokenizer) TokenizeSurfacesBatch(texts []string, opts ...BatchOption) ([][]SurfaceToken, error) {
	var o batchOptions
	for _, opt := range opts {
		if opt != nil {
			opt.applyBatch(&o)
		}
	}
	threads, err := o.threads()
	if err != nil {
		return nil, err
	}
	var result *C.LinderaResult
	var batch C.LinderaSurfacesBatch
	err = t.batch(texts, func(handle handle, array *C.LinderaStr, n C.size_t, cerr **C.LinderaError) C.LinderaStatus {
		return C.lindera_tokenizer_tokenize_surfaces_batch(handle, array, n, threads, &result, &batch, cerr)
	})
	if err != nil {
		return nil, err
	}
	defer C.lindera_result_free(result)
	out := make([][]SurfaceToken, int(batch.len))
	for i, list := range unsafe.Slice(batch.texts, len(out)) {
		if out[i], err = surfacesOf(list); err != nil {
			return nil, err
		}
	}
	return out, nil
}

// TokenizeNBestBatch tokenizes each of several texts as TokenizeNBest does,
// with the same n and the same options for every text, on threads of the
// library, and returns the tokenizations of each text in the order of the
// texts. Its options are those of TokenizeNBest and of TokenizeBatch, and
// so are its failures.
func (t *Tokenizer) TokenizeNBestBatch(texts []string, n int, opts ...NBestBatchOption) ([][]NBestResult, error) {
	var o nbestBatchOptions
	for _, opt := range opts {
		if opt != nil {
			opt.applyNBestBatch(&o)
		}
	}
	count, err := nbestCount(n)
	if err != nil {
		return nil, err
	}
	threads, err := o.batch.threads()
	if err != nil {
		return nil, err
	}
	var result *C.LinderaResult
	var batch C.LinderaNbestBatch
	err = t.batch(texts, func(handle handle, array *C.LinderaStr, length C.size_t, cerr **C.LinderaError) C.LinderaStatus {
		return C.lindera_tokenizer_tokenize_nbest_batch(handle, array, length, count, C.bool(o.nbest.unique), o.nbest.threshold(), threads, &result, &batch, cerr)
	})
	if err != nil {
		return nil, err
	}
	defer C.lindera_result_free(result)
	out := make([][]NBestResult, int(batch.len))
	for i, list := range unsafe.Slice(batch.texts, len(out)) {
		if out[i], err = nbestOf(list); err != nil {
			return nil, err
		}
	}
	return out, nil
}

// batch runs a call of the library that tokenizes several texts, with the
// handle of the batches, for which the call waits its turn. The call gives
// a result, which the caller reads and frees when batch returns nil.
func (t *Tokenizer) batch(texts []string, call func(handle handle, texts *C.LinderaStr, n C.size_t, cerr **C.LinderaError) C.LinderaStatus) error {
	defer runtime.KeepAlive(t)
	handle, err := t.handles.borrowForBatch()
	if err != nil {
		return err
	}
	// The turn ends and the copy of the texts is freed when the call
	// panics too: Close waits for the turn.
	defer t.handles.giveBackBatch()
	array, free := textsArg(texts)
	defer free()
	var cerr *C.LinderaError
	status := call(handle, unsafe.SliceData(array), C.size_t(len(array)), &cerr)
	return takeError(status, cerr)
}

// textsArg is the texts of a batch as the array of strings the library
// takes: one block of C memory that holds the array and, after it, a copy of
// the bytes of every text. The caller frees it with free, after the call.
//
// An array that points into the Go strings would need each string pinned
// (the rules of cgo, for a pointer that is stored in memory C reads), which
// costs more than the copy does: for 4096 short texts, 190 µs against 9 µs.
func textsArg(texts []string) (array []C.LinderaStr, free func()) {
	if len(texts) == 0 {
		return nil, func() {}
	}
	total := 0
	for _, text := range texts {
		total += len(text)
	}
	header := len(texts) * int(unsafe.Sizeof(C.LinderaStr{}))
	// The memory is zeroed because pointers are stored in it: the garbage
	// collector looks at what a pointer replaces, and stops the program when
	// that is the address of Go memory that was freed (the rules of cgo). One
	// byte more, so that a text of no byte at the end has an address.
	memory := C.calloc(1, C.size_t(header+total+1))
	array = unsafe.Slice((*C.LinderaStr)(memory), len(texts))
	bytes := unsafe.Slice((*byte)(unsafe.Add(memory, header)), total+1)
	offset := 0
	for i, text := range texts {
		copy(bytes[offset:], text)
		array[i] = C.LinderaStr{ptr: (*C.uint8_t)(unsafe.Pointer(&bytes[offset])), len: C.size_t(len(text))}
		offset += len(text)
	}
	return array, func() { C.free(memory) }
}

// nbestCount is the number of tokenizations a caller asks for, as the
// library takes it.
func nbestCount(n int) (C.size_t, error) {
	if n < 0 {
		return 0, invalidArgument("the number of tokenizations is negative", nil)
	}
	return C.size_t(n), nil
}

// threshold is the cost threshold as the library takes it: a pointer to the
// number, or nil for none.
func (o nbestOptions) threshold() *C.int64_t {
	if !o.hasCostThreshold {
		return nil
	}
	threshold := C.int64_t(o.costThreshold)
	return &threshold
}

// threads is the most threads of a batch as the library takes it.
func (o batchOptions) threads() (C.size_t, error) {
	if o.maxThreads < 0 {
		return 0, invalidArgument("the number of threads is negative", nil)
	}
	return C.size_t(o.maxThreads), nil
}

// Close frees the tokenizer. A second call does nothing. It waits for the
// calls that are tokenizing; a call that starts after it fails with
// [ErrClosed].
func (t *Tokenizer) Close() error {
	t.cleanup.Stop()
	t.handles.close()
	return nil
}

// handles are the tokenizers of the library behind one Tokenizer: the one it
// was made with and the copies of it, each of which one call uses at a time.
type handles struct {
	mu sync.Mutex
	// changed is signalled when a handle comes back, when a copy is made
	// or fails to be, and when the handles are closed.
	changed sync.Cond
	// first is the tokenizer the copies are made from.
	first handle
	// idle are the handles no call is using.
	idle []handle
	// all are the handles that exist.
	all []handle
	// limit is the most handles there can be.
	limit int
	// making is the number of copies that are being made.
	making int
	// lent is the number of handles calls are using.
	lent int
	// waiting is the number of calls that wait for a handle.
	waiting int
	// closed is set by close: no handle is lent after it.
	closed bool

	// batching says that a call is tokenizing several texts. Such calls
	// take turns, on the first handle: the library runs a batch on
	// threads of its own, whose workers it keeps with the tokenizer the
	// batch ran on, so they are made once, and a call that waits for its
	// turn waits here and not in the library.
	batching bool
	// batchFree is signalled when that call is done, and when the handles
	// are closed.
	batchFree sync.Cond
	// batchWaiting is the number of calls that wait for their turn.
	batchWaiting int
}

// borrow gives a handle no other call is using, which the caller gives back.
// It makes a copy when none is free and the limit allows one, and waits for
// a handle otherwise. It returns ErrClosed when the handles are closed.
func (h *handles) borrow() (handle, error) {
	h.mu.Lock()
	defer h.mu.Unlock()
	for {
		if h.closed {
			return nil, ErrClosed
		}
		if last := len(h.idle) - 1; last >= 0 {
			handle := h.idle[last]
			h.idle = h.idle[:last]
			h.lent++
			return handle, nil
		}
		if len(h.all)+h.making < h.limit {
			return h.copyLocked()
		}
		h.waiting++
		h.changed.Wait()
		h.waiting--
	}
}

// copyLocked makes a copy of the first handle and lends it. The lock is
// released while the library makes the copy (which waits for the call that
// is using the first handle), and close waits for it.
func (h *handles) copyLocked() (handle, error) {
	h.making++
	first := h.first
	h.mu.Unlock()
	var out handle
	var cerr *C.LinderaError
	status := C.lindera_tokenizer_clone(first, &out, &cerr)
	err := takeError(status, cerr)
	h.mu.Lock()
	h.making--
	h.changed.Broadcast()
	if err != nil {
		return nil, err
	}
	if h.closed {
		// Close is waiting for this copy, and frees the others.
		C.lindera_tokenizer_free(out)
		return nil, ErrClosed
	}
	h.all = append(h.all, out)
	h.lent++
	return out, nil
}

// giveBack returns a handle that borrow gave.
func (h *handles) giveBack(handle handle) {
	h.mu.Lock()
	h.idle = append(h.idle, handle)
	h.lent--
	if h.closed {
		// close and every call that waits are to see it.
		h.changed.Broadcast()
	} else {
		h.changed.Signal()
	}
	h.mu.Unlock()
}

// borrowForBatch gives the first handle to a call that tokenizes several
// texts, when no other such call is running, and waits for the turn of the
// call otherwise. The caller ends its turn with giveBackBatch. A call that
// tokenizes one text can be using the handle at the same time: the library
// keeps the two apart. It returns ErrClosed when the handles are closed.
func (h *handles) borrowForBatch() (handle, error) {
	h.mu.Lock()
	defer h.mu.Unlock()
	for {
		if h.closed {
			return nil, ErrClosed
		}
		if !h.batching {
			h.batching = true
			return h.first, nil
		}
		h.batchWaiting++
		h.batchFree.Wait()
		h.batchWaiting--
	}
}

// giveBackBatch ends the turn borrowForBatch gave.
func (h *handles) giveBackBatch() {
	h.mu.Lock()
	h.batching = false
	h.batchFree.Signal()
	if h.closed {
		// close is to see it.
		h.changed.Broadcast()
	}
	h.mu.Unlock()
}

// close frees every handle, after the calls that are using one, or making
// one, are done. A second call does nothing.
func (h *handles) close() {
	h.mu.Lock()
	defer h.mu.Unlock()
	if h.closed {
		return
	}
	h.closed = true
	h.changed.Broadcast()
	h.batchFree.Broadcast()
	for h.lent > 0 || h.making > 0 || h.batching {
		h.changed.Wait()
	}
	for _, handle := range h.all {
		C.lindera_tokenizer_free(handle)
	}
	h.first, h.idle, h.all = nil, nil, nil
}
