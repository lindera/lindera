package lindera

// #include "lindera.h"
import "C"

import (
	"runtime"
	"sort"
	"sync"
	"unsafe"
)

// CharacterFilter is a character filter on its own: it changes a text, as it
// does before a tokenizer with the filter tokenizes the text.
// [NewCharacterFilter] makes one and Close frees it.
//
// A filter does not change after it is made. It can be applied to any number
// of texts, by several goroutines at the same time, and appended to several
// builders ([TokenizerBuilder.AppendCharacterFilterInstance]).
type CharacterFilter struct {
	_ noCopy

	// mu keeps Close apart from the calls that use ptr.
	mu  sync.RWMutex
	ptr *C.LinderaCharacterFilter
	// cleanup frees ptr when the CharacterFilter is unreachable and was
	// not closed.
	cleanup runtime.Cleanup
}

// NewCharacterFilter makes a character filter. kind is the name of the
// filter, for example "unicode_normalize", and args its arguments, as those
// of [TokenizerBuilder.AppendCharacterFilter]: nil for none, or a value that
// encoding/json encodes as a JSON object.
//
// It fails when the name is not that of a character filter, and when the filter
// cannot work with the arguments. Some mistakes, such as an argument that the
// filter does not know, are ignored with a warning in v7, and will be errors in
// v8.0.0.
func NewCharacterFilter(kind string, args any) (*CharacterFilter, error) {
	if err := checkLibrary(); err != nil {
		return nil, err
	}
	encoded, err := filterArgs(args)
	if err != nil {
		return nil, err
	}
	var out *C.LinderaCharacterFilter
	var cerr *C.LinderaError
	kp, kn := textArg(kind)
	ap, an := textArg(encoded)
	status := C.lindera_character_filter_new(kp, kn, ap, an, &out, &cerr)
	runtime.KeepAlive(kind)
	runtime.KeepAlive(encoded)
	if err := takeError(status, cerr); err != nil {
		return nil, err
	}
	f := &CharacterFilter{ptr: out}
	f.cleanup = runtime.AddCleanup(f, func(ptr *C.LinderaCharacterFilter) {
		C.lindera_character_filter_free(ptr)
	}, out)
	return f, nil
}

// use runs a call of the library with the filter, which is not closed while
// the call runs (the lock keeps the CharacterFilter reachable, so it is not
// freed by the garbage collector either). It fails for no filter, and with
// ErrClosed after Close.
func (f *CharacterFilter) use(call func(ptr *C.LinderaCharacterFilter) error) error {
	if f == nil {
		return invalidArgument("the character filter is nil", nil)
	}
	f.mu.RLock()
	defer f.mu.RUnlock()
	if f.ptr == nil {
		return ErrClosed
	}
	return call(f.ptr)
}

// Apply applies the filter to a text, which is UTF-8, and returns the
// filtered text.
//
// It fails with an error of the kind [KindInvalidArgument] for a text that
// is not UTF-8, and with [ErrClosed] after Close.
func (f *CharacterFilter) Apply(text string) (FilteredText, error) {
	var filtered FilteredText
	err := f.use(func(ptr *C.LinderaCharacterFilter) error {
		var out *C.LinderaFilteredText
		var cerr *C.LinderaError
		p, n := textArg(text)
		status := C.lindera_character_filter_apply(ptr, p, n, &out, &cerr)
		runtime.KeepAlive(text)
		if err := takeError(status, cerr); err != nil {
			return err
		}
		defer C.lindera_filtered_text_free(out)
		filtered = FilteredText{
			Text:        goString(C.lindera_filtered_text_text(out)),
			corrections: correctionsOf(C.lindera_filtered_text_corrections(out)),
		}
		return nil
	})
	return filtered, err
}

// Close frees the filter. A second call does nothing. It waits for the calls
// that are using the filter. The texts it gave and the builders it was
// appended to do not need it afterwards.
func (f *CharacterFilter) Close() error {
	f.mu.Lock()
	defer f.mu.Unlock()
	if f.ptr != nil {
		f.cleanup.Stop()
		C.lindera_character_filter_free(f.ptr)
		f.ptr = nil
	}
	return nil
}

// FilteredText is what a character filter made of a text.
// [CharacterFilter.Apply] gives one. It is a value, which holds nothing of
// the library.
type FilteredText struct {
	// Text is the filtered text.
	Text string
	// corrections say how the offsets are corrected, by their offsets. None
	// is a filter that changed no offset.
	corrections []offsetCorrection
}

// offsetCorrection is from where on the offsets of a filtered text are
// corrected by one difference.
type offsetCorrection struct {
	// offset is an offset in the filtered text.
	offset int
	// start is that offset in the text before the filter, for the start of
	// a token, and end for the end of one.
	start, end int
}

// CorrectStartOffset returns where the start of a token of Text is in the text
// before the filter, as a tokenizer with the filter corrects it. Both are in
// bytes, as ByteStart of a [Token] is.
//
// Where the filter deleted characters, it is the offset after them, as the
// token starts after them, and [FilteredText.CorrectEndOffset] gives the one
// before them. Everywhere else the two give the same.
//
// A negative offset is taken as 0, and one past the end of Text as the end.
// After several character filters, correct an offset with the text of the
// last one first.
func (t FilteredText) CorrectStartOffset(offset int) int {
	offset, c := t.correction(offset)
	return c.start + offset - c.offset
}

// CorrectEndOffset returns where the end of a token of Text is in the text
// before the filter, as a tokenizer with the filter corrects it. Both are in
// bytes, as ByteEnd of a [Token] is.
//
// Where the filter deleted characters, it is the offset before them. The rest
// is as in [FilteredText.CorrectStartOffset].
//
// Where the filter deleted characters, the end of an empty range comes out
// before its start. A tokenizer takes the start for both.
func (t FilteredText) CorrectEndOffset(offset int) int {
	offset, c := t.correction(offset)
	return c.end + offset - c.offset
}

// correction returns an offset, moved into Text, and what corrects it.
func (t FilteredText) correction(offset int) (int, offsetCorrection) {
	offset = min(max(offset, 0), len(t.Text))
	after := sort.Search(len(t.corrections), func(i int) bool { return t.corrections[i].offset > offset })
	if after == 0 {
		return offset, offsetCorrection{}
	}
	return offset, t.corrections[after-1]
}

// correctionsOf copies the corrections of a filtered text of the library, or
// returns nil when no offset is corrected. It is called before the filtered
// text is freed.
func correctionsOf(list C.LinderaOffsetCorrections) []offsetCorrection {
	source := unsafe.Slice(list.corrections, int(list.len))
	if len(source) == 0 || len(source) == 1 && source[0].start == 0 && source[0].end == 0 {
		return nil
	}
	corrections := make([]offsetCorrection, len(source))
	for i, c := range source {
		corrections[i] = offsetCorrection{offset: int(c.offset), start: int(c.start), end: int(c.end)}
	}
	return corrections
}
