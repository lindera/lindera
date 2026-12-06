package dev.lindera

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertTrue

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
}
