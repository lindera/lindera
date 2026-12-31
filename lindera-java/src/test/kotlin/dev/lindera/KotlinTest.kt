package dev.lindera

import java.nio.file.Path
import kotlin.io.path.inputStream
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertTrue
import org.junit.jupiter.api.io.TempDir

/** The library as a Kotlin program uses it. */
class KotlinTest {
    @Test
    fun theVersionAndTheFeatures() {
        // The types are non-null in Kotlin (the package is @NullMarked): no `!!` and no `?.`.
        val version: String = Lindera.version()
        assertEquals(Lindera.packageVersion(), version)
        assertTrue(Lindera.hasFeature("train"))
    }

    @Test
    fun aFailureOfTheLibraryIsAnException() {
        val e = assertFailsWith<IllegalArgumentException> { Lindera.hasFeature("train" + 0xD800.toChar()) }
        assertTrue(e.message!!.contains("lone surrogate"))
        val missing = assertFailsWith<LinderaException> { Dictionary.load("/no/such/dictionary") }
        assertTrue(missing.message!!.contains("/no/such/dictionary"))
    }

    @Test
    fun tokenizingWithUse() {
        val tokens: List<Token> =
            TokenizerBuilder().setDictionary("embedded://ipadic").use { builder ->
                builder.build().use { tokenizer -> tokenizer.tokenize("関西国際空港限定トートバッグ") }
            }
        assertEquals(listOf("関西国際空港", "限定", "トートバッグ"), tokens.map { it.surface() })
        // A list of String, not of String!: the details read as Kotlin types.
        val details: List<String> = tokens[0].details()
        assertEquals("名詞", details[0])
        assertEquals(null, tokens[0].dependency().orElse(null))
    }

    @Test
    fun aConfiguration() {
        // Maps and lists of Kotlin, with a null, are the configuration.
        val config =
            mapOf(
                "segmenter" to mapOf("dictionary" to "embedded://ipadic", "user_dictionary" to null),
                "token_filters" to listOf(mapOf("kind" to "uppercase")),
            )
        TokenizerBuilder.fromConfig(config).use { builder ->
            builder.build().use { tokenizer -> assertEquals("A", tokenizer.tokenize("a")[0].surface()) }
        }
    }

    @Test
    fun aDictionaryFromTheContentsOfItsFiles(@TempDir directory: Path) {
        // A map and arrays of Kotlin are passed as they are, from any stream (the assets of an app).
        val built = TestSupport.buildSmallDictionary(directory.resolve("dictionary"))
        val names = built.toFile().list()!!.toList()
        val files: Map<String, ByteArray> =
            names.associateWith { name -> built.resolve(name).inputStream().use { it.readBytes() } }
        Dictionary.loadFromBytes(files).use { dictionary ->
            UserDictionary.loadFromBytesFor("東京都,名詞,トウキョウト\n".encodeToByteArray(), dictionary).use { user ->
                val options = TokenizerOptions.builder().userDictionary(user).build()
                Tokenizer.create(dictionary, options).use { tokenizer ->
                    assertEquals(listOf("東京都"), tokenizer.tokenize("東京都").map { it.surface() })
                }
            }
        }
    }

    @Test
    fun filtersOnTheirOwn() {
        // A map of Kotlin is the arguments, and `use` closes a filter.
        CharacterFilter.create("unicode_normalize", mapOf("kind" to "nfkc")).use { normalize ->
            val filtered: FilteredText = normalize.apply("㍿の")
            assertEquals("株式会社の", filtered.text())
            assertEquals(1, filtered.correctStartOffset(4))
            assertEquals(1, filtered.correctEndOffset(4))
        }
        Dictionary.load("embedded://ipadic").use { dictionary ->
            TokenFilter.create("japanese_stop_tags", mapOf("tags" to listOf("助詞,係助詞"))).use { stopTags ->
                val particle = Token.builder("は", 2, 3, 1).details(listOf("助詞", "係助詞", "*", "*")).build()
                val tokens = listOf(Token.builder("東京", 0, 2, 0).build(), particle)
                assertEquals(listOf("東京"), stopTags.apply(tokens, dictionary).map { it.surface() })
            }
        }
    }
}
