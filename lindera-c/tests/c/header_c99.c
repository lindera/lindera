/* The header alone, as C99: it must compile with the warnings of the tests as
 * errors, and without any other header before it. */

#include "lindera.h"

/* Something for the object file to hold: ISO C forbids an empty unit. */
extern const unsigned int lindera_header_c99_abi;
const unsigned int lindera_header_c99_abi = LINDERA_ABI_VERSION;
