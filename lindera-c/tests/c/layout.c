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

_Static_assert(sizeof(LinderaStrs) == 16, "LinderaStrs");
_Static_assert(offsetof(LinderaStrs, ptr) == 0, "LinderaStrs.ptr");
_Static_assert(offsetof(LinderaStrs, len) == 8, "LinderaStrs.len");

_Static_assert(sizeof(LinderaFile) == 32, "LinderaFile");
_Static_assert(offsetof(LinderaFile, name) == 0, "LinderaFile.name");
_Static_assert(offsetof(LinderaFile, content) == 16, "LinderaFile.content");
_Static_assert(offsetof(LinderaFile, content_len) == 24, "LinderaFile.content_len");

_Static_assert(sizeof(LinderaOffsetCorrection) == 24, "LinderaOffsetCorrection");
_Static_assert(offsetof(LinderaOffsetCorrection, offset) == 0, "LinderaOffsetCorrection.offset");
_Static_assert(offsetof(LinderaOffsetCorrection, start) == 8, "LinderaOffsetCorrection.start");
_Static_assert(offsetof(LinderaOffsetCorrection, end) == 16, "LinderaOffsetCorrection.end");

_Static_assert(sizeof(LinderaOffsetCorrections) == 16, "LinderaOffsetCorrections");
_Static_assert(offsetof(LinderaOffsetCorrections, corrections) == 0, "LinderaOffsetCorrections.corrections");
_Static_assert(offsetof(LinderaOffsetCorrections, len) == 8, "LinderaOffsetCorrections.len");

_Static_assert(sizeof(LinderaTokenDependency) == 24, "LinderaTokenDependency");
_Static_assert(offsetof(LinderaTokenDependency, score) == 0, "LinderaTokenDependency.score");
_Static_assert(offsetof(LinderaTokenDependency, sentence) == 8, "LinderaTokenDependency.sentence");
_Static_assert(offsetof(LinderaTokenDependency, bunsetsu) == 12, "LinderaTokenDependency.bunsetsu");
_Static_assert(offsetof(LinderaTokenDependency, head) == 16, "LinderaTokenDependency.head");
_Static_assert(offsetof(LinderaTokenDependency, role) == 20, "LinderaTokenDependency.role");

_Static_assert(sizeof(LinderaToken) == 80, "LinderaToken");
_Static_assert(offsetof(LinderaToken, surface) == 0, "LinderaToken.surface");
_Static_assert(offsetof(LinderaToken, byte_start) == 16, "LinderaToken.byte_start");
_Static_assert(offsetof(LinderaToken, byte_end) == 24, "LinderaToken.byte_end");
_Static_assert(offsetof(LinderaToken, position) == 32, "LinderaToken.position");
_Static_assert(offsetof(LinderaToken, position_length) == 40, "LinderaToken.position_length");
_Static_assert(offsetof(LinderaToken, details) == 48, "LinderaToken.details");
_Static_assert(offsetof(LinderaToken, details_len) == 56, "LinderaToken.details_len");
_Static_assert(offsetof(LinderaToken, dependency) == 64, "LinderaToken.dependency");
_Static_assert(offsetof(LinderaToken, word_id) == 72, "LinderaToken.word_id");
_Static_assert(offsetof(LinderaToken, flags) == 76, "LinderaToken.flags");

_Static_assert(sizeof(LinderaTokens) == 32, "LinderaTokens");
_Static_assert(offsetof(LinderaTokens, tokens) == 0, "LinderaTokens.tokens");
_Static_assert(offsetof(LinderaTokens, len) == 8, "LinderaTokens.len");
_Static_assert(offsetof(LinderaTokens, arena) == 16, "LinderaTokens.arena");

_Static_assert(sizeof(LinderaSurface) == 32, "LinderaSurface");
_Static_assert(offsetof(LinderaSurface, surface) == 0, "LinderaSurface.surface");
_Static_assert(offsetof(LinderaSurface, byte_start) == 16, "LinderaSurface.byte_start");
_Static_assert(offsetof(LinderaSurface, byte_end) == 24, "LinderaSurface.byte_end");

_Static_assert(sizeof(LinderaSurfaces) == 32, "LinderaSurfaces");
_Static_assert(offsetof(LinderaSurfaces, surfaces) == 0, "LinderaSurfaces.surfaces");
_Static_assert(offsetof(LinderaSurfaces, len) == 8, "LinderaSurfaces.len");
_Static_assert(offsetof(LinderaSurfaces, arena) == 16, "LinderaSurfaces.arena");

_Static_assert(sizeof(LinderaNbestResult) == 40, "LinderaNbestResult");
_Static_assert(offsetof(LinderaNbestResult, tokens) == 0, "LinderaNbestResult.tokens");
_Static_assert(offsetof(LinderaNbestResult, cost) == 32, "LinderaNbestResult.cost");

_Static_assert(sizeof(LinderaNbest) == 16, "LinderaNbest");
_Static_assert(offsetof(LinderaNbest, results) == 0, "LinderaNbest.results");
_Static_assert(offsetof(LinderaNbest, len) == 8, "LinderaNbest.len");

_Static_assert(sizeof(LinderaTokensBatch) == 16, "LinderaTokensBatch");
_Static_assert(offsetof(LinderaTokensBatch, texts) == 0, "LinderaTokensBatch.texts");
_Static_assert(offsetof(LinderaTokensBatch, len) == 8, "LinderaTokensBatch.len");

_Static_assert(sizeof(LinderaSurfacesBatch) == 16, "LinderaSurfacesBatch");
_Static_assert(offsetof(LinderaSurfacesBatch, texts) == 0, "LinderaSurfacesBatch.texts");
_Static_assert(offsetof(LinderaSurfacesBatch, len) == 8, "LinderaSurfacesBatch.len");

_Static_assert(sizeof(LinderaNbestBatch) == 16, "LinderaNbestBatch");
_Static_assert(offsetof(LinderaNbestBatch, texts) == 0, "LinderaNbestBatch.texts");
_Static_assert(offsetof(LinderaNbestBatch, len) == 8, "LinderaNbestBatch.len");

_Static_assert(sizeof(LinderaUtf16Range) == 16, "LinderaUtf16Range");
_Static_assert(offsetof(LinderaUtf16Range, start) == 0, "LinderaUtf16Range.start");
_Static_assert(offsetof(LinderaUtf16Range, end) == 8, "LinderaUtf16Range.end");

_Static_assert(sizeof(LinderaUtf16Tokens) == 40, "LinderaUtf16Tokens");
_Static_assert(offsetof(LinderaUtf16Tokens, tokens) == 0, "LinderaUtf16Tokens.tokens");
_Static_assert(offsetof(LinderaUtf16Tokens, ranges) == 32, "LinderaUtf16Tokens.ranges");

#endif

/* The width of the fields that are numbers. The offsets above do not show it
 * for the last field of a struct, which padding can follow: a `cost` of 32
 * bits would leave the size and every offset of LinderaNbestResult as they
 * are. */
#define FIELD_SIZE(type, field) sizeof(((type *)0)->field)

_Static_assert(FIELD_SIZE(LinderaTokenDependency, score) == 8, "LinderaTokenDependency.score");
_Static_assert(FIELD_SIZE(LinderaTokenDependency, sentence) == 4, "LinderaTokenDependency.sentence");
_Static_assert(FIELD_SIZE(LinderaTokenDependency, bunsetsu) == 4, "LinderaTokenDependency.bunsetsu");
_Static_assert(FIELD_SIZE(LinderaTokenDependency, head) == 4, "LinderaTokenDependency.head");
_Static_assert(FIELD_SIZE(LinderaTokenDependency, role) == 4, "LinderaTokenDependency.role");
_Static_assert(FIELD_SIZE(LinderaToken, word_id) == 4, "LinderaToken.word_id");
_Static_assert(FIELD_SIZE(LinderaToken, flags) == 4, "LinderaToken.flags");
_Static_assert(FIELD_SIZE(LinderaNbestResult, cost) == 8, "LinderaNbestResult.cost");

/* The constants a program in another language copies. */
_Static_assert(sizeof(LinderaStatus) == 4, "LinderaStatus");
_Static_assert(sizeof(LinderaBunsetsuRole) == 4, "LinderaBunsetsuRole");
_Static_assert(sizeof(LinderaFieldType) == 4, "LinderaFieldType");
_Static_assert(LINDERA_STATUS_OK == 0 && LINDERA_STATUS_PANIC == 8, "the statuses");
_Static_assert(LINDERA_FIELD_TYPE_SURFACE == 0 && LINDERA_FIELD_TYPE_LEFT_CONTEXT_ID == 1 &&
                   LINDERA_FIELD_TYPE_RIGHT_CONTEXT_ID == 2 && LINDERA_FIELD_TYPE_COST == 3 &&
                   LINDERA_FIELD_TYPE_CUSTOM == 4,
               "the field types");
_Static_assert(LINDERA_NO_HEAD == 0xffffffffu, "LINDERA_NO_HEAD");
_Static_assert(LINDERA_NO_OFFSET == SIZE_MAX, "LINDERA_NO_OFFSET");
_Static_assert(LINDERA_TOKEN_FLAG_UNKNOWN == 1, "LINDERA_TOKEN_FLAG_UNKNOWN");

/* Something for the object file to hold: ISO C forbids an empty unit. */
extern const unsigned int lindera_layout_abi;
const unsigned int lindera_layout_abi = LINDERA_ABI_VERSION;
