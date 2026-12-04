package lindera

// #include "lindera.h"
import "C"

import "runtime"

// Penalty is the penalty of the decompose mode: what a long word costs,
// which makes the tokenizer prefer the shorter words it is made of. A word
// of more characters than a threshold costs the penalty for each character
// over it. Words of kanji alone have a threshold and a penalty of their own.
//
// [DefaultPenalty] gives the values of the library, and
// [DecomposeModeWithPenalty] makes a mode of a penalty.
type Penalty struct {
	// KanjiPenaltyLengthThreshold is the number of characters over which
	// a word of kanji alone is penalized.
	KanjiPenaltyLengthThreshold int
	// KanjiPenaltyLengthPenalty is the cost of each character of such a
	// word over the threshold.
	KanjiPenaltyLengthPenalty int32
	// OtherPenaltyLengthThreshold is the number of characters over which
	// a word that is not of kanji alone is penalized.
	OtherPenaltyLengthThreshold int
	// OtherPenaltyLengthPenalty is the cost of each character of such a
	// word over the threshold.
	OtherPenaltyLengthPenalty int32
}

// DefaultPenalty returns the penalty the decompose mode has when none is
// given: the values of the library.
func DefaultPenalty() (Penalty, error) {
	if err := checkLibrary(); err != nil {
		return Penalty{}, err
	}
	ptr := C.lindera_penalty_new()
	if ptr == nil {
		return Penalty{}, errNoObject("penalty")
	}
	defer C.lindera_penalty_free(ptr)
	return penaltyOf(ptr), nil
}

// penaltyOf reads the values of a penalty of the library.
func penaltyOf(ptr *C.LinderaPenalty) Penalty {
	return Penalty{
		KanjiPenaltyLengthThreshold: int(C.lindera_penalty_kanji_penalty_length_threshold(ptr)),
		KanjiPenaltyLengthPenalty:   int32(C.lindera_penalty_kanji_penalty_length_penalty(ptr)),
		OtherPenaltyLengthThreshold: int(C.lindera_penalty_other_penalty_length_threshold(ptr)),
		OtherPenaltyLengthPenalty:   int32(C.lindera_penalty_other_penalty_length_penalty(ptr)),
	}
}

// handle makes the penalty of the library with the values of p, which the
// caller frees (lindera_penalty_free).
func (p Penalty) handle() (*C.LinderaPenalty, error) {
	if p.KanjiPenaltyLengthThreshold < 0 || p.OtherPenaltyLengthThreshold < 0 {
		return nil, invalidArgument("a threshold of the penalty is negative", nil)
	}
	ptr := C.lindera_penalty_new()
	// A function that sets a value fails for no penalty, so the first one
	// reports a library that gave none.
	var cerr *C.LinderaError
	status := C.lindera_penalty_set_kanji_penalty_length_threshold(ptr, C.size_t(p.KanjiPenaltyLengthThreshold), &cerr)
	if status == C.LINDERA_STATUS_OK {
		status = C.lindera_penalty_set_kanji_penalty_length_penalty(ptr, C.int32_t(p.KanjiPenaltyLengthPenalty), &cerr)
	}
	if status == C.LINDERA_STATUS_OK {
		status = C.lindera_penalty_set_other_penalty_length_threshold(ptr, C.size_t(p.OtherPenaltyLengthThreshold), &cerr)
	}
	if status == C.LINDERA_STATUS_OK {
		status = C.lindera_penalty_set_other_penalty_length_penalty(ptr, C.int32_t(p.OtherPenaltyLengthPenalty), &cerr)
	}
	if err := takeError(status, cerr); err != nil {
		C.lindera_penalty_free(ptr)
		return nil, err
	}
	return ptr, nil
}

// Mode is the mode of a tokenizer: the normal mode, or the decompose mode,
// which prefers the shorter words a long word is made of, with its penalty.
//
// A Mode is a value, which does not change and holds nothing of the
// library. The zero value is the normal mode. [NormalMode], [DecomposeMode],
// [DecomposeModeWithPenalty] and [ParseMode] give one; Equal compares two
// (== tells the mode of the default penalty from a mode that was made with
// the same values).
type Mode struct {
	// decompose says that the mode is the decompose mode.
	decompose bool
	// custom says that the decompose mode has the penalty below, and not
	// the default of the library.
	custom  bool
	penalty Penalty
}

// NormalMode returns the normal mode: the words of the dictionary as they
// are.
func NormalMode() Mode {
	return Mode{}
}

// DecomposeMode returns the decompose mode with the default penalty.
func DecomposeMode() Mode {
	return Mode{decompose: true}
}

// DecomposeModeWithPenalty returns the decompose mode with a penalty. A
// penalty that is not valid (a negative threshold) is reported where the
// mode is used: by [NewTokenizer], and by the builder the mode is set on.
func DecomposeModeWithPenalty(penalty Penalty) Mode {
	return Mode{decompose: true, custom: true, penalty: penalty}
}

// ParseMode returns the mode a name stands for: "normal", or "decompose"
// (with the default penalty). It fails with an error of the kind
// [KindInvalidArgument] for another name.
func ParseMode(name string) (Mode, error) {
	if err := checkLibrary(); err != nil {
		return Mode{}, err
	}
	var out *C.LinderaMode
	var cerr *C.LinderaError
	p, n := textArg(name)
	status := C.lindera_mode_from_str(p, n, &out, &cerr)
	runtime.KeepAlive(name)
	if err := takeError(status, cerr); err != nil {
		return Mode{}, err
	}
	defer C.lindera_mode_free(out)
	switch {
	case bool(C.lindera_mode_is_normal(out)):
		return NormalMode(), nil
	case bool(C.lindera_mode_is_decompose(out)):
		return DecomposeMode(), nil
	}
	return Mode{}, &Error{Kind: KindRuntime, Message: "the library made a mode the package does not know for the name " + name}
}

// use runs a call of the library with the mode of the library the value
// stands for, which it makes for the call and frees after it.
func (m Mode) use(call func(ptr *C.LinderaMode) error) error {
	ptr, err := m.handle()
	if err != nil {
		return err
	}
	defer C.lindera_mode_free(ptr)
	return call(ptr)
}

// handle makes the mode of the library, which the caller frees
// (lindera_mode_free).
func (m Mode) handle() (*C.LinderaMode, error) {
	var ptr *C.LinderaMode
	switch {
	case !m.decompose:
		ptr = C.lindera_mode_normal()
	case !m.custom:
		ptr = C.lindera_mode_decompose(nil)
	default:
		penalty, err := m.penalty.handle()
		if err != nil {
			return nil, err
		}
		ptr = C.lindera_mode_decompose(penalty)
		C.lindera_penalty_free(penalty)
	}
	if ptr == nil {
		// No mode is the normal mode for a tokenizer, which would
		// then tokenize in another mode than the one that was asked.
		return nil, errNoObject("mode")
	}
	return ptr, nil
}

// String returns the name the library gives the mode: "normal" or
// "decompose".
func (m Mode) String() string {
	var ptr *C.LinderaMode
	if m.decompose {
		ptr = C.lindera_mode_decompose(nil)
	} else {
		ptr = C.lindera_mode_normal()
	}
	defer C.lindera_mode_free(ptr)
	return C.GoString(C.lindera_mode_name(ptr))
}

// IsNormal reports whether the mode is the normal mode.
func (m Mode) IsNormal() bool {
	return !m.decompose
}

// IsDecompose reports whether the mode is the decompose mode.
func (m Mode) IsDecompose() bool {
	return m.decompose
}

// Penalty returns the penalty of a decompose mode: the one it was made
// with, or the default of the library. The second value is false for the
// normal mode, which has none.
func (m Mode) Penalty() (Penalty, bool) {
	if !m.decompose {
		return Penalty{}, false
	}
	if m.custom {
		return m.penalty, true
	}
	mode := C.lindera_mode_decompose(nil)
	defer C.lindera_mode_free(mode)
	penalty := C.lindera_mode_penalty(mode)
	if penalty == nil {
		return Penalty{}, false
	}
	defer C.lindera_penalty_free(penalty)
	return penaltyOf(penalty), true
}

// Equal reports whether two modes are the same: both normal, or both
// decompose with the same penalty. A mode whose penalty is not valid equals
// none.
func (m Mode) Equal(other Mode) bool {
	equal := false
	// An error is a mode that cannot be made, which equals none.
	_ = m.use(func(a *C.LinderaMode) error {
		return other.use(func(b *C.LinderaMode) error {
			equal = bool(C.lindera_mode_equals(a, b))
			return nil
		})
	})
	return equal
}

// errNoObject is the error of a function of the library that gave no
// object: one that returns its object, and no status, returns none when the
// library panics.
func errNoObject(what string) error {
	return &Error{Kind: KindPanic, Message: "the library gave no " + what}
}
