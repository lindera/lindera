using System.Buffers;
using System.Collections;
using System.Globalization;
using System.Text;
using System.Text.Encodings.Web;
using System.Text.Json;
using System.Text.Json.Nodes;

namespace Lindera.Interop;

/// <summary>
/// Writes the settings a program gives as .NET values, such as the arguments
/// of a filter, as the JSON text the C API takes.
/// </summary>
/// <remarks>
/// It writes the values it knows itself, without the reflection of
/// <see cref="JsonSerializer"/>, so that it works in a program that is
/// compiled ahead of time.
/// </remarks>
internal static class JsonArgs
{
    /// <summary>How deep the values can be nested: as deep as the library reads.</summary>
    private const int MaxDepth = 127;

    private static readonly JsonWriterOptions Options = new()
    {
        // The text goes to the library alone, not into HTML.
        Encoder = JavaScriptEncoder.UnsafeRelaxedJsonEscaping,
        MaxDepth = MaxDepth + 1,
    };

    /// <summary>The JSON of a boolean.</summary>
    internal static string Of(bool value) => value ? "true" : "false";

    /// <summary>The JSON object of a dictionary.</summary>
    /// <exception cref="ArgumentNullException">The dictionary is null.</exception>
    /// <exception cref="ArgumentException">A value has no JSON, or a string has a lone surrogate.</exception>
    internal static string Write(IReadOnlyDictionary<string, object?> values, string parameterName)
    {
        ArgumentNullException.ThrowIfNull(values, parameterName);
        var buffer = new ArrayBufferWriter<byte>();
        using (var writer = new Utf8JsonWriter(buffer, Options))
        {
            WriteObject(writer, values, parameterName, 1);
        }
        return Encoding.UTF8.GetString(buffer.WrittenSpan);
    }

    private static void WriteObject(Utf8JsonWriter writer, IEnumerable<KeyValuePair<string, object?>> values, string parameterName, int depth)
    {
        writer.WriteStartObject();
        foreach ((string name, object? value) in values)
        {
            writer.WritePropertyName(Text(name, parameterName));
            WriteValue(writer, value, parameterName, depth);
        }
        writer.WriteEndObject();
    }

    private static void WriteValue(Utf8JsonWriter writer, object? value, string parameterName, int depth)
    {
        switch (value)
        {
            case null:
                writer.WriteNullValue();
                return;
            case string text:
                writer.WriteStringValue(Text(text, parameterName));
                return;
            case bool flag:
                writer.WriteBooleanValue(flag);
                return;
            case sbyte or short or int or long:
                writer.WriteNumberValue(Convert.ToInt64(value, CultureInfo.InvariantCulture));
                return;
            case byte or ushort or uint or ulong:
                writer.WriteNumberValue(Convert.ToUInt64(value, CultureInfo.InvariantCulture));
                return;
            case float number when float.IsFinite(number):
                writer.WriteNumberValue(number);
                return;
            case double number when double.IsFinite(number):
                writer.WriteNumberValue(number);
                return;
            case decimal number:
                writer.WriteNumberValue(number);
                return;
            case JsonElement { ValueKind: not JsonValueKind.Undefined }:
            case JsonValue:
                WriteJson(writer, value, parameterName);
                return;
        }

        if (value is IEnumerable && depth >= MaxDepth)
        {
            throw new ArgumentException($"The values are nested more than {MaxDepth} deep.", parameterName);
        }
        switch (value)
        {
            case IEnumerable<KeyValuePair<string, object?>> entries:
                WriteObject(writer, entries, parameterName, depth + 1);
                return;
            case JsonObject entries:
                WriteObject(writer, entries.Select(e => new KeyValuePair<string, object?>(e.Key, e.Value)), parameterName, depth + 1);
                return;
            // The other dictionaries, such as one of strings: those of .NET
            // have this interface.
            case IDictionary entries:
                WriteObject(writer, Entries(entries, parameterName), parameterName, depth + 1);
                return;
            case IEnumerable items:
                writer.WriteStartArray();
                foreach (object? item in items)
                {
                    WriteValue(writer, item, parameterName, depth + 1);
                }
                writer.WriteEndArray();
                return;
            default:
                throw new ArgumentException($"A value of the type {value.GetType()} ({value}) has no JSON.", parameterName);
        }
    }

    /// <summary>Writes a <see cref="JsonElement"/> or a <see cref="JsonValue"/>, which fails in its own way for what has no JSON the library reads: an escaped lone surrogate, and values nested too deep.</summary>
    private static void WriteJson(Utf8JsonWriter writer, object value, string parameterName)
    {
        try
        {
            switch (value)
            {
                case JsonElement element:
                    element.WriteTo(writer);
                    break;
                // It would write a lone surrogate as another character.
                case JsonValue leaf when leaf.TryGetValue(out string? text):
                    writer.WriteStringValue(Text(text, parameterName));
                    break;
                case JsonValue leaf:
                    leaf.WriteTo(writer);
                    break;
            }
        }
        catch (Exception e) when (e is InvalidOperationException or ArgumentException)
        {
            throw new ArgumentException($"A value of the type {value.GetType()} cannot be written as JSON: {e.Message}", parameterName, e);
        }
    }

    private static IEnumerable<KeyValuePair<string, object?>> Entries(IDictionary entries, string parameterName)
    {
        foreach (DictionaryEntry entry in entries)
        {
            yield return entry.Key is string name
                ? new(name, entry.Value)
                : throw new ArgumentException($"A key of a dictionary is not a string: {entry.Key}.", parameterName);
        }
    }

    /// <summary>The string itself, which the writer would change if it had a lone surrogate.</summary>
    private static string Text(string text, string parameterName)
    {
        try
        {
            Utf8Arg.Strict.GetByteCount(text);
            return text;
        }
        catch (EncoderFallbackException e)
        {
            throw new ArgumentException("A string has a lone surrogate, which has no UTF-8.", parameterName, e);
        }
    }
}
