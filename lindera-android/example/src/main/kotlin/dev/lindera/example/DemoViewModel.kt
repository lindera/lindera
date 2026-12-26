package dev.lindera.example

import android.app.Application
import android.util.Log
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import dev.lindera.Dictionary
import dev.lindera.LinderaException
import dev.lindera.Token
import dev.lindera.Tokenizer
import java.io.IOException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.flow.conflate
import kotlinx.coroutines.launch

/** What there is to show. */
sealed interface State

/** The dictionary loads: the part of it that is downloaded, from 0 to 1. */
data class Loading(val progress: Float) : State

/** There is no dictionary. */
data object Failure : State

/** The tokens of the text, with the time the call took. */
data class Result(val tokens: List<Token>, val nanoseconds: Long) : State

/** The text and its tokens, which outlive a rotation of the device. */
class DemoViewModel(application: Application) : AndroidViewModel(application) {
    /** The text of the field. */
    var text by mutableStateOf("関西国際空港限定トートバッグを買った。")

    /** What there is to show for it. */
    var state by mutableStateOf<State>(Loading(0f))
        private set

    // Android removes the files of the cache directory when it needs the space, and copies the
    // other files of an app to a backup: neither is for a dictionary, which is large, is in use
    // while the app runs, and can be downloaded again.
    private val dictionaries =
        DictionaryStore(
            application.noBackupFilesDir.resolve("dictionaries"),
            BuildConfig.DICTIONARY_URL,
        )

    init {
        start()
    }

    /** Loads the dictionary and tokenizes the text whenever it changes. Again after a [Failure]. */
    fun start() {
        state = Loading(0f)
        // Loading a dictionary and tokenizing a long text take a while: not on the main thread.
        viewModelScope.launch(Dispatchers.IO) {
            val tokenizer = load {
                ensureActive()
                state = Loading(it)
            }
            // `use` closes the tokenizer when the app ends.
            tokenizer?.use {
                // The last text alone counts, however fast one types.
                snapshotFlow { text }
                    .conflate()
                    .collect { text ->
                        val start = System.nanoTime()
                        val tokens = tokenizer.tokenize(text)
                        state = Result(tokens, System.nanoTime() - start)
                    }
            }
        }
    }

    /** A tokenizer with the dictionary, or null after a failure, which the screen then shows. */
    private fun load(progress: (Float) -> Unit): Tokenizer? =
        try {
            val directory = dictionaries.load(progress)
            // The tokenizer keeps what it needs of the dictionary.
            Dictionary.load(directory.path).use { Tokenizer.create(it) }
        } catch (e: IOException) {
            // (Android leaves the stack trace of an unknown host out.)
            Log.w("Lindera", "The dictionary is not there: $e", e)
            state = Failure
            null
        } catch (e: LinderaException) {
            Log.w("Lindera", "The dictionary cannot be loaded", e)
            dictionaries.remove()
            state = Failure
            null
        }
}
