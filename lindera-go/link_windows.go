//go:build windows && !lindera_flags

package lindera

// On Windows: the DLL. CGO_CFLAGS has the include directory of the archive
// of the C library (-I<archive>/include) and CGO_LDFLAGS its bin directory
// (-L<archive>/bin), where lindera.dll is, which the program needs on PATH
// when it runs. The static library of the archive is for the MSVC toolchain,
// and the gcc that cgo uses cannot link it.

// #cgo LDFLAGS: -llindera
import "C"
