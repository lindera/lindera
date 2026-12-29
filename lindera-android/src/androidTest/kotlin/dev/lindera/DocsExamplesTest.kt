package dev.lindera

import android.content.Context
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith

/** Copies a dictionary from the assets of the app to its files, once, and returns its directory. */
fun dictionaryOfAssets(context: Context, name: String): File {
    val directory = File(context.noBackupFilesDir, name)
    if (!directory.exists()) {
        val files = context.assets.list(name)!!
        check(files.isNotEmpty()) { "The assets have no directory $name" }
        // It gets its name when it is complete.
        val part = File(context.noBackupFilesDir, "$name.part")
        part.deleteRecursively()
        check(part.mkdirs())
        for (file in files) {
            context.assets.open("$name/$file").use { input ->
                File(part, file).outputStream().use { output -> input.copyTo(output) }
            }
        }
        check(part.renameTo(directory))
    }
    return directory
}

/** The Kotlin code of the documentation (docs/src/lindera-android), which quotes it (DocsTest). */
@RunWith(AndroidJUnit4::class)
class DocsExamplesTest {
    /** The assets are those of the app of the tests, and the files those of the app under test. */
    private val context =
        object :
            android.content.ContextWrapper(
                InstrumentationRegistry.getInstrumentation().targetContext,
            ) {
            override fun getAssets() = InstrumentationRegistry.getInstrumentation().context.assets
        }

    private val printed = StringBuilder()

    private fun println(line: String) {
        printed.append(line).append('\n')
    }

    @Test
    fun theQuickStart() {
        val directory = dictionaryOfAssets(context, "lindera-ipadic")
        Dictionary.load(directory.path).use { dictionary ->
            Tokenizer.create(dictionary).use { tokenizer ->
                for (token in tokenizer.tokenize("関西国際空港限定トートバッグ")) {
                    println("${token.surface()}\t${token.details().joinToString(",")}")
                }
            }
        }
        assertEquals(
            "関西国際空港\t名詞,固有名詞,組織,*,*,*,関西国際空港,カンサイコクサイクウコウ,カンサイコクサイクーコー\n" +
                "限定\t名詞,サ変接続,*,*,*,*,限定,ゲンテイ,ゲンテイ\n" +
                "トートバッグ\t名詞,一般,*,*,*,*,*,*,*\n",
            printed.toString(),
        )
        // The second time, the dictionary is there.
        val before = directory.lastModified()
        assertEquals(directory, dictionaryOfAssets(context, "lindera-ipadic"))
        assertEquals(before, directory.lastModified())
    }

    @Test
    fun aBuilder() {
        val directory = dictionaryOfAssets(context, "lindera-ipadic")
        val tokenizer =
            TokenizerBuilder().use { builder ->
                builder
                    .setDictionary(directory.path)
                    .appendCharacterFilter("unicode_normalize", """{"kind": "nfkc"}""")
                    .appendTokenFilter("japanese_base_form")
                    .appendTokenFilter("lowercase")
                    .build()
            }
        tokenizer.use {
            println(it.tokenize("Ｌｉｎｄｅｒａを読んだ").joinToString(" / ") { token -> token.surface() })
        }
        assertEquals("lindera / を / 読む / だ\n", printed.toString())
    }

    @Test
    fun filtersAsObjects() {
        val directory = dictionaryOfAssets(context, "lindera-ipadic")
        val normalize = CharacterFilter.create("unicode_normalize", """{"kind": "nfkc"}""")
        val stopTags = TokenFilter.create("japanese_stop_tags", """{"tags": ["助詞,連体化"]}""")
        val tokenizer =
            TokenizerBuilder().use { builder ->
                builder
                    .setDictionary(directory.path)
                    .appendCharacterFilter(normalize)
                    .appendTokenFilter(stopTags)
                    .build()
            }
        stopTags.close()
        normalize.close()
        tokenizer.use {
            println(it.tokenize("㍿の本").joinToString(" / ") { token -> token.surface() })
        }
        assertEquals("株式会社 / 本\n", printed.toString())
    }
}
