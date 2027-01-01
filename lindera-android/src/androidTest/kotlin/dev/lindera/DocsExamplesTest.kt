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

/** Loads a dictionary from the assets of the app into memory, without a copy in its files. */
fun loadDictionaryOfAssets(context: Context, name: String): Dictionary {
    val files =
        context.assets.list(name)!!.associateWith { file ->
            context.assets.open("$name/$file").use { it.readBytes() }
        }
    return Dictionary.loadFromBytes(files)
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

    /** The files of the app, with the size of each. */
    private fun filesOfTheApp(): Map<File, Long> =
        listOf(context.noBackupFilesDir, context.filesDir, context.cacheDir)
            .flatMap { it.walk().filter(File::isFile) }
            .associateWith(File::length)

    /** What a tokenizer says of some texts: a token has no equals. */
    private fun valuesOfTokens(tokenizer: Tokenizer): List<List<Any>> =
        listOf(
                "関西国際空港限定トートバッグ",
                "すもももももももものうち。",
                "😀と𠮷野家で、Ｌｉｎｄｅｒａの本を１２３冊読んだ。",
                "外国人参政権　これはテストです。",
            )
            .flatMap { tokenizer.tokenize(it) }
            .map {
                listOf(
                    it.surface(),
                    it.details(),
                    it.start(),
                    it.end(),
                    it.byteStart(),
                    it.byteEnd(),
                    it.position(),
                    it.wordId(),
                    it.isUnknown(),
                )
            }

    @Test
    fun aDictionaryThatIsNotCopied() {
        val directory = dictionaryOfAssets(context, "lindera-ipadic")
        val before = filesOfTheApp()
        loadDictionaryOfAssets(context, "lindera-ipadic").use { dictionary ->
            assertEquals(before, filesOfTheApp())
            Dictionary.load(directory.path).use { copied ->
                assertEquals("ipadic", dictionary.name())
                copied.metadata().use { expected ->
                    dictionary.metadata().use { metadata ->
                        assertEquals(expected.encoding(), metadata.encoding())
                        assertEquals(expected.defaultWordCost(), metadata.defaultWordCost())
                        assertEquals(
                            expected.dictionarySchema().use { it.fields() },
                            metadata.dictionarySchema().use { it.fields() },
                        )
                    }
                }
                val expected = Tokenizer.create(copied).use(::valuesOfTokens)
                val tokens = Tokenizer.create(dictionary).use(::valuesOfTokens)
                assertEquals(expected, tokens)
                // The texts have words of the dictionary, and others.
                assertEquals(setOf(true, false), tokens.map { it.last() }.toSet())
            }
        }
    }

    @Test
    fun aUserDictionaryOfTheAssets() {
        val name = "ipadic_simple_userdic.csv"
        loadDictionaryOfAssets(context, "lindera-ipadic").use { dictionary ->
            val csv = context.assets.open(name).use { it.readBytes() }
            val tokenizer =
                UserDictionary.loadFromBytesFor(csv, dictionary).use { words ->
                    TokenizerBuilder().use { builder ->
                        builder.setDictionary(dictionary).setUserDictionary(words).build()
                    }
                }
            val token = tokenizer.use { it.tokenize("東京スカイツリーの最寄り駅").first() }
            assertEquals("東京スカイツリー", token.surface())
            assertEquals("カスタム名詞", token.details().first())
        }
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
