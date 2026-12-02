// The header alone, as C++: it must compile with the warnings of the tests as
// errors, and declare its functions as C functions.

#include "lindera.h"

extern const unsigned int lindera_header_cxx_abi;
const unsigned int lindera_header_cxx_abi = LINDERA_ABI_VERSION;

// Taking the address needs the declaration, and no definition.
extern uint32_t (*const lindera_header_cxx_function)(void);
uint32_t (*const lindera_header_cxx_function)(void) = &lindera_abi_version;
