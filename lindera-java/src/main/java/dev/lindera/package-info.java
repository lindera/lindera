/**
 * Lindera, a morphological analysis engine for CJK text, for Java and the other languages of the
 * JVM.
 *
 * <p>The library calls Lindera through a native library, which the jar carries for each platform it
 * supports and loads when it is first used. On Java 24 and later, a program that uses it enables
 * the native access of its module, or the JVM warns: {@code --enable-native-access=ALL-UNNAMED} on
 * the class path, or {@code --enable-native-access=dev.lindera} on the module path.
 *
 * <p>Every type of this package is non-null unless it is annotated otherwise.
 */
@NullMarked
package dev.lindera;

import org.jspecify.annotations.NullMarked;
