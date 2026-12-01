package ai.nomi.feature.files

import android.content.ContentResolver
import android.net.Uri
import android.provider.OpenableColumns
import androidx.activity.compose.LocalActivityResultRegistryOwner
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.platform.LocalContext
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.FileNotFoundException

/** Any type of file. */
private const val ANY_TYPE = "*/*"
private const val UNKNOWN_SIZE = -1L
private const val FALLBACK_NAME = "file"

@Composable
actual fun rememberFilePicker(onPicked: (List<PickedFile>) -> Unit): (() -> Unit)? {
    // Previews and tests with no activity behind them have nothing to launch from.
    if (LocalActivityResultRegistryOwner.current == null) return null
    val resolver = LocalContext.current.contentResolver
    val latest = rememberUpdatedState(onPicked)
    val launcher = rememberLauncherForActivityResult(ActivityResultContracts.GetMultipleContents()) { uris ->
        if (uris.isNotEmpty()) latest.value(uris.map { resolver.picked(it) })
    }
    return remember(launcher) { { launcher.launch(ANY_TYPE) } }
}

/** The file behind [uri]: its shown name and size from the provider, its bytes read only when uploaded. */
private fun ContentResolver.picked(uri: Uri): PickedFile {
    var name = uri.lastPathSegment ?: FALLBACK_NAME
    var size = UNKNOWN_SIZE
    query(uri, arrayOf(OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE), null, null, null)?.use { row ->
        if (row.moveToFirst()) {
            row.getColumnIndex(OpenableColumns.DISPLAY_NAME).takeIf { it >= 0 && !row.isNull(it) }?.let { name = row.getString(it) }
            row.getColumnIndex(OpenableColumns.SIZE).takeIf { it >= 0 && !row.isNull(it) }?.let { size = row.getLong(it) }
        }
    }
    return PickedFile(name, getType(uri).orEmpty(), size.coerceAtLeast(0)) {
        withContext(Dispatchers.IO) {
            openInputStream(uri)?.use { it.readBytes() } ?: throw FileNotFoundException(uri.toString())
        }
    }
}
