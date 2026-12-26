#!/usr/bin/env bash
#
# Checks the AAR of lindera-android (#1678): the native library of each ABI,
# as Android asks for it, the classes, and the rules for R8.
#
# Usage:
#   scripts/check_lindera_android_aar.sh <aar>
#
# Examples:
#   scripts/check_lindera_android_aar.sh packages/maven/lindera-android-1.2.3.aar
#
# Needs Python 3.

set -euo pipefail

if [ "$#" -ne 1 ] || [ ! -f "$1" ]; then
  echo "Usage: $(basename "$0") <aar>" >&2
  exit 1
fi

python3 - "$1" <<'PYTHON'
import io
import struct
import sys
import zipfile

# The machine (e_machine) of the library of each ABI.
ABIS = {"arm64-v8a": 183, "armeabi-v7a": 40, "x86": 3, "x86_64": 62}
PACKAGE = "dev/lindera/"
# The message of the test hooks in a library built without them
# (lindera-java/src/test_hooks.rs).
WITHOUT_HOOKS = b"the library was built without the feature test-hooks"


def fail(message):
    sys.exit(f"error: {sys.argv[1]}: {message}")


def program_headers(library):
    """The class (32 or 64), the machine and the alignments of the LOAD segments."""
    if library[:4] != b"\x7fELF" or library[5] != 1:
        fail("a library is not a little-endian ELF file")
    machine = struct.unpack_from("<H", library, 18)[0]
    if library[4] == 2:
        bits, offset = 64, struct.unpack_from("<Q", library, 32)[0]
        size, number = struct.unpack_from("<HH", library, 54)
        align = ("<Q", 48)
    else:
        bits, offset = 32, struct.unpack_from("<I", library, 28)[0]
        size, number = struct.unpack_from("<HH", library, 42)
        align = ("<I", 28)
    alignments = []
    for index in range(number):
        header = offset + index * size
        if struct.unpack_from("<I", library, header)[0] == 1:
            alignments.append(struct.unpack_from(align[0], library, header + align[1])[0])
    return bits, machine, alignments


with zipfile.ZipFile(sys.argv[1]) as aar:
    names = set(aar.namelist())
    libraries = {name for name in names if name.endswith(".so")}
    expected = {f"jni/{abi}/liblindera_java.so" for abi in ABIS}
    if libraries != expected:
        fail(f"the libraries are {sorted(libraries)}, not {sorted(expected)}")
    for abi, machine in ABIS.items():
        library = aar.read(f"jni/{abi}/liblindera_java.so")
        bits, actual, alignments = program_headers(library)
        if actual != machine:
            fail(f"the library of {abi} is of the machine {actual}, not {machine}")
        # Pages of 16 KB, which only 64-bit devices have.
        if bits == 64 and (not alignments or min(alignments) < 16384):
            fail(f"the library of {abi} is aligned to {alignments}, not to 16 KB")
        if WITHOUT_HOOKS not in library:
            fail(f"the library of {abi} has the test hooks")
        # An embedded IPADIC is 47 MB; the library without one is less than 10.
        if len(library) > 20_000_000:
            fail(f"the library of {abi} has {len(library)} bytes: it embeds a dictionary")
    with zipfile.ZipFile(io.BytesIO(aar.read("classes.jar"))) as jar:
        classes = {name for name in jar.namelist() if name.endswith(".class")}
    for name in ("Tokenizer", "Native", "NativeLibrary", "Cleaners", "Version"):
        if f"{PACKAGE}{name}.class" not in classes:
            fail(f"there is no class {name}")
    others = {name for name in classes if not name.startswith(PACKAGE) or "Test" in name}
    if others:
        fail(f"there are classes that are not of the library: {sorted(others)}")
    metadata = aar.read("META-INF/com/android/build/gradle/aar-metadata.properties").decode()
    if "minCompileSdk=26" not in metadata.splitlines():
        fail(f"an app would have to be compiled with a newer SDK than it needs:\n{metadata}")
    if "proguard.txt" not in names:
        fail("there are no rules for R8")
    rules = aar.read("proguard.txt").decode()
    for name in ("Native", "LinderaException", "Version"):
        if f"-keep class dev.lindera.{name} " not in rules:
            fail(f"the rules for R8 do not keep {name}")
    if "-keepclassmembers class dev.lindera.Cleaners " not in rules:
        fail("the rules for R8 do not keep the field of Cleaners")

print(f"--- the AAR has the libraries of {len(ABIS)} ABIs, {len(classes)} classes and the rules for R8 ---")
PYTHON
