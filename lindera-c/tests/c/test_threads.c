/* Any thread may use or free any object: eight threads tokenize with one
 * tokenizer at the same time, each result is freed by another thread than
 * the one that made it, and the tokenizer is freed by a thread that did not
 * build it. Then each thread tokenizes with a copy of the tokenizer of its
 * own (lindera_tokenizer_clone), after the tokenizer the copies were made
 * from is freed, and frees its copy. */

#include "check.h"

#ifdef _WIN32
#include <windows.h>
typedef HANDLE Thread;
#define THREAD_RETURN DWORD WINAPI
#define THREAD_RESULT(code) ((DWORD)(code))
typedef DWORD(WINAPI *ThreadFunction)(void *);
static int thread_start(Thread *thread, ThreadFunction function, void *argument) {
    *thread = CreateThread(NULL, 0, function, argument, 0, NULL);
    return *thread == NULL;
}
static int thread_join(Thread thread) {
    DWORD code = 1;
    if (WaitForSingleObject(thread, INFINITE) != WAIT_OBJECT_0 || !GetExitCodeThread(thread, &code)) {
        code = 1;
    }
    CloseHandle(thread);
    return (int)code;
}
#else
#include <pthread.h>
typedef pthread_t Thread;
#define THREAD_RETURN void *
#define THREAD_RESULT(code) ((code) != 0 ? (void *)&thread_failed : NULL)
typedef void *(*ThreadFunction)(void *);
static int thread_failed;
static int thread_start(Thread *thread, ThreadFunction function, void *argument) {
    return pthread_create(thread, NULL, function, argument);
}
static int thread_join(Thread thread) {
    void *result = NULL;
    if (pthread_join(thread, &result) != 0) {
        return 1;
    }
    return result != NULL;
}
#endif

#define THREADS 8
#define ROUNDS 50

/* What a thread works on. */
typedef struct Work {
    const LinderaTokenizer *tokenizer;
    /* The copy of the tokenizer the thread owns, in the second part. */
    LinderaTokenizer *copy;
    /* The results of the thread, which the main thread frees in the first
     * part, and the thread in the second. */
    LinderaResult *results[ROUNDS];
    LinderaTokens tokens[ROUNDS];
} Work;

/* Tokenizes the same text ROUNDS times, and keeps the results. */
static int tokenize_rounds(Work *work) {
    int round;

    for (round = 0; round < ROUNDS; round++) {
        CHECK(lindera_tokenizer_tokenize(work->tokenizer, UTF8("すもももももももものうち"),
                                         &work->results[round], &work->tokens[round],
                                         NULL) == LINDERA_STATUS_OK);
        CHECK(work->tokens[round].len == 7);
        CHECK(str_is(work->tokens[round].tokens[0].surface, "すもも"));
        CHECK(str_is(work->tokens[round].tokens[6].surface, "うち"));
    }
    return 0;
}

static THREAD_RETURN tokenize_thread(void *argument) {
    return THREAD_RESULT(tokenize_rounds((Work *)argument));
}

static THREAD_RETURN free_thread(void *argument) {
    lindera_tokenizer_free((LinderaTokenizer *)argument);
    return THREAD_RESULT(0);
}

/* Tokenizes with the copy the thread was given, then frees its results and
 * the copy. */
static THREAD_RETURN copy_thread(void *argument) {
    Work *work = (Work *)argument;
    int failed = tokenize_rounds(work);
    int round;

    for (round = 0; round < ROUNDS; round++) {
        lindera_result_free(work->results[round]);
    }
    lindera_tokenizer_free(work->copy);
    return THREAD_RESULT(failed);
}

int main(void) {
    static Work works[THREADS];
    Thread threads[THREADS];
    Thread freeing;
    LinderaTokenizer *tokenizer = build_and_free(ipadic_builder());
    LinderaTokenizer *copy = NULL;
    LinderaError *error = NULL;
    int i;
    int round;

    CHECK(tokenizer != NULL);
    for (i = 0; i < THREADS; i++) {
        works[i].tokenizer = tokenizer;
        CHECK(thread_start(&threads[i], tokenize_thread, &works[i]) == 0);
    }
    for (i = 0; i < THREADS; i++) {
        CHECK(thread_join(threads[i]) == 0);
    }

    /* A copy for each thread, made before the tokenizer is freed. There is
     * no copy of no tokenizer. */
    CHECK(lindera_tokenizer_clone(NULL, &copy, &error) == LINDERA_STATUS_INVALID_ARGUMENT);
    CHECK(copy == NULL);
    CHECK(str_is(lindera_error_message(error), "tokenizer is null"));
    lindera_error_free(error);
    for (i = 0; i < THREADS; i++) {
        CHECK(lindera_tokenizer_clone(tokenizer, &works[i].copy, NULL) == LINDERA_STATUS_OK);
        CHECK(works[i].copy != NULL && works[i].copy != tokenizer);
    }

    /* The tokenizer is freed by another thread, and the results, which
     * outlive it, by this one. */
    CHECK(thread_start(&freeing, free_thread, tokenizer) == 0);
    CHECK(thread_join(freeing) == 0);
    for (i = 0; i < THREADS; i++) {
        for (round = 0; round < ROUNDS; round++) {
            CHECK(works[i].tokens[round].len == 7);
            CHECK(str_is(works[i].tokens[round].tokens[2].surface, "もも"));
            lindera_result_free(works[i].results[round]);
        }
    }

    /* The copies do not need the tokenizer they were made from. */
    for (i = 0; i < THREADS; i++) {
        memset(works[i].results, 0, sizeof(works[i].results));
        works[i].tokenizer = works[i].copy;
        CHECK(thread_start(&threads[i], copy_thread, &works[i]) == 0);
    }
    for (i = 0; i < THREADS; i++) {
        CHECK(thread_join(threads[i]) == 0);
    }
    printf("threads: ok\n");
    return 0;
}
