/* The layout of the structs of the header, which is part of the binary
 * interface: a program in another language (Go, C#) reads these structs by
 * their offsets. Compiled as C11, for _Static_assert, and not run. The Rust
 * sources assert the same sizes (lindera-c/src/result.rs).
 *
 * A change here goes with a new LINDERA_ABI_VERSION. */

#include <stddef.h>

#include "lindera.h"

#if UINTPTR_MAX == 0xffffffffffffffffu

_Static_assert(sizeof(LinderaStr) == 16, "LinderaStr");
_Static_assert(offsetof(LinderaStr, ptr) == 0, "LinderaStr.ptr");
_Static_assert(offsetof(LinderaStr, len) == 8, "LinderaStr.len");

_Static_assert(sizeof(LinderaTokenDependency) == 24, "LinderaTokenDependency");
_Static_assert(offsetof(LinderaTokenDependency, score) == 0, "LinderaTokenDependency.score");
_Static_assert(offsetof(LinderaTokenDependency, sentence) == 8, "LinderaTokenDependency.sentence");
_Static_assert(offsetof(LinderaTokenDependency, bunsetsu) == 12, "LinderaTokenDependency.bunsetsu");
_Static_assert(offsetof(LinderaTokenDependency, head) == 16, "LinderaTokenDependency.head");
_Static_assert(offsetof(LinderaTokenDependency, role) == 20, "LinderaTokenDependency.role");

_Static_assert(sizeof(LinderaToken) == 72, "LinderaToken");
_Static_assert(offsetof(LinderaToken, surface) == 0, "LinderaToken.surface");
_Static_assert(offsetof(LinderaToken, byte_start) == 16, "LinderaToken.byte_start");
_Static_assert(offsetof(LinderaToken, byte_end) == 24, "LinderaToken.byte_end");
_Static_assert(offsetof(LinderaToken, position) == 32, "LinderaToken.position");
_Static_assert(offsetof(LinderaToken, details) == 40, "LinderaToken.details");
_Static_assert(offsetof(LinderaToken, details_len) == 48, "LinderaToken.details_len");
_Static_assert(offsetof(LinderaToken, dependency) == 56, "LinderaToken.dependency");
_Static_assert(offsetof(LinderaToken, word_id) == 64, "LinderaToken.word_id");
_Static_assert(offsetof(LinderaToken, flags) == 68, "LinderaToken.flags");

_Static_assert(sizeof(LinderaTokens) == 32, "LinderaTokens");
_Static_assert(offsetof(LinderaTokens, tokens) == 0, "LinderaTokens.tokens");
_Static_assert(offsetof(LinderaTokens, len) == 8, "LinderaTokens.len");
_Static_assert(offsetof(LinderaTokens, arena) == 16, "LinderaTokens.arena");

#endif

/* The constants a program in another language copies. */
_Static_assert(sizeof(LinderaStatus) == 4, "LinderaStatus");
_Static_assert(sizeof(LinderaBunsetsuRole) == 4, "LinderaBunsetsuRole");
_Static_assert(LINDERA_STATUS_OK == 0 && LINDERA_STATUS_PANIC == 8, "the statuses");
_Static_assert(LINDERA_NO_HEAD == 0xffffffffu, "LINDERA_NO_HEAD");
_Static_assert(LINDERA_TOKEN_FLAG_UNKNOWN == 1, "LINDERA_TOKEN_FLAG_UNKNOWN");

/* Something for the object file to hold: ISO C forbids an empty unit. */
extern const unsigned int lindera_layout_abi;
const unsigned int lindera_layout_abi = LINDERA_ABI_VERSION;
