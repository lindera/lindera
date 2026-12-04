//go:build (linux || darwin) && lindera_dynamic && !lindera_flags

package lindera

// With the build tag lindera_dynamic: the shared library, which pkg-config
// finds through lindera.pc. The program that is built needs the shared
// library where the loader looks for it when it starts.

// #cgo pkg-config: lindera
import "C"
