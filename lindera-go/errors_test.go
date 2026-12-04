package lindera

import (
	"errors"
	"fmt"
	"testing"
)

// Each kind has an error errors.Is tells it by, and no other kind is told
// by it.
func TestErrorsOfTheKinds(t *testing.T) {
	kinds := []struct {
		kind ErrorKind
		is   error
		name string
	}{
		{KindInvalidArgument, ErrInvalidArgument, "invalid_argument"},
		{KindDictionary, ErrDictionary, "dictionary"},
		{KindBuild, ErrBuild, "build"},
		{KindIO, ErrIO, "io"},
		{KindParse, ErrParse, "parse"},
		{KindValidation, ErrValidation, "validation"},
		{KindRuntime, ErrRuntime, "runtime"},
		{KindPanic, ErrPanic, "panic"},
	}
	for i, want := range kinds {
		if got := want.kind.String(); got != want.name {
			t.Errorf("the name of the kind %d is %q, want %q", want.kind, got, want.name)
		}
		// The numbers are those of the header: 1 to 8.
		if int(want.kind) != i+1 {
			t.Errorf("the kind %s is %d, want %d", want.name, want.kind, i+1)
		}
		err := fmt.Errorf("wrapped: %w", &Error{Kind: want.kind, Message: "a message"})
		for _, other := range kinds {
			if got := errors.Is(err, other.is); got != (other.kind == want.kind) {
				t.Errorf("errors.Is(an error of the kind %s, the error of the kind %s) = %v", want.name, other.name, got)
			}
		}
		if errors.Is(err, ErrClosed) || errors.Is(err, ErrIncompatibleLibrary) {
			t.Errorf("an error of the kind %s is ErrClosed or ErrIncompatibleLibrary", want.name)
		}
		var e *Error
		if !errors.As(err, &e) || e.Kind != want.kind || e.Message != "a message" {
			t.Errorf("errors.As gives %#v", e)
		}
		if got, wantText := e.Error(), "lindera: "+want.name+": a message"; got != wantText {
			t.Errorf("Error() = %q, want %q", got, wantText)
		}
	}
	// An error without a message is the kind alone, and an error of a kind
	// the package does not know is told by no error.
	if got := (&Error{Kind: KindIO}).Error(); got != "lindera: io" {
		t.Errorf("Error() = %q", got)
	}
	unknown := &Error{Kind: 99, Message: "x"}
	for _, other := range kinds {
		if errors.Is(unknown, other.is) {
			t.Errorf("an error of an unknown kind is the error of the kind %s", other.name)
		}
	}
	if errors.Is(unknown, nil) {
		t.Errorf("an error of an unknown kind is nil")
	}
}

// An error of the library has its kind and its message.
func TestErrorOfTheLibrary(t *testing.T) {
	dictionary, err := LoadDictionary("/no/such/dictionary")
	if dictionary != nil {
		t.Fatalf("a dictionary was loaded from a path that is not there")
	}
	if !errors.Is(err, ErrIO) || errors.Is(err, ErrInvalidArgument) {
		t.Fatalf("err = %v, want an I/O error", err)
	}
	var e *Error
	if !errors.As(err, &e) || e.Kind != KindIO || e.Message == "" || e.Unwrap() != nil {
		t.Errorf("err = %#v", err)
	}
}

// A panic inside the library is an error, and the library works after it.
func TestPanicOfTheLibraryIsAnError(t *testing.T) {
	err := testPanic(t)
	if !errors.Is(err, ErrPanic) {
		t.Fatalf("err = %v, want a panic", err)
	}
	var e *Error
	if !errors.As(err, &e) || e.Kind != KindPanic || e.Message == "" {
		t.Errorf("err = %#v", err)
	}
	if Version() == "" {
		t.Errorf("the library gives no version after a panic")
	}
}
