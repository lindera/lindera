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

    /// <summary>Frees the tokenizer and its copies. A second call does nothing.</summary>
    public void Dispose() => pool.Dispose();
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
