# The C tests of lindera-c. They are compiled against what `cargo cinstall`
# installed (the header, the shared library, the static library and the
# pkg-config file), under the names a user gets, and each test runs once with
# the shared library and once with the static one.
#
# scripts/test_lindera_c.sh installs the library and runs this project:
#
#     cmake -S lindera-c/tests/c -B <build> -DLINDERA_PREFIX=<prefix> -DCMAKE_BUILD_TYPE=Release
#     cmake --build <build> --config Release
#     ctest --test-dir <build> -C Release --output-on-failure
cmake_minimum_required(VERSION 3.22)
project(lindera_c_tests LANGUAGES C CXX)

set(LINDERA_PREFIX "" CACHE PATH "The directory `cargo cinstall --prefix` installed lindera-c into")
option(LINDERA_SANITIZE "Compile the tests with AddressSanitizer and UndefinedBehaviorSanitizer" OFF)
option(LINDERA_VALGRIND "Run the tests under Valgrind (memcheck)" OFF)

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

# The model of the tests of the token filter japanese_dependency.
get_filename_component(LINDERA_TEST_MODEL
    "${CMAKE_CURRENT_SOURCE_DIR}/../../../resources/dependency/test_model_ipadic.bin" ABSOLUTE)
if(NOT EXISTS "${LINDERA_TEST_MODEL}")
    message(FATAL_ERROR "${LINDERA_TEST_MODEL} does not exist.")
endif()

# The user dictionary of the tests of the other bindings.
get_filename_component(LINDERA_TEST_USER_DICTIONARY
    "${CMAKE_CURRENT_SOURCE_DIR}/../../../resources/user_dict/ipadic_simple_userdic.csv" ABSOLUTE)
if(NOT EXISTS "${LINDERA_TEST_USER_DICTIONARY}")
    message(FATAL_ERROR "${LINDERA_TEST_USER_DICTIONARY} does not exist.")
endif()

# The source of a small dictionary, which the tests build, and a metadata
# that ships left-space penalty rules.
get_filename_component(LINDERA_TEST_FIXTURE
    "${CMAKE_CURRENT_SOURCE_DIR}/../../../resources/connection_id_mapping" ABSOLUTE)
get_filename_component(LINDERA_TEST_KO_DIC_METADATA
    "${CMAKE_CURRENT_SOURCE_DIR}/../../../lindera-ko-dic/metadata.json" ABSOLUTE)
foreach(file IN ITEMS "${LINDERA_TEST_FIXTURE}/metadata.json" "${LINDERA_TEST_KO_DIC_METADATA}")
    if(NOT EXISTS "${file}")
        message(FATAL_ERROR "${file} does not exist.")
    endif()
endforeach()

# The files of a small training: a seed lexicon, a corpus, the definitions and
# a metadata.
get_filename_component(LINDERA_TEST_TRAINING
    "${CMAKE_CURRENT_SOURCE_DIR}/../../../resources/training" ABSOLUTE)
if(NOT EXISTS "${LINDERA_TEST_TRAINING}/corpus.txt")
    message(FATAL_ERROR "${LINDERA_TEST_TRAINING}/corpus.txt does not exist.")
endif()

# test_threads.c starts threads (pthread, or the threads of Windows).
find_package(Threads REQUIRED)

enable_testing()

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
else()
    add_compile_options(-pedantic -Wall -Wextra -Werror)
endif()

if(LINDERA_SANITIZE)
    if(MSVC)
        message(FATAL_ERROR "LINDERA_SANITIZE is for GCC and Clang.")
    endif()
    add_compile_options(-fsanitize=address,undefined -fno-omit-frame-pointer -g)
    add_link_options(-fsanitize=address,undefined)
endif()

# Under Valgrind a test fails on an invalid read or write, on a use of memory
# that was not set, and on a block that is lost for good (what is still
# reachable when the program ends, as the buffers of the Rust runtime are, is
# not an error).
if(LINDERA_VALGRIND)
    if(LINDERA_SANITIZE)
        message(FATAL_ERROR "LINDERA_VALGRIND and LINDERA_SANITIZE do not go together.")
    endif()
    find_program(LINDERA_VALGRIND_EXECUTABLE valgrind REQUIRED)
    set(LINDERA_TEST_LAUNCHER "${LINDERA_VALGRIND_EXECUTABLE}" --error-exitcode=99 --leak-check=full
        --errors-for-leak-kinds=definite,indirect --show-leak-kinds=definite,indirect)
else()
    set(LINDERA_TEST_LAUNCHER "")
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
add_library(header_c99 OBJECT header_c99.c)
target_include_directories(header_c99 PRIVATE "${LINDERA_PREFIX}/include")
add_library(header_cxx OBJECT header_cxx.cpp)
target_include_directories(header_cxx PRIVATE "${LINDERA_PREFIX}/include")

# The sizes and the offsets of the structs, as static assertions (C11).
add_library(layout OBJECT layout.c)
set_target_properties(layout PROPERTIES C_STANDARD 11)
target_include_directories(layout PRIVATE "${LINDERA_PREFIX}/include")

# ── The tests ───────────────────────────────────────────────────────────────

# Adds the test `<variant>.<name>` for the shared and for the static library,
# from the source `test_<name>.c`.
function(lindera_add_test name)
    foreach(variant IN ITEMS shared static)
        set(target "${name}_${variant}")
        add_executable(${target} "test_${name}.c")
        target_link_libraries(${target} PRIVATE lindera_${variant} Threads::Threads)
        # What a test builds goes into a directory of its own, so that the
        # two variants of a test do not write the same files.
        set(output "${CMAKE_CURRENT_BINARY_DIR}/output/${target}")
        file(MAKE_DIRECTORY "${output}")
        target_compile_definitions(${target} PRIVATE
            "LINDERA_TEST_MODEL=\"${LINDERA_TEST_MODEL}\""
            "LINDERA_TEST_USER_DICTIONARY=\"${LINDERA_TEST_USER_DICTIONARY}\""
            "LINDERA_TEST_FIXTURE=\"${LINDERA_TEST_FIXTURE}\""
            "LINDERA_TEST_KO_DIC_METADATA=\"${LINDERA_TEST_KO_DIC_METADATA}\""
            "LINDERA_TEST_TRAINING=\"${LINDERA_TEST_TRAINING}\""
            "LINDERA_TEST_OUTPUT=\"${output}\"")
        add_test(NAME "${variant}.${name}" COMMAND ${LINDERA_TEST_LAUNCHER} $<TARGET_FILE:${target}>)
        if(WIN32 AND variant STREQUAL "shared")
            # Windows finds a DLL through PATH.
            set_tests_properties("${variant}.${name}" PROPERTIES
                ENVIRONMENT_MODIFICATION "PATH=path_list_prepend:${LINDERA_PREFIX}/bin")
        endif()
        if(LINDERA_SANITIZE)
            set_tests_properties("${variant}.${name}" PROPERTIES
                ENVIRONMENT "ASAN_OPTIONS=detect_leaks=1;UBSAN_OPTIONS=halt_on_error=1")
        endif()
    endforeach()
endfunction()

lindera_add_test(basics)
lindera_add_test(tokenize)
lindera_add_test(modes)
lindera_add_test(forms)
lindera_add_test(pipeline)
lindera_add_test(metadata)
lindera_add_test(build)
lindera_add_test(training)
lindera_add_test(dependency)
lindera_add_test(threads)

# ── The example ─────────────────────────────────────────────────────────────

# lindera-c/examples/tokenize.c is the program of the README and of the
# documentation: it must compile with the warnings above and run to its end
# with the embedded dictionary (example.tokenize, by its exit code). What it
# prints is compared too (example.tokenize.output), except on Windows: the
# output is Japanese text, which CTest on Windows does not match byte for
# byte. They are two tests because CTest does not look at the exit code of a
# test whose output it compares.
add_executable(example_tokenize ../../examples/tokenize.c)
target_link_libraries(example_tokenize PRIVATE lindera_shared)
add_test(NAME example.tokenize
    COMMAND ${LINDERA_TEST_LAUNCHER} $<TARGET_FILE:example_tokenize> embedded://ipadic)
if(WIN32)
    set_tests_properties(example.tokenize PROPERTIES
        ENVIRONMENT_MODIFICATION "PATH=path_list_prepend:${LINDERA_PREFIX}/bin")
else()
    add_test(NAME example.tokenize.output COMMAND example_tokenize embedded://ipadic)
    set_tests_properties(example.tokenize.output PROPERTIES PASS_REGULAR_EXPRESSION
        "関西国際空港\t名詞,固有名詞,組織,[*],[*],[*],関西国際空港,カンサイコクサイクウコウ,カンサイコクサイクーコー\n限定\t名詞,サ変接続,[*],[*],[*],[*],限定,ゲンテイ,ゲンテイ\nトートバッグ\t名詞,一般,[*],[*],[*],[*],[*],[*],[*]\nEOS\n")
endif()
if(LINDERA_SANITIZE)
    set_tests_properties(example.tokenize PROPERTIES
        ENVIRONMENT "ASAN_OPTIONS=detect_leaks=1;UBSAN_OPTIONS=halt_on_error=1")
endif()

# lindera-c/examples/build_dictionary.c is the program of the page of the
# documentation on dictionaries: it builds the dictionary of the fixture,
# loads it and tokenizes with it. As for the other example, its exit code and
# what it prints are two tests, each with a directory of its own to build
# into.
add_executable(example_build_dictionary ../../examples/build_dictionary.c)
target_link_libraries(example_build_dictionary PRIVATE lindera_shared)
set(example_output "${CMAKE_CURRENT_BINARY_DIR}/output/example_build_dictionary")
file(MAKE_DIRECTORY "${example_output}")
add_test(NAME example.build_dictionary
    COMMAND ${LINDERA_TEST_LAUNCHER} $<TARGET_FILE:example_build_dictionary>
        "${LINDERA_TEST_FIXTURE}/source" "${LINDERA_TEST_FIXTURE}/metadata.json" "${example_output}/checked")
if(WIN32)
    set_tests_properties(example.build_dictionary PROPERTIES
        ENVIRONMENT_MODIFICATION "PATH=path_list_prepend:${LINDERA_PREFIX}/bin")
else()
    add_test(NAME example.build_dictionary.output
        COMMAND example_build_dictionary
            "${LINDERA_TEST_FIXTURE}/source" "${LINDERA_TEST_FIXTURE}/metadata.json" "${example_output}/printed")
    set_tests_properties(example.build_dictionary.output PROPERTIES PASS_REGULAR_EXPRESSION
        "connection_id_mapping: surface left_context_id right_context_id cost part_of_speech part_of_speech_subcategory_1 part_of_speech_subcategory_2 part_of_speech_subcategory_3 conjugation_type conjugation_form base_form reading pronunciation\n東京\t名詞,固有名詞,地域,一般,[*],[*],東京,トウキョウ,トウキョウ\n都\t名詞,一般,[*],[*],[*],[*],[*],[*],[*]\nEOS\n")
endif()
if(LINDERA_SANITIZE)
    set_tests_properties(example.build_dictionary PROPERTIES
        ENVIRONMENT "ASAN_OPTIONS=detect_leaks=1;UBSAN_OPTIONS=halt_on_error=1")
endif()

# lindera-c/examples/train_dictionary.c is the program of the page of the
# documentation on training: it trains a model from the files of
# resources/training, exports the source files of a dictionary, builds the
# dictionary and tokenizes with it. Its exit code and what it prints are two
# tests, as for the other examples. The library writes the progress of the
# training before the tokens, which are the end of the output.
add_executable(example_train_dictionary ../../examples/train_dictionary.c)
target_link_libraries(example_train_dictionary PRIVATE lindera_shared)
set(example_output "${CMAKE_CURRENT_BINARY_DIR}/output/example_train_dictionary")
file(MAKE_DIRECTORY "${example_output}")
add_test(NAME example.train_dictionary
    COMMAND ${LINDERA_TEST_LAUNCHER} $<TARGET_FILE:example_train_dictionary>
        "${LINDERA_TEST_TRAINING}" "${example_output}/checked")
if(WIN32)
    set_tests_properties(example.train_dictionary PROPERTIES
        ENVIRONMENT_MODIFICATION "PATH=path_list_prepend:${LINDERA_PREFIX}/bin")
else()
    add_test(NAME example.train_dictionary.output
        COMMAND example_train_dictionary "${LINDERA_TEST_TRAINING}" "${example_output}/printed")
    set_tests_properties(example.train_dictionary.output PROPERTIES PASS_REGULAR_EXPRESSION
        "これ\t名詞,代名詞,一般,[*],[*],[*],これ,コレ,コレ\nは\t助詞,係助詞,[*],[*],[*],[*],は,ハ,ワ\n外国\t名詞,一般,[*],[*],[*],[*],外国,ガイコク,ガイコク\n人\t名詞,接尾,一般,[*],[*],[*],人,ジン,ジン\n参政\t名詞,サ変接続,[*],[*],[*],[*],参政,サンセイ,サンセイ\n権\t名詞,接尾,一般,[*],[*],[*],権,ケン,ケン\nです\t助動詞,[*],[*],[*],特殊・デス,基本形,です,デス,デス\n。\t記号,句点,[*],[*],[*],[*],。,。,。\nEOS\n")
endif()
if(LINDERA_SANITIZE)
    set_tests_properties(example.train_dictionary PROPERTIES
        ENVIRONMENT "ASAN_OPTIONS=detect_leaks=1;UBSAN_OPTIONS=halt_on_error=1")
endif()

# lindera-c/examples/pipeline.c is the program of the page of the
# documentation on the text processing pipeline: it tokenizes through
# character filters and token filters, with the embedded dictionary. Its exit
# code and what it prints are two tests, as for the other examples.
add_executable(example_pipeline ../../examples/pipeline.c)
target_link_libraries(example_pipeline PRIVATE lindera_shared)
add_test(NAME example.pipeline
    COMMAND ${LINDERA_TEST_LAUNCHER} $<TARGET_FILE:example_pipeline> embedded://ipadic)
if(WIN32)
    set_tests_properties(example.pipeline PROPERTIES
        ENVIRONMENT_MODIFICATION "PATH=path_list_prepend:${LINDERA_PREFIX}/bin")
else()
    add_test(NAME example.pipeline.output COMMAND example_pipeline embedded://ipadic)
    set_tests_properties(example.pipeline.output PROPERTIES PASS_REGULAR_EXPRESSION
        "^lindera\t名詞,固有名詞,組織,[*],[*],[*],[*],[*],[*]\n形態素\t名詞,一般,[*],[*],[*],[*],形態素,ケイタイソ,ケイタイソ\n解析\t名詞,サ変接続,[*],[*],[*],[*],解析,カイセキ,カイセキ\n行う\t動詞,自立,[*],[*],五段・ワ行促音便,基本形,行う,オコナウ,オコナウ\nライブラリ\t名詞,一般,[*],[*],[*],[*],ライブラリ,ライブラリ,ライブラリ\nEOS\n")
endif()
if(LINDERA_SANITIZE)
    set_tests_properties(example.pipeline PROPERTIES
        ENVIRONMENT "ASAN_OPTIONS=detect_leaks=1;UBSAN_OPTIONS=halt_on_error=1")
endif()
