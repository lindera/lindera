using System.Reflection;
using System.Runtime.InteropServices;

namespace Lindera.Interop;

/// <summary>
/// Loads the library from the file <c>LINDERA_LIBRARY_FILE</c> names, when the
/// variable is set, instead of the library of the package: for a platform the
/// package has no library for (musl), or for a build of one's own.
/// </summary>
/// <remarks>
/// Without the variable, .NET finds the library the usual way: in
/// <c>runtimes/&lt;rid&gt;/native/</c> of the package, or next to the program.
/// A Native AOT program that links the library statically
/// (<c>DirectPInvoke</c>) does not call the resolver.
/// </remarks>
internal static class LibraryResolver
{
    /// <summary>The environment variable that names the library to load.</summary>
    internal const string Variable = "LINDERA_LIBRARY_FILE";

    /// <summary>Registers the resolver for this assembly. The static constructor of <see cref="Native"/> calls it once.</summary>
    internal static void Register()
    {
        try
        {
            NativeLibrary.SetDllImportResolver(typeof(LibraryResolver).Assembly, Resolve);
        }
        catch (InvalidOperationException)
        {
            // The program set a resolver for this assembly already: it decides
            // where the library is.
        }
    }

    private static IntPtr Resolve(string libraryName, Assembly assembly, DllImportSearchPath? searchPath)
    {
        if (libraryName != Native.Library)
        {
            return IntPtr.Zero;
        }
        string? file = Environment.GetEnvironmentVariable(Variable);
        if (string.IsNullOrEmpty(file))
        {
            return IntPtr.Zero;
        }
        // Fails with DllNotFoundException, with the path, when the file
        // cannot be loaded: the variable was set, so falling back to another
        // library would hide the mistake.
        return NativeLibrary.Load(file);
    }
}
