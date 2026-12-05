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

        Parallel.For(0, 64, new ParallelOptions { MaxDegreeOfParallelism = 16 }, i =>
        {
            for (int r = 0; r < 20; r++)
            {
                int k = (i + r) % texts.Length;
                Assert.Equal(expected[k], tokenizer.Tokenize(texts[k]).Select(x => x.Surface));
            }
        });

        Assert.InRange(tokenizer.CopyCount, 1, Math.Max(1, Environment.ProcessorCount));
    }

    [Fact]
    public void Calls_of_threads_run_in_parallel()
    {
        // With copies, threads take less time than the same calls one after
        // another. The bound is loose: the machine may be busy.
        if (Environment.ProcessorCount < 4)
        {
            Assert.Skip("fewer than 4 processors");
        }
        using Tokenizer tokenizer = TestSupport.IpadicTokenizer();
        tokenizer.Tokenize(LongText);
        const int Calls = 16;

        var sw = Stopwatch.StartNew();
        for (int i = 0; i < Calls; i++)
        {
            tokenizer.Tokenize(LongText);
        }
        TimeSpan serial = sw.Elapsed;

        sw.Restart();
        Parallel.For(0, Calls, new ParallelOptions { MaxDegreeOfParallelism = 4 }, _ => tokenizer.Tokenize(LongText));
        TimeSpan parallel = sw.Elapsed;

        Assert.True(tokenizer.CopyCount > 1, "no copy was made");
        Assert.True(parallel < serial * 0.8, $"4 threads took {parallel.TotalMilliseconds:F0} ms, and one {serial.TotalMilliseconds:F0} ms");
    }

    [Fact]
    public void The_copies_stay_under_the_number_of_processors()
    {
        using Tokenizer tokenizer = TestSupport.IpadicTokenizer();
        int threads = Environment.ProcessorCount * 3;
        Parallel.For(0, threads, new ParallelOptions { MaxDegreeOfParallelism = threads }, _ => tokenizer.Tokenize(LongText));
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
        // it by a check of its own. A run where the first call was done
        // before the second checks nothing, so it is tried again.
        CancellationToken cancel = TestContext.Current.CancellationToken;
        string text = string.Concat(Enumerable.Repeat(LongText, 20));
        int checkedWhileRunning = 0;
        for (int attempt = 0; attempt < 5 && checkedWhileRunning == 0; attempt++)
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
            if (!running.IsCompleted)
            {
                checkedWhileRunning++;
            }
            Assert.Equal(expected, await running);
        }
        Assert.True(checkedWhileRunning > 0, "the first call was done before the second one in every attempt");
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
