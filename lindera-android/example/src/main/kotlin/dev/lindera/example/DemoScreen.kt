package dev.lindera.example

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Button
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.testTagsAsResourceId
import androidx.compose.ui.unit.dp
import androidx.lifecycle.viewmodel.compose.viewModel
import dev.lindera.Token

/** The screen: a text, and its tokens with their details. */
@Composable
fun DemoScreen(demo: DemoViewModel = viewModel()) {
    Column(
        Modifier.semantics { testTagsAsResourceId = true }
            .fillMaxSize()
            .safeDrawingPadding()
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        OutlinedTextField(
            demo.text,
            { demo.text = it },
            Modifier.fillMaxWidth(),
            label = { Text(stringResource(R.string.text)) },
        )
        when (val state = demo.state) {
            is Loading -> {
                Text(stringResource(R.string.loading))
                LinearProgressIndicator({ state.progress }, Modifier.fillMaxWidth())
            }
            is Failure -> {
                Text(
                    stringResource(R.string.failed),
                    Modifier.testTag("failed"),
                    color = MaterialTheme.colorScheme.error,
                )
                Button(demo::start, Modifier.testTag("again")) {
                    Text(stringResource(R.string.again))
                }
            }
            is Result -> Tokens(state)
        }
    }
}

@Composable
private fun Tokens(result: Result) {
    Text(
        pluralStringResource(
            R.plurals.statistics,
            result.tokens.size,
            result.tokens.size,
            result.nanoseconds / 1e6,
        ),
        Modifier.testTag("statistics"),
        style = MaterialTheme.typography.labelLarge,
    )
    LazyColumn { items(result.tokens) { TokenRow(it) } }
}

@Composable
private fun TokenRow(token: Token) {
    Column(Modifier.fillMaxWidth().padding(vertical = 8.dp)) {
        Text(token.surface(), style = MaterialTheme.typography.titleMedium)
        Text(token.details().joinToString(","), style = MaterialTheme.typography.bodySmall)
    }
    HorizontalDivider()
}
