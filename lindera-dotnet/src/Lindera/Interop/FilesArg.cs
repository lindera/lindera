using System.Buffers;
using System.Text;

namespace Lindera.Interop;

/// <summary>
/// The files of a dictionary as the array the C API takes, for the duration
/// of a call. The contents are pinned where they are, and
/// <see cref="Dispose"/> lets go of them.
/// </summary>
/// <remarks>
/// The files are few and large, so that pinning them costs next to nothing,
/// and a copy would have the dictionary in memory once more. (The texts of a
/// batch are the other way round: see <see cref="Utf8Texts"/>.)
/// </remarks>
/// <example>
/// <code>
/// using var arg = new FilesArg(files, nameof(files));
/// fixed (LinderaFile* p = arg.Files) { Native.f(p, (nuint)arg.Files.Length, ...); }
/// </code>
/// </example>
internal readonly unsafe ref struct FilesArg
{
    private readonly List<MemoryHandle> pins;

    /// <summary>Pins the contents, and the UTF-8 of the names.</summary>
    /// <exception cref="ArgumentNullException">One of the contents is null.</exception>
    /// <exception cref="ArgumentException">A name has a lone surrogate, which has no UTF-8.</exception>
    public FilesArg(IReadOnlyDictionary<string, byte[]> contents, string parameterName)
    {
        pins = new List<MemoryHandle>(2 * contents.Count);
        var files = new List<LinderaFile>(contents.Count);
        try
        {
            foreach ((string name, byte[] content) in contents)
            {
                if (content is null)
                {
                    throw new ArgumentNullException(parameterName, $"The content of the file '{name}' is null.");
                }
                byte[] utf8 = Utf8(name, parameterName);
                files.Add(new LinderaFile
                {
                    Name = new LinderaStr { Ptr = Pin(utf8), Len = (nuint)utf8.Length },
                    Content = Pin(content),
                    ContentLen = (nuint)content.Length,
                });
            }
        }
        catch
        {
            Dispose();
            throw;
        }
        Files = [.. files];
    }

    /// <summary>The files, which <c>fixed</c> pins for the call.</summary>
    public LinderaFile[] Files { get; }

    /// <summary>Lets go of the contents and the names.</summary>
    public void Dispose()
    {
        foreach (MemoryHandle pin in pins)
        {
            pin.Dispose();
        }
        pins.Clear();
    }

    /// <summary>
    /// The UTF-8 of a name. The message of the failure has the name: the
    /// files of a program have no order, so an index would say nothing.
    /// </summary>
    private static byte[] Utf8(string name, string parameterName)
    {
        try
        {
            return Utf8Arg.Strict.GetBytes(name);
        }
        catch (EncoderFallbackException e)
        {
            throw new ArgumentException($"The name of the file '{name}' has a lone surrogate, which has no UTF-8.", parameterName, e);
        }
    }

    /// <summary>Pins an array until <see cref="Dispose"/>, and gives its address.</summary>
    private byte* Pin(byte[] array)
    {
        MemoryHandle pin = array.AsMemory().Pin();
        pins.Add(pin);
        return (byte*)pin.Pointer;
    }
}
