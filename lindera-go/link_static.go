//go:build (linux || darwin) && !lindera_dynamic && !lindera_flags

package lindera

// The default on Linux and macOS: the static library, which pkg-config finds
// through lindera-static.pc of the archive of the C library. The program
// that is built runs without the shared library.

// #cgo pkg-config: lindera-static
import "C"
