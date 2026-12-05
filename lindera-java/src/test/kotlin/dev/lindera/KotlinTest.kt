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
    }
}
