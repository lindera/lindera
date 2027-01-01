using System.Diagnostics;

namespace Lindera.Tests;

/// <summary>One tokenizer shared by threads, and its disposal.</summary>
public class TokenizerThreadTests
{
    private static readonly string LongText = string.Concat(Enumerable.Repeat("吾輩は猫である。名前はまだ無い。どこで生れたかとんと見当がつかぬ。", 400));

    [Fact]
    public void Threads_share_a_tokenizer_and_get_the_tokens_of_their_texts()
    {
        using Tokenizer tokenizer = TestSupport.IpadicTokenizer();
        string[] texts = ["関西国際空港限定トートバッグ", "東京都に住んでいます。", "すもももももももものうち"];
        string[][] expected = texts.Select(t => tokenizer.Tokenize(t).Select(x => x.Surface).ToArray()).ToArray();

        TestSupport.OnThreads(16, i =>
        {
            for (int r = 0; r < 80; r++)
            {
                int k = (i + r) % texts.Length;
                Assert.Equal(expected[k], tokenizer.Tokenize(texts[k]).Select(x => x.Surface));
            }
        });

        Assert.InRange(tokenizer.CopyCount, 1, Math.Max(1, Environment.ProcessorCount));
    }

    [Fact]
    public void Calls_that_overlap_get_copies_of_their_own()
    {
        // A call waits for no other when it has a copy of its own: the tests
        // of lindera-binding check that a copy does not wait for the
        // tokenizer it was made from. The time the threads take is not
        // compared with the time of one, as it depends on what else runs.
        if (Environment.ProcessorCount < 2)
        {
            Assert.Skip("one processor: no copy is made");
        }
        using Tokenizer tokenizer = TestSupport.IpadicTokenizer();
        // A busy machine can run the calls of the threads one after another,
        // so the threads go on until two calls have overlapped.
        TimeSpan limit = TimeSpan.FromSeconds(30);
        var sw = Stopwatch.StartNew();
        TestSupport.OnThreads(4, _ =>
        {
            do
            {
                tokenizer.Tokenize(LongText);
            }
            while (tokenizer.CopyCount == 1 && sw.Elapsed < limit);
        });
        Assert.True(tokenizer.CopyCount > 1, $"no copy was made for the calls of 4 threads in {limit.TotalSeconds} seconds");
    }

    [Fact]
    public void The_copies_stay_under_the_number_of_processors()
    {
        using Tokenizer tokenizer = TestSupport.IpadicTokenizer();
        int threads = Environment.ProcessorCount * 3;
        TestSupport.OnThreads(threads, _ => tokenizer.Tokenize(LongText));
        Assert.InRange(tokenizer.CopyCount, 1, Environment.ProcessorCount);
    }

    [Fact]
    public void A_call_after_Dispose_throws()
    {
        Tokenizer tokenizer = TestSupport.IpadicTokenizer();
        tokenizer.Dispose();
        tokenizer.Dispose();
        Assert.Throws<ObjectDisposedException>(() => tokenizer.Tokenize("東京"));
    }

    [Fact]
    public async Task A_call_that_runs_when_the_tokenizer_is_disposed_finishes_and_the_next_one_throws()
    {
        // What is checked is a call made while the first one is still in the
        // library, which keeps its handle alive: the tokenizer must refuse
        // it by a check of its own. An attempt checks nothing, and is tried
        // again, when the first call was done before the second, or when it
        // had not borrowed a handle yet: it encodes its text before it
        // borrows one, and a busy machine can dispose the tokenizer first,
        // so that the call throws as any call after Dispose does.
        CancellationToken cancel = TestContext.Current.CancellationToken;
        string text = string.Concat(Enumerable.Repeat(LongText, 20));
        const int Attempts = 5;
        int checkedWhileRunning = 0;
        int doneBefore = 0;
        int disposedBefore = 0;
        for (int attempt = 0; attempt < Attempts && checkedWhileRunning == 0; attempt++)
        {
            Tokenizer tokenizer = TestSupport.IpadicTokenizer();
            int expected = tokenizer.Tokenize(text).Count;
            using var started = new ManualResetEventSlim();
            Task<int> running = Task.Run(() =>
            {
                started.Set();
                return tokenizer.Tokenize(text).Count;
            }, cancel);
            started.Wait(cancel);
            await Task.Delay(5, cancel);
            tokenizer.Dispose();

            Assert.Throws<ObjectDisposedException>(() => tokenizer.Tokenize("東京"));
            bool wasRunning = !running.IsCompleted;
            int count;
            try
            {
                count = await running;
            }
            catch (ObjectDisposedException)
            {
                disposedBefore++;
                continue;
            }
            Assert.Equal(expected, count);
            if (wasRunning)
            {
                checkedWhileRunning++;
            }
            else
            {
                doneBefore++;
            }
        }
        Assert.True(
            checkedWhileRunning > 0,
            $"no attempt disposed the tokenizer while the first call was in the library: of {Attempts}, the first call was done before the dispose in {doneBefore}, and threw ObjectDisposedException in {disposedBefore}");
    }

    [Fact]
    public async Task Calls_that_wait_for_a_copy_throw_when_the_tokenizer_is_disposed()
    {
        CancellationToken cancel = TestContext.Current.CancellationToken;
        Tokenizer tokenizer = TestSupport.IpadicTokenizer();
        int limit = Environment.ProcessorCount;
        // More callers than copies: some wait. Each either finishes or, when
        // it was waiting or came after Dispose, throws ObjectDisposedException.
        Task[] callers = Enumerable.Range(0, limit * 4)
            .Select(_ => Task.Factory.StartNew(() => tokenizer.Tokenize(LongText), cancel, TaskCreationOptions.LongRunning, TaskScheduler.Default))
            .ToArray();
        await Task.Delay(20, cancel);
        tokenizer.Dispose();

        Task all = Task.WhenAll(callers);
        Task first = await Task.WhenAny(all, Task.Delay(TimeSpan.FromMinutes(1), cancel));
        Assert.True(ReferenceEquals(all, first), "a caller is still waiting after Dispose");
        Assert.All(callers, caller => Assert.True(
            caller.IsCompletedSuccessfully || caller.Exception?.InnerException is ObjectDisposedException,
            $"a caller ended with {caller.Exception?.InnerException}"));
    }
}
