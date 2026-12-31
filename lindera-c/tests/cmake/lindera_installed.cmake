# What the CMake projects that compile against an installed lindera-c share
# (the C tests in ../c, and the check of an archive of a release in
# ../archive): the directory it is installed in, the language standards and
# the warnings, the libraries as imported targets, and the checks of the
# header alone.
#
# Before it is included: `project()` with the languages C and CXX, and the
# cache variable LINDERA_PREFIX.
#
# It defines:
#   LINDERA_PREFIX, LINDERA_PC        the directory, and its pkg-config file
#   lindera_shared, lindera_static    the libraries
#   LINDERA_STATIC_NEEDS              what a program links beside the static
#                                     library
#   header_c99, header_cxx, layout    the checks of the header (object files
#                                     that are compiled and not linked)

set(LINDERA_PREFIX "" CACHE PATH "The directory lindera-c is installed in (`cargo cinstall --prefix`, or an extracted archive)")

if(NOT LINDERA_PREFIX)
    message(FATAL_ERROR "Set LINDERA_PREFIX to the directory lindera-c is installed in.")
endif()
set(LINDERA_HEADER "${LINDERA_PREFIX}/include/lindera.h")
set(LINDERA_PC "${LINDERA_PREFIX}/lib/pkgconfig/lindera.pc")
foreach(file IN ITEMS "${LINDERA_HEADER}" "${LINDERA_PC}")
    if(NOT EXISTS "${file}")
        message(FATAL_ERROR "${file} does not exist: install lindera-c with `cargo cinstall --prefix ${LINDERA_PREFIX} --libdir lib`.")
    endif()
endforeach()

# The header is C99, and C++ reads it too.
set(CMAKE_C_STANDARD 99)
set(CMAKE_C_STANDARD_REQUIRED ON)
set(CMAKE_C_EXTENSIONS OFF)
set(CMAKE_CXX_STANDARD 11)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

if(MSVC)
    # /utf-8: the sources have Japanese text in their string literals.
    add_compile_options(/W4 /WX /utf-8)
    # The functions of standard C that MSVC would replace with its own
    # (`fopen` with `fopen_s`) are no warning: the sources are portable C.
    add_compile_definitions(_CRT_SECURE_NO_WARNINGS)
else()
    add_compile_options(-pedantic -Wall -Wextra -Werror)
endif()

# ── The installed libraries ─────────────────────────────────────────────────

if(WIN32)
    set(LINDERA_SHARED "${LINDERA_PREFIX}/bin/lindera.dll")
    set(LINDERA_IMPORT "${LINDERA_PREFIX}/lib/lindera.dll.lib")
    set(LINDERA_STATIC "${LINDERA_PREFIX}/lib/lindera.lib")
elseif(APPLE)
    set(LINDERA_SHARED "${LINDERA_PREFIX}/lib/liblindera.dylib")
    set(LINDERA_STATIC "${LINDERA_PREFIX}/lib/liblindera.a")
else()
    set(LINDERA_SHARED "${LINDERA_PREFIX}/lib/liblindera.so")
    set(LINDERA_STATIC "${LINDERA_PREFIX}/lib/liblindera.a")
endif()
foreach(file IN ITEMS "${LINDERA_SHARED}" "${LINDERA_STATIC}" ${LINDERA_IMPORT})
    if(NOT EXISTS "${file}")
        message(FATAL_ERROR "${file} does not exist: cargo cinstall did not install it under the expected name.")
    endif()
endforeach()

add_library(lindera_shared SHARED IMPORTED)
set_target_properties(lindera_shared PROPERTIES IMPORTED_LOCATION "${LINDERA_SHARED}")
if(WIN32)
    set_target_properties(lindera_shared PROPERTIES IMPORTED_IMPLIB "${LINDERA_IMPORT}")
endif()
target_include_directories(lindera_shared INTERFACE "${LINDERA_PREFIX}/include")

# What a program that links the static library needs beside it is the
# `Libs.private` of the pkg-config file, which cargo-c writes from what rustc
# reports. Read here, and not through pkg-config, which Windows lacks.
file(STRINGS "${LINDERA_PC}" pc_private REGEX "^Libs\\.private:")
if(NOT pc_private)
    message(FATAL_ERROR "${LINDERA_PC} has no Libs.private line.")
endif()
string(REGEX REPLACE "^Libs\\.private:[ \t]*" "" pc_private "${pc_private}")
separate_arguments(pc_private UNIX_COMMAND "${pc_private}")
set(LINDERA_STATIC_NEEDS "")
set(pending_framework FALSE)
foreach(token IN LISTS pc_private)
    if(pending_framework)
        list(APPEND LINDERA_STATIC_NEEDS "-framework ${token}")
        set(pending_framework FALSE)
    elseif(token STREQUAL "-framework")
        set(pending_framework TRUE)
    elseif(token MATCHES "^-l(.+)$")
        # A plain name: CMake turns it into `-l<name>` or `<name>.lib`.
        list(APPEND LINDERA_STATIC_NEEDS "${CMAKE_MATCH_1}")
    else()
        list(APPEND LINDERA_STATIC_NEEDS "${token}")
    endif()
endforeach()
message(STATUS "The static library needs: ${LINDERA_STATIC_NEEDS}")

add_library(lindera_static STATIC IMPORTED)
set_target_properties(lindera_static PROPERTIES IMPORTED_LOCATION "${LINDERA_STATIC}")
target_include_directories(lindera_static INTERFACE "${LINDERA_PREFIX}/include")
target_link_libraries(lindera_static INTERFACE ${LINDERA_STATIC_NEEDS})

# ── The header alone ────────────────────────────────────────────────────────

# Compiled and not linked: the header must stand as C99 and as C++ with the
# warnings above as errors.
add_library(header_c99 OBJECT "${CMAKE_CURRENT_LIST_DIR}/../c/header_c99.c")
target_include_directories(header_c99 PRIVATE "${LINDERA_PREFIX}/include")
add_library(header_cxx OBJECT "${CMAKE_CURRENT_LIST_DIR}/../c/header_cxx.cpp")
target_include_directories(header_cxx PRIVATE "${LINDERA_PREFIX}/include")

# The sizes and the offsets of the structs, as static assertions (C11).
add_library(layout OBJECT "${CMAKE_CURRENT_LIST_DIR}/../c/layout.c")
set_target_properties(layout PROPERTIES C_STANDARD 11)
target_include_directories(layout PRIVATE "${LINDERA_PREFIX}/include")
