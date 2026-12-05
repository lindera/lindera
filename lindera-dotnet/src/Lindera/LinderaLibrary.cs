using Lindera.Interop;

namespace Lindera;

/// <summary>The native library this package calls: its version and its features.</summary>
public static class LinderaLibrary
{
    /// <summary>
    /// The result of the check of the library, made on the first call that
    /// needs it: null when the library fits, the message of the failure
    /// otherwise.
    /// </summary>
    private static readonly Lazy<string?> Incompatibility = new(FindIncompatibility);

    /// <summary>The version of the library, such as <c>7.3.0</c>.</summary>
    public static string Version
    {
        get
        {
            unsafe
            {
                return Utf8Arg.FromStatic(Native.lindera_version()) ?? string.Empty;
            }
        }
    }

    /// <summary>The version of this package, which is the version of Lindera it goes with.</summary>
    public static Version PackageVersion { get; } =
        typeof(LinderaLibrary).Assembly.GetName().Version is { } v ? new Version(v.Major, v.Minor, v.Build) : new Version(0, 0, 0);

    /// <summary>
    /// Reports whether the library was built with a feature: a dictionary
    /// it embeds (<c>embed-ipadic</c>), <c>train</c>, <c>dependency</c> and
    /// the like. An unknown name is a feature it does not have.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="name"/> is null.</exception>
    public static bool HasFeature(string name)
    {
        ArgumentNullException.ThrowIfNull(name);
        using var arg = new Utf8Arg(name, nameof(name));
        unsafe
        {
            fixed (byte* p = arg)
            {
                return Native.lindera_has_feature(p, arg.Length) != 0;
            }
        }
    }

    /// <summary>
    /// Throws <see cref="LinderaException"/> of the kind
    /// <see cref="LinderaErrorKind.IncompatibleLibrary"/> when the library
    /// that was loaded has another interface than the one this package is
    /// written for, or is older than the package. The calls that make an
    /// object of the library call it first.
    /// </summary>
    internal static void EnsureCompatible()
    {
        if (Incompatibility.Value is { } message)
        {
            throw new LinderaException(LinderaErrorKind.IncompatibleLibrary, message);
        }
    }

    private static string? FindIncompatibility()
    {
        uint abi = Native.lindera_abi_version();
        if (abi != Native.AbiVersion)
        {
            return $"The library {Version} has the interface {abi}, and this package (Lindera {PackageVersion}) is written for {Native.AbiVersion}.";
        }
        Version package = PackageVersion;
        uint required = (uint)(package.Major * 10000 + package.Minor * 100 + package.Build);
        if (Native.lindera_version_number() < required)
        {
            return $"The library {Version} is older than this package (Lindera {package}).";
        }
        return null;
    }
}
