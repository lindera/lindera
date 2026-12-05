using Lindera.Interop;

namespace Lindera;

/// <summary>Builds dictionaries and user dictionaries from their source files.</summary>
public static class DictionaryBuilder
{
    /// <summary>
    /// Builds a dictionary from its source files, as
    /// <c>lindera dictionary build</c> does.
    /// </summary>
    /// <param name="inputDir">The directory of the source files: the lexicons as CSV, <c>matrix.def</c>, <c>char.def</c> and <c>unk.def</c>.</param>
    /// <param name="outputDir">The directory the dictionary is written to, which is made if it is not there.</param>
    /// <param name="metadata">What says how the source files are read: normally that of the <c>metadata.json</c> of the dictionary (<see cref="Metadata.Load"/>).</param>
    /// <param name="options">The histogram of the context IDs; null for none.</param>
    /// <exception cref="ArgumentNullException"><paramref name="inputDir"/>, <paramref name="outputDir"/> or <paramref name="metadata"/> is null.</exception>
    /// <exception cref="ObjectDisposedException">The metadata was disposed.</exception>
    /// <exception cref="LinderaException">
    /// The kind <see cref="LinderaErrorKind.IO"/> when the source directory or
    /// the histogram cannot be read, and the kind of what went wrong when the
    /// source does not build. The message starts with
    /// <c>Failed to build dictionary: </c>.
    /// </exception>
    public static void Build(string inputDir, string outputDir, Metadata metadata, BuildOptions? options = null)
    {
        ArgumentNullException.ThrowIfNull(inputDir);
        ArgumentNullException.ThrowIfNull(outputDir);
        ArgumentNullException.ThrowIfNull(metadata);
        LinderaLibrary.EnsureCompatible();
        string? histogram = options?.ContextIdFreqFile;
        (uint status, nint error) = metadata.Use(m =>
        {
            using var input = new Utf8Arg(inputDir, nameof(inputDir));
            using var output = new Utf8Arg(outputDir, nameof(outputDir));
            using var freq = new Utf8Arg(histogram, nameof(options));
            unsafe
            {
                fixed (byte* i = input)
                fixed (byte* o = output)
                fixed (byte* f = freq)
                {
                    uint s = Native.lindera_dictionary_build(i, input.Length, o, output.Length, m, f, freq.Length, out nint e);
                    return (s, e);
                }
            }
        });
        LinderaException.ThrowIfFailed(status, error);
    }

    /// <summary>
    /// Builds a user dictionary from a CSV file with a metadata, and writes it
    /// to a file. The context IDs of the rows are not checked here: a
    /// tokenizer checks them when it is made with the user dictionary.
    /// <see cref="BuildUserDictionaryFor"/> checks them as it builds.
    /// </summary>
    /// <param name="inputFile">The CSV file.</param>
    /// <param name="outputFile">The file to write, which should end with <c>.bin</c>: a user dictionary is loaded by what its name ends with. Its directory is made if it is not there.</param>
    /// <param name="metadata">The metadata to build with, normally that of the dictionary the user dictionary is used with.</param>
    /// <exception cref="ArgumentNullException">An argument is null.</exception>
    /// <exception cref="ObjectDisposedException">The metadata was disposed.</exception>
    /// <exception cref="LinderaException">
    /// The kind <see cref="LinderaErrorKind.IO"/> when the CSV cannot be read.
    /// The message starts with <c>Failed to build user dictionary: </c>.
    /// </exception>
    public static void BuildUserDictionary(string inputFile, string outputFile, Metadata metadata)
    {
        ArgumentNullException.ThrowIfNull(inputFile);
        ArgumentNullException.ThrowIfNull(outputFile);
        ArgumentNullException.ThrowIfNull(metadata);
        LinderaLibrary.EnsureCompatible();
        (uint status, nint error) = metadata.Use(m =>
        {
            using var input = new Utf8Arg(inputFile, nameof(inputFile));
            using var output = new Utf8Arg(outputFile, nameof(outputFile));
            unsafe
            {
                fixed (byte* i = input)
                fixed (byte* o = output)
                {
                    uint s = Native.lindera_user_dictionary_build(i, input.Length, o, output.Length, m, out nint e);
                    return (s, e);
                }
            }
        });
        LinderaException.ThrowIfFailed(status, error);
    }

    /// <summary>
    /// Builds a user dictionary from a CSV file for a dictionary, and writes it
    /// to a file. The CSV is built with the metadata of the dictionary, and
    /// the context IDs of every row are checked against its connection
    /// matrix: a row outside the matrix fails the build, and no file is
    /// written.
    /// </summary>
    /// <param name="inputFile">The CSV file.</param>
    /// <param name="outputFile">The file to write, which should end with <c>.bin</c>. Its directory is made if it is not there.</param>
    /// <param name="dictionary">The dictionary the user dictionary is for.</param>
    /// <exception cref="ArgumentNullException">An argument is null.</exception>
    /// <exception cref="ObjectDisposedException">The dictionary was disposed.</exception>
    /// <exception cref="LinderaException">
    /// The kind <see cref="LinderaErrorKind.Parse"/> for a row outside the
    /// connection matrix, with its line and its surface in the message, and
    /// <see cref="LinderaErrorKind.IO"/> when the CSV cannot be read.
    /// </exception>
    public static void BuildUserDictionaryFor(string inputFile, string outputFile, Dictionary dictionary)
    {
        ArgumentNullException.ThrowIfNull(inputFile);
        ArgumentNullException.ThrowIfNull(outputFile);
        ArgumentNullException.ThrowIfNull(dictionary);
        LinderaLibrary.EnsureCompatible();
        using var input = new Utf8Arg(inputFile, nameof(inputFile));
        using var output = new Utf8Arg(outputFile, nameof(outputFile));
        uint status;
        nint error;
        unsafe
        {
            fixed (byte* i = input)
            fixed (byte* o = output)
            {
                status = Native.lindera_user_dictionary_build_for(i, input.Length, o, output.Length, dictionary.Handle, out error);
            }
        }
        LinderaException.ThrowIfFailed(status, error);
    }
}
