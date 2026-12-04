package lindera

// #include "lindera.h"
import "C"

import "errors"

// ErrorKind is the kind of a failure of the library.
type ErrorKind uint32

// The kinds of failures: the statuses of the C API.
const (
	// KindInvalidArgument is an argument the function cannot take, such as
	// text that is not UTF-8.
	KindInvalidArgument ErrorKind = C.LINDERA_STATUS_INVALID_ARGUMENT
	// KindDictionary is a dictionary that cannot be used.
	KindDictionary ErrorKind = C.LINDERA_STATUS_DICTIONARY
	// KindBuild is a dictionary that cannot be built.
	KindBuild ErrorKind = C.LINDERA_STATUS_BUILD
	// KindIO is a file or a directory that cannot be read or written.
	KindIO ErrorKind = C.LINDERA_STATUS_IO
	// KindParse is content that cannot be parsed.
	KindParse ErrorKind = C.LINDERA_STATUS_PARSE
	// KindValidation is a value that does not follow a schema.
	KindValidation ErrorKind = C.LINDERA_STATUS_VALIDATION
	// KindRuntime is any other failure while the library works.
	KindRuntime ErrorKind = C.LINDERA_STATUS_RUNTIME
	// KindPanic is a panic inside the library, which it caught.
	KindPanic ErrorKind = C.LINDERA_STATUS_PANIC
)

// String returns the name the library gives the kind, such as "io".
func (k ErrorKind) String() string {
	return C.GoString(C.lindera_status_name(C.LinderaStatus(k)))
}

// Error is a failure of the library, or an argument the package refused
// before it called the library.
type Error struct {
	// Kind is the kind of the failure.
	Kind ErrorKind
	// Message says what failed.
	Message string
	// cause is the error of Go behind an argument the package refused.
	cause error
}

// Error returns the kind and the message.
func (e *Error) Error() string {
	if e.Message == "" {
		return "lindera: " + e.Kind.String()
	}
	return "lindera: " + e.Kind.String() + ": " + e.Message
}

// Is reports whether target is the error of the kind of e, so that
// errors.Is(err, ErrIO) tells an error of the kind KindIO.
func (e *Error) Is(target error) bool {
	return target == kindError(e.Kind)
}

// Unwrap returns the error of Go behind an argument the package refused, or
// nil.
func (e *Error) Unwrap() error {
	return e.cause
}

// The errors to compare with errors.Is: one for each kind of failure.
var (
	ErrInvalidArgument = errors.New("lindera: invalid argument")
	ErrDictionary      = errors.New("lindera: dictionary error")
	ErrBuild           = errors.New("lindera: build error")
	ErrIO              = errors.New("lindera: I/O error")
	ErrParse           = errors.New("lindera: parse error")
	ErrValidation      = errors.New("lindera: validation error")
	ErrRuntime         = errors.New("lindera: runtime error")
	ErrPanic           = errors.New("lindera: panic in the library")
)

// ErrClosed is the error of a call on an object after its Close.
var ErrClosed = errors.New("lindera: the object is closed")

// ErrIncompatibleLibrary is the error of every call when the library the
// program runs with is not the one the package was built for: a shared
// library of another version of Lindera.
var ErrIncompatibleLibrary = errors.New("lindera: the library is not the one the package was built for")

// kindError returns the error errors.Is compares with for a kind, or nil for
// a kind the package does not know.
func kindError(kind ErrorKind) error {
	switch kind {
	case KindInvalidArgument:
		return ErrInvalidArgument
	case KindDictionary:
		return ErrDictionary
	case KindBuild:
		return ErrBuild
	case KindIO:
		return ErrIO
	case KindParse:
		return ErrParse
	case KindValidation:
		return ErrValidation
	case KindRuntime:
		return ErrRuntime
	case KindPanic:
		return ErrPanic
	}
	return nil
}

// takeError makes the error of a status, with the message of the error
// object the function stored, which it frees. It returns nil for the status
// of a success.
func takeError(status C.LinderaStatus, cerr *C.LinderaError) error {
	if status == C.LINDERA_STATUS_OK {
		return nil
	}
	e := &Error{Kind: ErrorKind(status)}
	if cerr != nil {
		e.Message = goString(C.lindera_error_message(cerr))
		C.lindera_error_free(cerr)
	}
	return e
}

// invalidArgument makes the error of an argument the package refuses itself.
func invalidArgument(message string, cause error) error {
	return &Error{Kind: KindInvalidArgument, Message: message, cause: cause}
}
