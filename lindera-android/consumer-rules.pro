# What the native library finds by its name when it is loaded (JNI_OnLoad of
# lindera-java/src/lib.rs). R8 applies these rules to an app that uses the
# library: without them it renames or removes the classes, and the library
# does not load.
-keep class dev.lindera.Native { native <methods>; }
-keep class dev.lindera.LinderaException { <init>(int, java.lang.String); }
-keep class dev.lindera.Version { static java.lang.String VERSION; }
# Where Cleaners.keepReachable writes, and nothing reads: R8 removes the field
# and the writes, and the cleaner may then free an object that is in use.
-keepclassmembers class dev.lindera.Cleaners { static java.lang.Object kept; }
