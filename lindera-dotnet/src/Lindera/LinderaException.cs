using Lindera.Interop;

namespace Lindera;

/// <summary>What kind of failure a <see cref="LinderaException"/> is.</summary>
/// <remarks>
/// The values up to <see cref="Panic"/> are the status codes of the C API
/// (<c>LINDERA_STATUS_*</c>). <see cref="IncompatibleLibrary"/> comes from
/// this package, before it calls the library.
/// </remarks>
public enum LinderaErrorKind
{
    /// <summary>An argument the library refused: a value out of its range, an unknown name, JSON that is not valid.</summary>
    InvalidArgument = 1,

    /// <summary>A dictionary could not be loaded or used.</summary>
    Dictionary = 2,

    /// <summary>A dictionary or a tokenizer could not be built.</summary>
    Build = 3,

    /// <summary>A file could not be read or written.</summary>
    IO = 4,

    /// <summary>Text could not be parsed (a CSV line, a configuration).</summary>
    Parse = 5,

    /// <summary>A value failed a check (a record against its schema).</summary>
    Validation = 6,

    /// <summary>A failure while the library ran.</summary>
    Runtime = 7,

    /// <summary>A panic inside the library, which it stopped at its boundary.</summary>
    Panic = 8,

    /// <summary>
    /// The library that was loaded is not the one this package is written
    /// for: another interface, or an older version.
    /// </summary>
    IncompatibleLibrary = 256,
}

/// <summary>A failure of the library: its kind, and the message the library gave.</summary>
public sealed class LinderaException : Exception
{
    /// <summary>A failure of the kind <see cref="LinderaErrorKind.Runtime"/> without a message.</summary>
    public LinderaException()
        : this(LinderaErrorKind.Runtime, "The library failed.")
    {
    }

    /// <summary>A failure of the kind <see cref="LinderaErrorKind.Runtime"/>.</summary>
    public LinderaException(string message)
        : this(LinderaErrorKind.Runtime, message)
    {
    }

    /// <summary>A failure of the kind <see cref="LinderaErrorKind.Runtime"/>, caused by another.</summary>
    public LinderaException(string message, Exception innerException)
        : base(message, innerException) => Kind = LinderaErrorKind.Runtime;

    /// <summary>A failure of a kind.</summary>
    public LinderaException(LinderaErrorKind kind, string message)
        : base(message) => Kind = kind;

    /// <summary>The kind of the failure.</summary>
    public LinderaErrorKind Kind { get; }

    /// <summary>
    /// Throws the failure a call of the C API reported, and frees its error:
    /// does nothing for <c>LINDERA_STATUS_OK</c>.
    /// </summary>
    internal static void ThrowIfFailed(uint status, nint error)
    {
        if (status == 0)
        {
            if (error != 0)
            {
                Native.lindera_error_free(error);
            }
            return;
        }
        string message;
        if (error != 0)
        {
            message = Utf8Arg.ToManaged(Native.lindera_error_message(error));
            Native.lindera_error_free(error);
        }
        else
        {
            message = string.Empty;
        }
        if (message.Length == 0)
        {
            unsafe
            {
                message = Utf8Arg.FromStatic(Native.lindera_status_name(status)) ?? $"status {status}";
            }
        }
        throw new LinderaException((LinderaErrorKind)status, message);
    }
}
