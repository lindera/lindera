package lindera

/*
#include <stdint.h>

#include "lindera.h"

// The version of Lindera this package belongs to, which
// scripts/bump-up-version.sh writes. The functions the package calls are
// those of the C API of this version.
#define LINDERA_GO_VERSION_MAJOR 7
#define LINDERA_GO_VERSION_MINOR 3
#define LINDERA_GO_VERSION_PATCH 0

#if LINDERA_ABI_VERSION != 1
#error "lindera-go: lindera.h is of another interface (LINDERA_ABI_VERSION) than this version of the module was written for. Install the C library of the release of Lindera with the version of the module (lindera-c-<target>-<version>.zip)."
#endif
#if LINDERA_VERSION_MAJOR != LINDERA_GO_VERSION_MAJOR || \
    LINDERA_VERSION_MINOR * 100 + LINDERA_VERSION_PATCH < \
        LINDERA_GO_VERSION_MINOR * 100 + LINDERA_GO_VERSION_PATCH
#error "lindera-go: lindera.h is of another version of Lindera than this version of the module needs. Install the C library of the release of Lindera with the version of the module (lindera-c-<target>-<version>.zip)."
#endif
*/
import "C"

import (
	"fmt"
	"sync"
	"unsafe"
)

// noCopy makes `go vet` report a copy of a struct that holds an object of the
// library: a copy would free the object twice, or use it after it is freed.
type noCopy struct{}

func (*noCopy) Lock()   {}
func (*noCopy) Unlock() {}

// textArg is the pointer and the length of a Go string, as a C function takes
// text: the bytes are not copied. The pointer is for the call it is passed
// to, and the caller keeps the string alive until the call returns
// (runtime.KeepAlive).
func textArg(s string) (*C.uint8_t, C.size_t) {
	if len(s) == 0 {
		return nil, 0
	}
	return (*C.uint8_t)(unsafe.Pointer(unsafe.StringData(s))), C.size_t(len(s))
}

// goString copies a string the library lends. It is called while the object
// the string was read from is alive.
func goString(s C.LinderaStr) string {
	if s.ptr == nil || s.len == 0 {
		return ""
	}
	return string(unsafe.Slice((*byte)(unsafe.Pointer(s.ptr)), int(s.len)))
}

// goStrings copies strings the library lends. It is called while the object
// the strings were read from is alive.
func goStrings(strs C.LinderaStrs) []string {
	n := int(strs.len)
	if strs.ptr == nil || n == 0 {
		return nil
	}
	out := make([]string, n)
	for i, s := range unsafe.Slice(strs.ptr, n) {
		out[i] = goString(s)
	}
	return out
}

// checkLibrary reports, once, whether the library the program runs with is
// the one the package was compiled for: the header says which interface and
// which version that is. With the static library they are the same build;
// a shared library is found when the program starts, and can be another one.
var checkLibrary = sync.OnceValue(func() error {
	if got := uint32(C.lindera_abi_version()); got != C.LINDERA_ABI_VERSION {
		return fmt.Errorf("%w: its interface is %d, and the package was built for %d",
			ErrIncompatibleLibrary, got, uint32(C.LINDERA_ABI_VERSION))
	}
	built := uint32(C.LINDERA_VERSION_MAJOR*10000 + C.LINDERA_VERSION_MINOR*100 + C.LINDERA_VERSION_PATCH)
	if got := uint32(C.lindera_version_number()); got < built {
		return fmt.Errorf("%w: its version is %s, older than the header the package was built with (%d.%d.%d)",
			ErrIncompatibleLibrary, Version(),
			int(C.LINDERA_VERSION_MAJOR), int(C.LINDERA_VERSION_MINOR), int(C.LINDERA_VERSION_PATCH))
	}
	return nil
})
