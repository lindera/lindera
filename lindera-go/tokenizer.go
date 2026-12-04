package lindera

// #include "lindera.h"
import "C"

import (
	"runtime"
	"sync"
)

// Tokenizer tokenizes texts. [TokenizerBuilder.Build] gives one, and Close
// frees it.
//
// Goroutines may tokenize with one Tokenizer at the same time, and their
// calls run in parallel. A tokenizer of the library serves one call at a
// time, so the Tokenizer keeps copies of it, which share the dictionary: it
// makes one when a call finds none free, up to the number of CPUs the
// program uses (GOMAXPROCS when the Tokenizer was made), and a call beyond
// that waits for a copy.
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
	t := &Tokenizer{handles: h}
	t.cleanup = runtime.AddCleanup(t, (*handles).close, h)
	return t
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
	for h.lent > 0 || h.making > 0 {
		h.changed.Wait()
	}
	for _, handle := range h.all {
		C.lindera_tokenizer_free(handle)
	}
	h.first, h.idle, h.all = nil, nil, nil
}
