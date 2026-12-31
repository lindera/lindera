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

option(LINDERA_SANITIZE "Compile the tests with AddressSanitizer and UndefinedBehaviorSanitizer" OFF)
option(LINDERA_VALGRIND "Run the tests under Valgrind (memcheck)" OFF)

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

# A configuration file with a filter.
get_filename_component(LINDERA_TEST_CONFIG
    "${CMAKE_CURRENT_SOURCE_DIR}/../../../lindera-analysis/tests/fixtures/uppercase-config.yaml" ABSOLUTE)
if(NOT EXISTS "${LINDERA_TEST_CONFIG}")
    message(FATAL_ERROR "${LINDERA_TEST_CONFIG} does not exist.")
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

# The training data of the tests of the training of a dependency model.
get_filename_component(LINDERA_TEST_DEPENDENCY_TRAINING
    "${CMAKE_CURRENT_SOURCE_DIR}/../../../resources/dependency/training/train.lattice" ABSOLUTE)
if(NOT EXISTS "${LINDERA_TEST_DEPENDENCY_TRAINING}")
    message(FATAL_ERROR "${LINDERA_TEST_DEPENDENCY_TRAINING} does not exist.")
endif()

# test_threads.c starts threads (pthread, or the threads of Windows).
find_package(Threads REQUIRED)

enable_testing()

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

# ── The installed library ───────────────────────────────────────────────────

# The directory lindera-c is installed in (LINDERA_PREFIX), the standards and
# the warnings, the libraries (lindera_shared, lindera_static) and the checks
# of the header alone, which the check of an archive of a release shares.
include(../cmake/lindera_installed.cmake)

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
            "LINDERA_TEST_CONFIG=\"${LINDERA_TEST_CONFIG}\""
            "LINDERA_TEST_FIXTURE=\"${LINDERA_TEST_FIXTURE}\""
            "LINDERA_TEST_KO_DIC_METADATA=\"${LINDERA_TEST_KO_DIC_METADATA}\""
            "LINDERA_TEST_TRAINING=\"${LINDERA_TEST_TRAINING}\""
            "LINDERA_TEST_DEPENDENCY_TRAINING=\"${LINDERA_TEST_DEPENDENCY_TRAINING}\""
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
lindera_add_test(config)
lindera_add_test(modes)
lindera_add_test(forms)
lindera_add_test(pipeline)
lindera_add_test(filters)
lindera_add_test(metadata)
lindera_add_test(build)
lindera_add_test(training)
lindera_add_test(dependency)
lindera_add_test(dependency_training)
lindera_add_test(threads)

# What this one writes is compared, not its exit code. A `;` would split the
# expression into two, either of which would do.
lindera_add_test(warnings)
set_tests_properties(shared.warnings static.warnings PROPERTIES PASS_REGULAR_EXPRESSION
    "Warning: unknown key `token_filter` in the tokenizer configuration, which takes `segmenter`, `character_filters` and `token_filters`. it is ignored, and will be an error in v8[.]0[.]0\nWarning: unknown argument `minimum` of the token filter `length`, which takes `min` and `max`. it is ignored, and will be an error in v8[.]0[.]0")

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

# lindera-c/examples/load_from_bytes.c is the program of the section of the
# same page on dictionaries in memory: it reads the files of a dictionary and
# loads the dictionary from their contents. It is given the dictionary that
# example.build_dictionary built. Its exit code and what it prints are two
# tests, as for the other examples.
add_executable(example_load_from_bytes ../../examples/load_from_bytes.c)
target_link_libraries(example_load_from_bytes PRIVATE lindera_shared)
add_test(NAME example.load_from_bytes
    COMMAND ${LINDERA_TEST_LAUNCHER} $<TARGET_FILE:example_load_from_bytes> "${example_output}/checked")
set_tests_properties(example.load_from_bytes PROPERTIES DEPENDS example.build_dictionary)
if(WIN32)
    set_tests_properties(example.load_from_bytes PROPERTIES
        ENVIRONMENT_MODIFICATION "PATH=path_list_prepend:${LINDERA_PREFIX}/bin")
else()
    add_test(NAME example.load_from_bytes.output COMMAND example_load_from_bytes "${example_output}/checked")
    set_tests_properties(example.load_from_bytes.output PROPERTIES
        DEPENDS example.build_dictionary
        PASS_REGULAR_EXPRESSION
        "^東京\t名詞,固有名詞,地域,一般,[*],[*],東京,トウキョウ,トウキョウ\n都\t名詞,一般,[*],[*],[*],[*],[*],[*],[*]\nEOS\n$")
endif()
if(LINDERA_SANITIZE)
    set_tests_properties(example.load_from_bytes PROPERTIES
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

# lindera-c/examples/train_dependency.c is the program of the section of the
# page on training on a dependency model: it trains the chunker and the
# parser on resources/dependency/training/train.lattice and tokenizes with the
# token filter japanese_dependency and the model, with the embedded IPADIC.
# Its exit code and what it prints are two tests, as for the other examples.
add_executable(example_train_dependency ../../examples/train_dependency.c)
target_link_libraries(example_train_dependency PRIVATE lindera_shared)
set(example_output "${CMAKE_CURRENT_BINARY_DIR}/output/example_train_dependency")
file(MAKE_DIRECTORY "${example_output}/checked" "${example_output}/printed")
add_test(NAME example.train_dependency
    COMMAND ${LINDERA_TEST_LAUNCHER} $<TARGET_FILE:example_train_dependency>
        "${LINDERA_TEST_DEPENDENCY_TRAINING}" embedded://ipadic "${example_output}/checked")
if(WIN32)
    set_tests_properties(example.train_dependency PROPERTIES
        ENVIRONMENT_MODIFICATION "PATH=path_list_prepend:${LINDERA_PREFIX}/bin")
else()
    add_test(NAME example.train_dependency.output
        COMMAND example_train_dependency
            "${LINDERA_TEST_DEPENDENCY_TRAINING}" embedded://ipadic "${example_output}/printed")
    set_tests_properties(example.train_dependency.output PROPERTIES PASS_REGULAR_EXPRESSION
        "彼\t0\t2\thead\nは\t0\t2\tfunction\n本\t1\t2\thead\nを\t1\t2\tfunction\n読ん\t2\t-\thead\nだ\t2\t-\tfunction\n。\t2\t-\tother\nEOS\n")
endif()
if(LINDERA_SANITIZE)
    set_tests_properties(example.train_dependency PROPERTIES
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

# lindera-c/examples/filters.c is the program of the section of the same page
# on filters on their own: it applies filters without a builder, and in a
# tokenizer. Its exit code and what it prints are two tests, as for the other
# examples.
add_executable(example_filters ../../examples/filters.c)
target_link_libraries(example_filters PRIVATE lindera_shared)
add_test(NAME example.filters
    COMMAND ${LINDERA_TEST_LAUNCHER} $<TARGET_FILE:example_filters> embedded://ipadic)
if(WIN32)
    set_tests_properties(example.filters PROPERTIES
        ENVIRONMENT_MODIFICATION "PATH=path_list_prepend:${LINDERA_PREFIX}/bin")
else()
    add_test(NAME example.filters.output COMMAND example_filters embedded://ipadic)
    set_tests_properties(example.filters.output PROPERTIES PASS_REGULAR_EXPRESSION
        "^The filters alone:\n株式会社\t0-3\t㍿\nリンデラ\t3-15\tリンデラ\n本\t18-21\t本\n読む\t24-30\t読ん\nThe filters in a tokenizer:\n株式会社\t0-3\t㍿\nリンデラ\t3-15\tリンデラ\n本\t18-21\t本\n読む\t24-30\t読ん\n$")
endif()
if(LINDERA_SANITIZE)
    set_tests_properties(example.filters PROPERTIES
        ENVIRONMENT "ASAN_OPTIONS=detect_leaks=1;UBSAN_OPTIONS=halt_on_error=1")
endif()
