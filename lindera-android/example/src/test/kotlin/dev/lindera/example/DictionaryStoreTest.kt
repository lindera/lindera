package dev.lindera.example

import java.io.ByteArrayInputStream
import java.io.ByteArrayOutputStream
import java.io.IOException
import java.util.zip.ZipEntry
import java.util.zip.ZipOutputStream
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertThrows
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** What becomes of an archive. (The tests of the app, in example-test/, download one.) */
class DictionaryStoreTest {
    @get:Rule val folder = TemporaryFolder()

    private fun zip(vararg names: String): ByteArray {
        val bytes = ByteArrayOutputStream()
        ZipOutputStream(bytes).use { zip ->
            for (name in names) {
                zip.putNextEntry(ZipEntry(name))
                if (!name.endsWith("/")) zip.write(name.toByteArray())
                zip.closeEntry()
            }
        }
        return bytes.toByteArray()
    }

    @Test
    fun theFilesOfAnArchive() {
        val directory = folder.root.resolve("part")
        DictionaryStore.unzip(ByteArrayInputStream(zip("a/", "a/b", "a/c/d")), directory)
        assertEquals("a/b", directory.resolve("a/b").readText())
        assertEquals("a/c/d", directory.resolve("a/c/d").readText())
    }

    @Test
    fun aFileOutsideOfTheDirectory() {
        // Beside the directory, with a name that starts as its name does.
        for (name in listOf("../outside", "a/../../outside", "../part-of-another")) {
            val directory = folder.root.resolve("part")
            assertThrows(name, IOException::class.java) {
                DictionaryStore.unzip(ByteArrayInputStream(zip(name)), directory)
            }
            assertFalse(name, folder.root.resolve(name.substringAfterLast('/')).exists())
        }
    }

    @Test
    fun anArchiveThatBreaksOff() {
        val whole = zip("a/b")
        assertThrows(IOException::class.java) {
            DictionaryStore.unzip(
                ByteArrayInputStream(whole.copyOf(whole.size / 3)),
                folder.root.resolve("part"),
            )
        }
    }
}
