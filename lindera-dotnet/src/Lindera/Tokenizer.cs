using System.Runtime.InteropServices;
using Lindera.Interop;

namespace Lindera;

/// <summary>
/// Tokenizes texts. <see cref="TokenizerBuilder.Build"/> gives one.
/// <see cref="Dispose"/> frees it.
/// </summary>
/// <remarks>
/// <para>
/// Threads may tokenize with one tokenizer at the same time, and their calls
/// run in parallel. A tokenizer of the library serves one call at a time, so
/// a <see cref="Tokenizer"/> keeps copies of it, which share the dictionary:
/// it makes one when a call finds none free, up to the number of processors
/// (<see cref="Environment.ProcessorCount"/> when the tokenizer was made), and
/// a call beyond that waits for a copy.
/// </para>
/// <para>
/// A call that is running when the tokenizer is disposed finishes; a call
/// after <see cref="Dispose"/>, and a call that waits for a copy, throws
/// <see cref="ObjectDisposedException"/>.
/// </para>
/// </remarks>
public sealed class Tokenizer : IDisposable
{
    private readonly TokenizerPool pool;

    internal Tokenizer(TokenizerHandle first) => pool = new TokenizerPool(first, Math.Max(1, Environment.ProcessorCount));

    /// <summary>The number of copies of the tokenizer of the library the tokenizer has made, the first one included (for tests).</summary>
    internal int CopyCount => pool.Count;

    /// <summary>
    /// Tokenizes a text, and returns its tokens in the order of the text. A
    /// text without a token gives none.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="text"/> is null.</exception>
    /// <exception cref="ArgumentException"><paramref name="text"/> has a lone surrogate, which has no UTF-8.</exception>
    /// <exception cref="ObjectDisposedException">The tokenizer was disposed.</exception>
    /// <exception cref="LinderaException">The library failed.</exception>
    public IReadOnlyList<Token> Tokenize(string text)
    {
        ArgumentNullException.ThrowIfNull(text);
        using var arg = new Utf8Arg(text, nameof(text));
        TokenizerHandle handle = pool.Borrow(this);
        uint status;
        nint result;
        nint error;
        LinderaTokens list;
        try
        {
            unsafe
            {
                fixed (byte* p = arg)
                {
                    status = Native.lindera_tokenizer_tokenize(handle, p, arg.Length, out result, &list, out error);
                }
            }
        }
        finally
        {
            // The result does not need the tokenizer: the next call can have
            // it while the tokens are copied.
            pool.GiveBack(handle);
        }
        LinderaException.ThrowIfFailed(status, error);
        try
        {
            return TokenCopier.Tokens(list, arg.Bytes);
        }
        finally
        {
            Native.lindera_result_free(result);
        }
    }

    /// <summary>
    /// Makes a tokenizer from a dictionary that is loaded, without a
    /// builder: the mode, a user dictionary and the left-space penalty are in
    /// the options. The tokenizer takes what it needs of the dictionary and
    /// of the user dictionary, which can be disposed before it. It has no
    /// filters; a <see cref="TokenizerBuilder"/> makes one with filters.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="dictionary"/> is null.</exception>
    /// <exception cref="ArgumentOutOfRangeException">The penalty of the mode has a negative threshold.</exception>
    /// <exception cref="ObjectDisposedException">The dictionary or the user dictionary was disposed.</exception>
    /// <exception cref="ArgumentException">The left-space penalty is set twice, or is not a value that says one.</exception>
    /// <exception cref="LinderaException">The left-space penalty is not valid, or the dictionary cannot hold a word of the user dictionary.</exception>
    public static Tokenizer Create(Dictionary dictionary, TokenizerOptions? options = null)
    {
        ArgumentNullException.ThrowIfNull(dictionary);
        LinderaLibrary.EnsureCompatible();
        options ??= new TokenizerOptions();
        using ModeHandle mode = options.Mode.ToHandle(nameof(options));
        using var penalty = new Utf8Arg(options.SpacePenaltyText(nameof(options)), nameof(options));
        uint status;
        TokenizerHandle handle;
        nint error;
        unsafe
        {
            fixed (byte* p = penalty)
            {
                status = options.UserDictionary is { } user
                    ? Native.lindera_tokenizer_new(dictionary.Handle, mode, user.Handle, p, penalty.Length, out handle, out error)
                    : Native.lindera_tokenizer_new_without_user_dictionary(dictionary.Handle, mode, 0, p, penalty.Length, out handle, out error);
            }
        }
        if (status != 0)
        {
            handle.Dispose();
            LinderaException.ThrowIfFailed(status, error);
        }
        return new Tokenizer(handle);
    }

    /// <summary>
    /// Tokenizes a text and returns the surfaces of its tokens alone, with
    /// where they are, without their details: the fast way for a program that
    /// needs the words and no part of speech. The surfaces are those
    /// <see cref="Tokenize"/> gives.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="text"/> is null.</exception>
    /// <exception cref="ArgumentException"><paramref name="text"/> has a lone surrogate.</exception>
    /// <exception cref="ObjectDisposedException">The tokenizer was disposed.</exception>
    /// <exception cref="LinderaException">The library failed.</exception>
    public IReadOnlyList<SurfaceToken> TokenizeSurfaces(string text)
    {
        ArgumentNullException.ThrowIfNull(text);
        using var arg = new Utf8Arg(text, nameof(text));
        TokenizerHandle handle = pool.Borrow(this);
        uint status;
        nint result;
        nint error;
        LinderaSurfaces list;
        try
        {
            unsafe
            {
                fixed (byte* p = arg)
                {
                    status = Native.lindera_tokenizer_tokenize_surfaces(handle, p, arg.Length, out result, &list, out error);
                }
            }
        }
        finally
        {
            pool.GiveBack(handle);
        }
        LinderaException.ThrowIfFailed(status, error);
        try
        {
            return TokenCopier.Surfaces(list, arg.Bytes);
        }
        finally
        {
            Native.lindera_result_free(result);
        }
    }

    /// <summary>
    /// Tokenizes a text and returns up to <paramref name="n"/> of its best
    /// tokenizations, the best first, each with its cost. The first is what
    /// <see cref="Tokenize"/> gives.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="text"/> is null.</exception>
    /// <exception cref="ArgumentOutOfRangeException"><paramref name="n"/> is negative.</exception>
    /// <exception cref="ArgumentException"><paramref name="text"/> has a lone surrogate.</exception>
    /// <exception cref="ObjectDisposedException">The tokenizer was disposed.</exception>
    /// <exception cref="LinderaException">The library failed.</exception>
    public IReadOnlyList<NBestResult> TokenizeNBest(string text, int n, NBestOptions? options = null)
    {
        ArgumentNullException.ThrowIfNull(text);
        ArgumentOutOfRangeException.ThrowIfNegative(n);
        options ??= new NBestOptions();
        using var arg = new Utf8Arg(text, nameof(text));
        long threshold = options.CostThreshold.GetValueOrDefault();
        TokenizerHandle handle = pool.Borrow(this);
        uint status;
        nint result;
        nint error;
        LinderaNbest list;
        try
        {
            unsafe
            {
                fixed (byte* p = arg)
                {
                    status = Native.lindera_tokenizer_tokenize_nbest(
                        handle, p, arg.Length, (nuint)n, options.Unique ? (byte)1 : (byte)0,
                        options.CostThreshold.HasValue ? &threshold : null, out result, &list, out error);
                }
            }
        }
        finally
        {
            pool.GiveBack(handle);
        }
        LinderaException.ThrowIfFailed(status, error);
        try
        {
            return TokenCopier.NBest(list, arg.Bytes);
        }
        finally
        {
            Native.lindera_result_free(result);
        }
    }

    /// <summary>
    /// Tokenizes several texts in one call, on threads of the library, and
    /// returns the tokens of each, in the order of the texts: for each text
    /// what <see cref="Tokenize"/> gives. The calls of one tokenizer that
    /// tokenize several texts take turns.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="texts"/> or one of them is null.</exception>
    /// <exception cref="ArgumentOutOfRangeException">The number of threads is negative.</exception>
    /// <exception cref="ArgumentException">A text has a lone surrogate.</exception>
    /// <exception cref="ObjectDisposedException">The tokenizer was disposed.</exception>
    /// <exception cref="LinderaException">The library failed on a text: the first that fails, in the order of the texts.</exception>
    public IReadOnlyList<IReadOnlyList<Token>> TokenizeBatch(IReadOnlyList<string> texts, BatchOptions? options = null)
    {
        nuint threads = ThreadsOf(options);
        using var utf8 = new Utf8Texts(texts, nameof(texts));
        uint status;
        nint result;
        nint error;
        LinderaTokensBatch batch;
        using (var input = new BatchInput(pool, this, utf8))
        {
            unsafe
            {
                status = Native.lindera_tokenizer_tokenize_batch(input.Handle, input.Texts, input.Count, threads, out result, &batch, out error);
            }
        }
        LinderaException.ThrowIfFailed(status, error);
        try
        {
            CheckCount(batch.Len, utf8.Count);
            var output = new IReadOnlyList<Token>[utf8.Count];
            unsafe
            {
                for (int i = 0; i < output.Length; i++)
                {
                    output[i] = TokenCopier.Tokens(batch.Texts[i], utf8.Text(i));
                }
            }
            return output;
        }
        finally
        {
            Native.lindera_result_free(result);
        }
    }

    /// <summary>
    /// Tokenizes several texts in one call, as <see cref="TokenizeBatch"/>
    /// does, and returns the surfaces of each, as
    /// <see cref="TokenizeSurfaces"/> gives them.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="texts"/> or one of them is null.</exception>
    /// <exception cref="ArgumentOutOfRangeException">The number of threads is negative.</exception>
    /// <exception cref="ArgumentException">A text has a lone surrogate.</exception>
    /// <exception cref="ObjectDisposedException">The tokenizer was disposed.</exception>
    /// <exception cref="LinderaException">The library failed on a text.</exception>
    public IReadOnlyList<IReadOnlyList<SurfaceToken>> TokenizeSurfacesBatch(IReadOnlyList<string> texts, BatchOptions? options = null)
    {
        nuint threads = ThreadsOf(options);
        using var utf8 = new Utf8Texts(texts, nameof(texts));
        uint status;
        nint result;
        nint error;
        LinderaSurfacesBatch batch;
        using (var input = new BatchInput(pool, this, utf8))
        {
            unsafe
            {
                status = Native.lindera_tokenizer_tokenize_surfaces_batch(input.Handle, input.Texts, input.Count, threads, out result, &batch, out error);
            }
        }
        LinderaException.ThrowIfFailed(status, error);
        try
        {
            CheckCount(batch.Len, utf8.Count);
            var output = new IReadOnlyList<SurfaceToken>[utf8.Count];
            unsafe
            {
                for (int i = 0; i < output.Length; i++)
                {
                    output[i] = TokenCopier.Surfaces(batch.Texts[i], utf8.Text(i));
                }
            }
            return output;
        }
        finally
        {
            Native.lindera_result_free(result);
        }
    }

    /// <summary>
    /// Tokenizes several texts in one call, as <see cref="TokenizeBatch"/>
    /// does, and returns the N best tokenizations of each, as
    /// <see cref="TokenizeNBest"/> gives them.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="texts"/> or one of them is null.</exception>
    /// <exception cref="ArgumentOutOfRangeException"><paramref name="n"/> or the number of threads is negative.</exception>
    /// <exception cref="ArgumentException">A text has a lone surrogate.</exception>
    /// <exception cref="ObjectDisposedException">The tokenizer was disposed.</exception>
    /// <exception cref="LinderaException">The library failed on a text.</exception>
    public IReadOnlyList<IReadOnlyList<NBestResult>> TokenizeNBestBatch(IReadOnlyList<string> texts, int n, NBestOptions? nbest = null, BatchOptions? options = null)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(n);
        nbest ??= new NBestOptions();
        nuint threads = ThreadsOf(options);
        long threshold = nbest.CostThreshold.GetValueOrDefault();
        using var utf8 = new Utf8Texts(texts, nameof(texts));
        uint status;
        nint result;
        nint error;
        LinderaNbestBatch batch;
        using (var input = new BatchInput(pool, this, utf8))
        {
            unsafe
            {
                status = Native.lindera_tokenizer_tokenize_nbest_batch(
                    input.Handle, input.Texts, input.Count, (nuint)n, nbest.Unique ? (byte)1 : (byte)0,
                    nbest.CostThreshold.HasValue ? &threshold : null, threads, out result, &batch, out error);
            }
        }
        LinderaException.ThrowIfFailed(status, error);
        try
        {
            CheckCount(batch.Len, utf8.Count);
            var output = new IReadOnlyList<NBestResult>[utf8.Count];
            unsafe
            {
                for (int i = 0; i < output.Length; i++)
                {
                    output[i] = TokenCopier.NBest(batch.Texts[i], utf8.Text(i));
                }
            }
            return output;
        }
        finally
        {
            Native.lindera_result_free(result);
        }
    }

    /// <summary>Frees the tokenizer and its copies. A second call does nothing.</summary>
    public void Dispose() => pool.Dispose();

    /// <summary>
    /// What a call that tokenizes several texts gives the C API, for the time
    /// of the call: the first handle, in the turn of the call; the buffer of
    /// the texts, pinned; and the array of their strings, in memory of its
    /// own. <see cref="Dispose"/> ends the turn and lets them go.
    /// </summary>
    private sealed unsafe class BatchInput : IDisposable
    {
        private readonly TokenizerPool pool;
        private GCHandle buffer;
        private LinderaStr* strings;
        private bool turnEnded;

        public BatchInput(TokenizerPool pool, object owner, Utf8Texts utf8)
        {
            this.pool = pool;
            Handle = pool.BorrowForBatch(owner);
            try
            {
                buffer = GCHandle.Alloc(utf8.Buffer, GCHandleType.Pinned);
                byte* first = (byte*)buffer.AddrOfPinnedObject();
                Count = (nuint)utf8.Count;
                if (utf8.Count > 0)
                {
                    strings = (LinderaStr*)NativeMemory.Alloc((nuint)utf8.Count, (nuint)sizeof(LinderaStr));
                    for (int i = 0; i < utf8.Count; i++)
                    {
                        strings[i].Ptr = first + utf8.Start(i);
                        strings[i].Len = (nuint)utf8.Length(i);
                    }
                }
            }
            catch
            {
                Dispose();
                throw;
            }
        }

        /// <summary>The first handle of the tokenizer.</summary>
        public TokenizerHandle Handle { get; }

        /// <summary>The strings of the texts; null for no text.</summary>
        public LinderaStr* Texts => strings;

        /// <summary>The number of texts.</summary>
        public nuint Count { get; }

        public void Dispose()
        {
            if (strings is not null)
            {
                NativeMemory.Free(strings);
                strings = null;
            }
            if (buffer.IsAllocated)
            {
                buffer.Free();
            }
            if (!turnEnded)
            {
                turnEnded = true;
                pool.GiveBackBatch();
            }
        }
    }

    private static nuint ThreadsOf(BatchOptions? options)
    {
        int threads = options?.MaxThreads ?? 0;
        ArgumentOutOfRangeException.ThrowIfNegative(threads, nameof(options));
        return (nuint)threads;
    }
    private static void CheckCount(nuint given, int asked)
    {
        if (given != (nuint)asked)
        {
            throw new LinderaException(LinderaErrorKind.Runtime, $"The library gave {given} lists for {asked} texts.");
        }
    }
}

/// <summary>
/// The tokenizers of the library a <see cref="Tokenizer"/> lends to its calls:
/// the first one, and the copies it made of it.
/// </summary>
internal sealed class TokenizerPool(TokenizerHandle first, int limit)
{
    // An object and not a System.Threading.Lock: the waits are
    // Monitor.Wait, which needs the lock statement to take a Monitor.
    private readonly object gate = new();
    private readonly Stack<TokenizerHandle> idle = new([first]);
    private readonly List<TokenizerHandle> all = [first];

    // The number of copies being made, outside the lock.
    private int making;
    private bool closed;

    // A call that tokenizes several texts runs on the first handle, and such
    // calls take turns: the library runs a batch on threads of its own, which
    // it makes on the first batch of a tokenizer and keeps with it, so they
    // are made once.
    private bool batching;

    /// <summary>The number of handles made, the first one included.</summary>
    internal int Count
    {
        get
        {
            lock (gate)
            {
                return all.Count;
            }
        }
    }

    /// <summary>
    /// A handle no other call is using, which the caller gives back. It makes
    /// a copy when none is free and the limit allows one, and waits
    /// otherwise.
    /// </summary>
    /// <exception cref="ObjectDisposedException">The tokenizer was disposed.</exception>
    internal TokenizerHandle Borrow(object owner)
    {
        lock (gate)
        {
            while (true)
            {
                ObjectDisposedException.ThrowIf(closed, owner);
                if (idle.TryPop(out TokenizerHandle? handle))
                {
                    return handle;
                }
                if (all.Count + making < limit)
                {
                    return CopyLocked(owner);
                }
                Monitor.Wait(gate);
            }
        }
    }

    /// <summary>Returns a handle <see cref="Borrow"/> gave; disposes it when the tokenizer was disposed meanwhile.</summary>
    internal void GiveBack(TokenizerHandle handle)
    {
        lock (gate)
        {
            if (closed)
            {
                handle.Dispose();
                return;
            }
            idle.Push(handle);
            Monitor.Pulse(gate);
        }
    }

    /// <summary>
    /// The first handle, for a call that tokenizes several texts, when no
    /// other such call runs; waits for its turn otherwise. The caller ends its
    /// turn with <see cref="GiveBackBatch"/>. A call that tokenizes one text
    /// can use the handle at the same time: the library keeps the two apart.
    /// </summary>
    internal TokenizerHandle BorrowForBatch(object owner)
    {
        lock (gate)
        {
            while (true)
            {
                ObjectDisposedException.ThrowIf(closed, owner);
                if (!batching)
                {
                    batching = true;
                    return first;
                }
                Monitor.Wait(gate);
            }
        }
    }

    /// <summary>Ends the turn <see cref="BorrowForBatch"/> gave.</summary>
    internal void GiveBackBatch()
    {
        lock (gate)
        {
            batching = false;
            Monitor.PulseAll(gate);
        }
    }

    /// <summary>
    /// Disposes the handles no call is using, and wakes the calls that wait,
    /// which then throw. A handle a call is using is disposed when it comes
    /// back, and the library frees it when that call returns.
    /// </summary>
    internal void Dispose()
    {
        lock (gate)
        {
            if (closed)
            {
                return;
            }
            closed = true;
            while (idle.TryPop(out TokenizerHandle? handle))
            {
                handle.Dispose();
            }
            // The first handle may be lent to a batch, which does not give it
            // back through GiveBack.
            first.Dispose();
            Monitor.PulseAll(gate);
        }
    }

    // Makes a copy of the first handle and lends it. The lock is released
    // while the library makes the copy, which waits for the call that is
    // using the first handle.
    private TokenizerHandle CopyLocked(object owner)
    {
        making++;
        TokenizerHandle copy;
        uint status;
        nint error;
        Monitor.Exit(gate);
        try
        {
            status = Native.lindera_tokenizer_clone(first, out copy, out error);
        }
        finally
        {
            Monitor.Enter(gate);
            making--;
            Monitor.PulseAll(gate);
        }
        if (status != 0)
        {
            copy.Dispose();
            LinderaException.ThrowIfFailed(status, error);
        }
        if (closed)
        {
            copy.Dispose();
            throw new ObjectDisposedException(owner.GetType().FullName);
        }
        all.Add(copy);
        return copy;
    }
}
