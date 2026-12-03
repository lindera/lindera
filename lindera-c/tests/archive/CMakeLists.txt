# The check of an archive of lindera-c of a release, extracted to
# LINDERA_PREFIX: what a user does with it. The header is compiled alone, and
# the four examples are compiled and linked against each library the archive
# has; the two examples that need no dictionary (they build one from the
# sources of the repository) are run.
#
# scripts/check_lindera_c_archive.sh extracts an archive and runs this
# project:
#
#     cmake -S lindera-c/tests/archive -B <build> -DLINDERA_PREFIX=<directory> -DCMAKE_BUILD_TYPE=Release
#     cmake --build <build> --config Release
#     ctest --test-dir <build> -C Release --output-on-failure
#
# Options:
#   LINDERA_RUN  OFF for a target this machine cannot run (a cross build):
#                the programs are linked and not run
cmake_minimum_required(VERSION 3.22)

option(LINDERA_RUN "Run the programs, and not only link them" ON)

project(lindera_c_archive LANGUAGES C CXX)

enable_testing()

# LINDERA_PREFIX, the standards and the warnings, the libraries
# (lindera_shared, lindera_static) and the checks of the header alone.
include(../cmake/lindera_installed.cmake)

# The source of a small dictionary and the files of a small training, which
# the two examples that are run read.
get_filename_component(LINDERA_TEST_FIXTURE
    "${CMAKE_CURRENT_SOURCE_DIR}/../../../resources/connection_id_mapping" ABSOLUTE)
get_filename_component(LINDERA_TEST_TRAINING
    "${CMAKE_CURRENT_SOURCE_DIR}/../../../resources/training" ABSOLUTE)
foreach(file IN ITEMS "${LINDERA_TEST_FIXTURE}/metadata.json" "${LINDERA_TEST_TRAINING}/corpus.txt")
    if(NOT EXISTS "${file}")
        message(FATAL_ERROR "${file} does not exist.")
    endif()
endforeach()

foreach(variant IN ITEMS shared static)
    foreach(example IN ITEMS tokenize pipeline build_dictionary train_dictionary)
        set(target "${example}_${variant}")
        add_executable(${target} "../../examples/${example}.c")
        target_link_libraries(${target} PRIVATE lindera_${variant})
    endforeach()

    if(LINDERA_RUN)
        # What each program builds goes into a directory of its own.
        set(output "${CMAKE_CURRENT_BINARY_DIR}/output/${variant}")
        file(MAKE_DIRECTORY "${output}")

        # The library is built with the default features, which have the
        # training: the two programs go from the source files, and from a
        # corpus, to the tokens of a text.
        add_test(NAME "archive.${variant}.build_dictionary"
            COMMAND build_dictionary_${variant}
                "${LINDERA_TEST_FIXTURE}/source" "${LINDERA_TEST_FIXTURE}/metadata.json" "${output}/built")
        add_test(NAME "archive.${variant}.train_dictionary"
            COMMAND train_dictionary_${variant} "${LINDERA_TEST_TRAINING}" "${output}/trained")
        if(WIN32 AND variant STREQUAL "shared")
            # Windows finds a DLL through PATH.
            set_tests_properties("archive.${variant}.build_dictionary" "archive.${variant}.train_dictionary"
                PROPERTIES ENVIRONMENT_MODIFICATION "PATH=path_list_prepend:${LINDERA_PREFIX}/bin")
        endif()
        if(NOT WIN32)
            # What the first one prints, as the C tests compare it (not on
            # Windows, where CTest does not match Japanese text byte for
            # byte). A test whose output is compared is not failed by its
            # exit code, so it is a test of its own.
            add_test(NAME "archive.${variant}.build_dictionary.output"
                COMMAND build_dictionary_${variant}
                    "${LINDERA_TEST_FIXTURE}/source" "${LINDERA_TEST_FIXTURE}/metadata.json" "${output}/printed")
            set_tests_properties("archive.${variant}.build_dictionary.output" PROPERTIES PASS_REGULAR_EXPRESSION
                "東京\t名詞,固有名詞,地域,一般,[*],[*],東京,トウキョウ,トウキョウ\n都\t名詞,一般,[*],[*],[*],[*],[*],[*],[*]\nEOS\n")
        endif()
    endif()
endforeach()
