package lindera

// #include "lindera.h"
import "C"

import "runtime"

// ModuleVersion is the version of this module, which is the version of
// Lindera it belongs to. The C library the package is built with has this
// version, or a later one of the same major version.
const ModuleVersion = "7.3.0"

// Version returns the version of the library the program runs with, as
// "<major>.<minor>.<patch>".
func Version() string {
	return C.GoString(C.lindera_version())
}

// HasFeature reports whether the library was built with a feature: "train",
// "dependency", "embed-<dictionary>" (for example "embed-ipadic") or
// "embed-dependency-<dictionary>". It is false for a name that is no
// feature.
//
// The library has the same functions in every build; one that needs a
// feature the build lacks fails with an error of the kind [KindRuntime].
func HasFeature(name string) bool {
	p, n := textArg(name)
	has := bool(C.lindera_has_feature(p, n))
	runtime.KeepAlive(name)
	return has
}
